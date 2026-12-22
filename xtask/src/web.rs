//! `cargo xtask web` (TASK-241): construye la app Vue del panel y deja su
//! `dist/` y su manifiesto. Es el UNICO sitio del workspace que usa Node: ni
//! `verificar` ni la CI de Rust lo lanzan, y el ejecutable de `tc2` lleva el
//! `dist` embebido, asi que no necesita Node ni red al ejecutar.
//!
//! Pasos: instalacion limpia desde el lockfile, `vite build` (nombres fijos,
//! sin hash ni sourcemaps) y `dist/manifiesto.json` con el sha256 de fuentes y
//! dist, calculado por `distribucion::manifiesto` (el mismo codigo que usa el
//! test de `tc2` para comprobarlo).

use std::path::{Path, PathBuf};
use std::process::Command;

use distribucion::manifiesto;

/// La carpeta de la app, relativa a la raiz del workspace.
pub fn carpeta(raiz: &Path) -> PathBuf {
    raiz.join("crates").join("tc2").join("web")
}

/// En Windows npm es `npm.cmd`.
const NPM: &str = if cfg!(windows) { "npm.cmd" } else { "npm" };

fn npm(web: &Path, args: &[&str]) -> Result<(), String> {
    println!("xtask: npm {}", args.join(" "));
    let estado = Command::new(NPM)
        .args(args)
        .current_dir(web)
        .status()
        .map_err(|e| format!("no se pudo lanzar npm (hace falta Node para `xtask web`): {e}"))?;
    if estado.success() {
        Ok(())
    } else {
        Err(format!("falla `npm {}` ({estado})", args.join(" ")))
    }
}

/// Reconstruye `dist/` y reescribe su manifiesto.
pub fn construir(raiz: &Path) -> Result<(), String> {
    let web = carpeta(raiz);
    npm(&web, &["ci", "--no-audit", "--no-fund"])?;
    npm(&web, &["run", "build"])?;
    escribir_manifiesto(&web)
}

fn escribir_manifiesto(web: &Path) -> Result<(), String> {
    let texto = manifiesto::calcular(web)?;
    let ruta = web.join("dist").join(manifiesto::FICHERO);
    std::fs::write(&ruta, texto).map_err(|e| format!("{}: {e}", ruta.display()))?;
    println!("xtask: manifiesto en {}", ruta.display());
    Ok(())
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    /// Criterio 4: Node solo entra por `cargo xtask web`. Ningun otro fichero
    /// de xtask lo nombra ni lo lanza, y `verificar` no llama a este modulo.
    #[test]
    fn verificar_no_invoca_node() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for entrada in std::fs::read_dir(&src).expect("src de xtask") {
            let ruta = entrada.expect("entrada").path();
            if ruta.file_name().is_some_and(|n| n == "web.rs") {
                continue;
            }
            let texto = std::fs::read_to_string(&ruta).expect("fuente");
            for palabra in ["npm", "node_modules", "\"node\""] {
                assert!(!texto.contains(palabra), "{}: {palabra}", ruta.display());
            }
        }
        let main = std::fs::read_to_string(src.join("main.rs")).expect("main.rs");
        let inicio = main.find("fn verificar(").expect("fn verificar");
        let fin = main[inicio..].find("fn paso(").expect("fn paso") + inicio;
        assert!(
            !main[inicio..fin].contains("web::"),
            "verificar no debe construir la web"
        );
    }

    #[test]
    fn la_carpeta_de_la_app_cuelga_de_tc2() {
        assert!(carpeta(Path::new("r")).ends_with("crates/tc2/web"));
    }
}
