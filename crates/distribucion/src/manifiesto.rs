//! Manifiesto de la app web del panel (TASK-241): el sha256 de cada fuente de
//! `crates/tc2/web` y de cada fichero de su `dist/`, en orden fijo y con rutas
//! relativas separadas por `/`.
//!
//! Lo escribe `cargo xtask web` en `dist/manifiesto.json` y lo recalcula el
//! test de `tc2`: ambos llaman a [`calcular`], asi que no hay dos algoritmos
//! que puedan divergir (Regla 4D). Si cambia una fuente o el lockfile sin
//! regenerar, o se edita el `dist` a mano, el texto recalculado deja de
//! coincidir con el guardado.

use std::path::Path;

use crate::sha256;

/// Nombre del manifiesto dentro de `dist/`; no se incluye a si mismo.
pub const FICHERO: &str = "manifiesto.json";

/// Ficheros sueltos de la raiz de `web/` que son fuente, ademas de `src/**`.
pub const FUENTES_RAIZ: [&str; 4] = [
    "index.html",
    "package.json",
    "package-lock.json",
    "vite.config.js",
];

/// Los ficheros bajo `base` (rutas relativas con `/`), en orden de bytes.
fn listar(base: &Path, rel: &str, salida: &mut Vec<String>) -> Result<(), String> {
    let dir = if rel.is_empty() {
        base.to_path_buf()
    } else {
        base.join(rel)
    };
    let lectura = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entrada in lectura {
        let entrada = entrada.map_err(|e| format!("{}: {e}", dir.display()))?;
        let nombre = entrada
            .file_name()
            .into_string()
            .map_err(|_| format!("nombre no UTF-8 en {}", dir.display()))?;
        let ruta = if rel.is_empty() {
            nombre
        } else {
            format!("{rel}/{nombre}")
        };
        if entrada
            .file_type()
            .map_err(|e| format!("{ruta}: {e}"))?
            .is_dir()
        {
            listar(base, &ruta, salida)?;
        } else {
            salida.push(ruta);
        }
    }
    Ok(())
}

fn bloque(base: &Path, rutas: &mut [String]) -> Result<String, String> {
    rutas.sort();
    let mut lineas = Vec::new();
    for ruta in rutas.iter() {
        let bytes = std::fs::read(base.join(ruta)).map_err(|e| format!("{ruta}: {e}"))?;
        lineas.push(format!("    \"{ruta}\": \"{}\"", sha256::hex(&bytes)));
    }
    Ok(lineas.join(",\n"))
}

/// El texto del manifiesto de `web` (la carpeta `crates/tc2/web`).
pub fn calcular(web: &Path) -> Result<String, String> {
    let mut fuentes: Vec<String> = FUENTES_RAIZ.iter().map(|s| (*s).to_owned()).collect();
    let mut en_src = Vec::new();
    listar(&web.join("src"), "", &mut en_src)?;
    fuentes.extend(en_src.into_iter().map(|r| format!("src/{r}")));
    let mut en_dist = Vec::new();
    listar(&web.join("dist"), "", &mut en_dist)?;
    en_dist.retain(|r| r != FICHERO);
    Ok(format!(
        "{{\n  \"fuentes\": {{\n{}\n  }},\n  \"dist\": {{\n{}\n  }}\n}}\n",
        bloque(web, &mut fuentes)?,
        bloque(&web.join("dist"), &mut en_dist)?
    ))
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("tc2-manifiesto-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src/sub")).expect("src");
        std::fs::create_dir_all(d.join("dist")).expect("dist");
        for f in FUENTES_RAIZ {
            std::fs::write(d.join(f), f).expect("raiz");
        }
        std::fs::write(d.join("src/b.js"), "b").expect("b");
        std::fs::write(d.join("src/a.vue"), "a").expect("a");
        std::fs::write(d.join("src/sub/c.css"), "c").expect("c");
        std::fs::write(d.join("dist/app.js"), "js").expect("js");
        std::fs::write(d.join("dist/manifiesto.json"), "viejo").expect("m");
        d
    }

    /// Orden fijo, rutas con `/`, `src/**` recursivo y el manifiesto no se
    /// incluye a si mismo.
    #[test]
    fn orden_fijo_rutas_relativas_y_sin_el_propio_manifiesto() {
        let d = arbol("orden");
        let m = calcular(&d).expect("manifiesto");
        let pos = |s: &str| m.find(&format!("\"{s}\"")).unwrap_or_else(|| panic!("{s}"));
        assert!(pos("index.html") < pos("package-lock.json"));
        assert!(pos("package-lock.json") < pos("package.json"));
        assert!(pos("src/a.vue") < pos("src/b.js") && pos("src/b.js") < pos("src/sub/c.css"));
        assert!(m.contains("\"app.js\"") && !m.contains(FICHERO));
        assert_eq!(m, calcular(&d).expect("otra vez"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Cambiar una fuente o un fichero del dist cambia el manifiesto.
    #[test]
    fn un_cambio_en_fuente_o_dist_cambia_el_manifiesto() {
        let d = arbol("cambio");
        let base = calcular(&d).expect("base");
        std::fs::write(d.join("src/a.vue"), "a2").expect("a2");
        let tras_fuente = calcular(&d).expect("fuente");
        assert_ne!(base, tras_fuente);
        std::fs::write(d.join("dist/app.js"), "js2").expect("js2");
        assert_ne!(tras_fuente, calcular(&d).expect("dist"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
