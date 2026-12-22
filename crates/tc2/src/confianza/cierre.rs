//! Cierre de una orden (F1-8 decision 5): los ficheros **versionados** que
//! se ejecutan como script y que la orden nombra y, a su vez, los que nombran
//! estos (`%~dp0` resuelto), mas los de los globs de `confianza_incluye`.
//!
//! Solo se siguen tokens con forma de ruta (llevan `.` o `/`), como el
//! prototipo de la PoC A1 de F1-8 (`tareas/04-terminadas/TASK-009/poc/
//! poc-f1-8.sh`). De la orden entra todo fichero versionado que nombre, sea
//! cual sea su extension; de los scripts, solo otros scripts (TASK-190).
//! Ademas, de la orden entra por defecto el script de la raiz que un token
//! sin forma de ruta nombra como modulo (`python -m chequeo` ->
//! `chequeo.py`, TASK-197); lo que carga un paquete o una carpeta
//! (`python -m pkg.sub`, `cargo xtask`) sigue declarandose en
//! `confianza_incluye`. Un cierre vacio no se confia (ver `super::confiar`).
//!
//! La cache de D2a: un fichero cuyo `(tamano, mtime)` coincide con el de la
//! entrada confiada no se vuelve a leer; se reutilizan su `sha` y sus
//! candidatos. Los candidatos son rutas normalizadas, no resueltas: un
//! fichero versionado despues de confiar entra en el cierre aunque el script
//! que lo nombra no haya cambiado.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::time::UNIX_EPOCH;

use globset::GlobMatcher;
use serde::{Deserialize, Serialize};

/// Extensiones de lo que se ejecuta como script (`""`: sin extension).
const SCRIPT: [&str; 11] = [
    "bat", "cmd", "sh", "ps1", "psm1", "py", "js", "mjs", "cjs", "ts", "",
];

/// Extensiones que `cmd` prueba al resolver `.\chequeo` por `PATHEXT` (el valor
/// por defecto de Windows) y no estan en [`SCRIPT`]: `.COM` y `.EXE` van
/// antes que `.BAT`, asi que un `chequeo.exe` anadido en la raiz se ejecuta
/// en lugar de `chequeo.bat` (`.js` y `.cmd` tambien son de `PATHEXT` y ya
/// estan en `SCRIPT`; H5 de la ronda 1 de TASK-197). `.py`, `.ps1` y
/// similares no son de `PATHEXT` por defecto y ya estan en `SCRIPT`.
const PATHEXT: [&str; 8] = ["com", "exe", "vbs", "vbe", "jse", "wsf", "wsh", "msc"];

/// Por encima de este tamano un fichero se hashea pero no se buscan rutas en
/// el (como la PoC).
const MAX_ESCANEO: u64 = 2_000_000;

/// Un fichero del cierre, como se guarda en el almacen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fichero {
    /// Ruta relativa a la raiz del arbol, con `/`, como la da `git ls-files`.
    pub ruta: String,
    /// Bytes.
    pub tamano: u64,
    /// `mtime` en nanosegundos desde la epoca Unix.
    pub mtime: u64,
    /// sha256 del contenido, en hexadecimal.
    pub sha: String,
    /// Rutas normalizadas que nombra (sin resolver).
    pub candidatos: Vec<String>,
}

/// Ficheros versionados del arbol, con la clave de busqueda del sistema: sin
/// distinguir mayusculas en Windows y macOS, donde `Scripts\V.bat` ejecuta
/// `scripts/v.bat`.
pub struct Indice {
    rutas: HashMap<String, String>,
    todas: Vec<String>,
    /// Scripts versionados cuyo nombre de fichero lleva algun caracter que
    /// el tokenizador no junta (espacio, apostrofo...): `(clave del nombre,
    /// ruta)`. Entran en el cierre si su nombre aparece literalmente en un
    /// texto del cierre, sin depender de emparejar comillas (ronda 2,
    /// CRITICO-1: `echo Don't & call "%~dp0lib\mi paso.bat"`).
    raros: Vec<(String, String)>,
    /// Scripts versionados de la raiz (`SCRIPT` y `PATHEXT`) por nombre sin
    /// extension (`chequeo.py` -> `chequeo`): `(clave del nombre, ruta)`. Son lo que `python -m
    /// chequeo` ejecuta sin nombrarlo por ruta (TASK-197, IMP-2 de TASK-190).
    modulos: HashMap<String, Vec<String>>,
}

fn clave_busqueda(ruta: &str) -> String {
    if cfg!(any(windows, target_os = "macos")) {
        ruta.to_lowercase()
    } else {
        ruta.to_owned()
    }
}

impl Indice {
    /// Indice de la salida de `git ls-files -z`.
    pub fn de_ls_files(salida: &str) -> Self {
        let todas: Vec<String> = salida
            .split('\0')
            .filter(|r| !r.is_empty())
            .map(str::to_owned)
            .collect();
        let rutas = todas
            .iter()
            .map(|r| (clave_busqueda(r), r.clone()))
            .collect();
        let raros = todas
            .iter()
            .filter(|r| es_script(r))
            .filter_map(|r| {
                let nombre = r.rsplit('/').next().unwrap_or(r);
                (!nombre.chars().all(es_de_token)).then(|| (clave_busqueda(nombre), r.clone()))
            })
            .collect();
        let mut modulos: HashMap<String, Vec<String>> = HashMap::new();
        for r in todas.iter().filter(|r| {
            !r.contains('/') && (es_script(r) || PATHEXT.contains(&extension(r).as_str()))
        }) {
            let stem = r.rfind('.').filter(|&i| i > 0).map_or(&r[..], |i| &r[..i]);
            modulos
                .entry(clave_busqueda(stem))
                .or_default()
                .push(r.clone());
        }
        Self {
            rutas,
            todas,
            raros,
            modulos,
        }
    }

    /// Los scripts de la raiz que la orden ejecuta por nombre de modulo, sin
    /// forma de ruta: cada token sin `.` ni `/` (tras quitar un `./` o `.\`
    /// inicial, que `cmd` resuelve por `PATHEXT`) se resuelve contra los
    /// scripts de la raiz con ese nombre sin extension (`python -m chequeo`
    /// -> `chequeo.py`). Solo ficheros de la raiz, nunca carpetas: `src` o
    /// `test` meterian el codigo bajo prueba y romperian el criterio 2 de
    /// TASK-190. Solo se llama sobre la orden, no sobre el texto de los
    /// scripts ni en `nombra_ejecutable`.
    fn por_modulo(&self, orden: &str) -> Vec<String> {
        if self.modulos.is_empty() {
            return Vec::new();
        }
        let mut v: BTreeSet<&String> = BTreeSet::new();
        for tok in tokens(orden) {
            let tok = tok.replace('\\', "/");
            let nombre = tok.strip_prefix("./").unwrap_or(&tok);
            if nombre.is_empty() || nombre.contains(['.', '/']) {
                continue;
            }
            if let Some(rutas) = self.modulos.get(&clave_busqueda(nombre)) {
                v.extend(rutas);
            }
        }
        v.into_iter().cloned().collect()
    }

    /// Los scripts de nombre raro cuyo nombre aparece literalmente en
    /// `texto` (sin distinguir mayusculas en Windows y macOS). Puede incluir
    /// de mas; nunca deja fuera uno nombrado.
    fn por_nombre(&self, texto: &str) -> Vec<String> {
        if self.raros.is_empty() {
            return Vec::new();
        }
        let texto = clave_busqueda(texto);
        self.raros
            .iter()
            .filter(|(nombre, _)| texto.contains(nombre.as_str()))
            .map(|(_, ruta)| ruta.clone())
            .collect()
    }

    /// La ruta versionada que es `candidato`, si se ejecuta como script.
    fn script(&self, candidato: &str) -> Option<&str> {
        self.versionado(candidato).filter(|r| es_script(r))
    }

    /// La ruta versionada que es `candidato`, sea cual sea su extension
    /// (TASK-190, N1 de la auditoria externa: un `.exe` versionado que nombra
    /// la orden tambien se ejecuta).
    fn versionado(&self, candidato: &str) -> Option<&str> {
        self.rutas
            .get(&clave_busqueda(candidato))
            .map(String::as_str)
    }
}

/// Si la orden nombra por ruta algun fichero versionado que puede ser lo que
/// ejecuta: cualquiera que no sea de datos (`es_datos`). TASK-190: `sh
/// chequeo README.md` nombra un fichero, pero no lo que ejecuta (ronda 1);
/// `ruby tasks/build.rb` o `java -jar tools/x.jar` si (ronda 2). Sin esto, y
/// sin `confianza_incluye`, `confiar` se niega. Es una heuristica: una orden
/// que nombra otro fichero ejecutable y no el que corre (`python -m x
/// tools/otro.bat`) pasa a confiarse, pero `calcular` mete `chequeo.py` en
/// su cierre (`por_modulo`, TASK-197), asi que si cambia, `cambiado`.
pub fn nombra_ejecutable(indice: &Indice, orden: &str) -> bool {
    !indice.por_nombre(orden).is_empty()
        || candidatos(orden, "")
            .iter()
            .filter_map(|c| indice.versionado(c))
            .any(|r| !es_datos(r))
}

/// Extensiones de ficheros que una orden lee pero no ejecuta.
const DATOS: &[&str] = &[
    "md", "txt", "rst", "adoc", "json", "yml", "yaml", "toml", "lock", "csv", "tsv", "xml", "html",
    "ini", "cfg", "conf", "log", "png", "jpg", "jpeg", "gif", "svg", "pdf",
];

fn es_datos(ruta: &str) -> bool {
    DATOS.contains(&extension(ruta).as_str())
}

fn extension(ruta: &str) -> String {
    let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
    match nombre.rfind('.') {
        Some(i) if i > 0 => nombre[i + 1..].to_ascii_lowercase(),
        _ => String::new(),
    }
}

fn es_script(ruta: &str) -> bool {
    SCRIPT.contains(&extension(ruta).as_str())
}

/// Une `base` y `rel` y quita `.` y `..`. `None` si sale del arbol o es
/// absoluta.
fn normalizar(base: &str, rel: &str) -> Option<String> {
    if rel.starts_with('/') {
        return None;
    }
    let mut partes: Vec<&str> = Vec::new();
    for p in base.split('/').chain(rel.split('/')) {
        match p {
            "" | "." => {}
            ".." => {
                partes.pop()?;
            }
            otro => partes.push(otro),
        }
    }
    (!partes.is_empty()).then(|| partes.join("/"))
}

/// Caracter de un token sin comillas: alfanumerico (tambien no ASCII, como
/// `verificación.bat`) o `_ . % ~ - \ /`.
fn es_de_token(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | '%' | '~' | '-' | '\\' | '/')
}

/// Los tokens sin comillas de `texto`: tramos de `es_de_token`. Lo comparten
/// `candidatos` (tokens con forma de ruta) e `Indice::por_modulo` (sin ella).
fn tokens(texto: &str) -> impl Iterator<Item = &str> {
    texto.split(|c: char| !es_de_token(c))
}

/// Largo maximo de un texto entre comillas que se toma como ruta.
const MAX_ENTRECOMILLADO: usize = 260;

/// Textos entre comillas (`"..."` o `'...'`) de una linea: cada uno es una
/// ruta candidata entera, con espacios (`call "%~dp0lib\mi paso.bat"`).
fn entrecomillados(linea: &str) -> Vec<&str> {
    let mut v = Vec::new();
    let mut resto = linea;
    while let Some(i) = resto.find(['"', '\'']) {
        let comilla = &resto[i..=i];
        let tras = &resto[i + 1..];
        let Some(j) = tras.find(comilla) else {
            break;
        };
        v.push(&tras[..j]);
        resto = &tras[j + 1..];
    }
    v
}

/// Rutas normalizadas que nombra `texto`, escrito en la carpeta `dir` (vacia
/// en la raiz). Cada token con forma de ruta, y cada texto entre comillas,
/// da hasta dos: relativo a `dir` y relativo a la raiz.
pub fn candidatos(texto: &str, dir: &str) -> Vec<String> {
    let dp0 = if dir.is_empty() {
        String::new()
    } else {
        format!("{dir}/")
    };
    let mut v: BTreeSet<String> = BTreeSet::new();
    let mut anadir = |tok: &str| {
        let tok = tok.trim();
        if tok.is_empty() {
            return;
        }
        let t = tok.replace("%~dp0", &dp0).replace('\\', "/");
        if !t.contains(['.', '/']) || t == "." || t == ".." {
            return;
        }
        let bases: &[&str] = if dir.is_empty() { &[""] } else { &[dir, ""] };
        for b in bases {
            if let Some(n) = normalizar(b, &t) {
                v.insert(n);
            }
        }
    };
    for linea in texto.lines() {
        for e in entrecomillados(linea) {
            if e.len() <= MAX_ENTRECOMILLADO {
                anadir(e);
            }
        }
        for tok in tokens(linea) {
            anadir(tok);
        }
    }
    v.into_iter().collect()
}

fn mtime_ns(m: &std::fs::Metadata) -> u64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX))
}

/// Resultado de calcular un cierre.
pub struct Cierre {
    /// Ficheros, por ruta.
    pub ficheros: Vec<Fichero>,
    /// Bytes leidos para hashear (0 si todo salio de la cache).
    pub hasheados: u64,
    /// Globs de `confianza_incluye` que no casan con ningun fichero
    /// versionado.
    pub globs_vacios: Vec<String>,
    /// Si el cierre queda vacio sin contar lo que entra por nombre de modulo
    /// (`Indice::por_modulo`). `cierre-vacio` se decide con esto: una palabra
    /// de la orden que case por azar con un script de la raiz (`cargo test`
    /// con un `test.bat`) no salva un glob de `confianza_incluye` mal escrito
    /// (H1 de la ronda 1 de TASK-197).
    pub vacio_sin_modulos: bool,
}

/// Por que no se pudo calcular el cierre.
#[derive(Debug)]
pub enum ErrorCierre {
    /// Un fichero del cierre no se pudo leer.
    Lectura(std::io::Error),
    /// Un glob de `confianza_incluye` no compila (falla cerrado).
    Glob {
        /// El glob tal como esta en la configuracion.
        glob: String,
        /// Lo que dice el compilador de globs.
        error: String,
    },
}

fn compilar_globs(incluye: &[String]) -> Result<Vec<GlobMatcher>, ErrorCierre> {
    incluye
        .iter()
        .map(|g| {
            crate::glob::compilar(g, crate::glob::Mayusculas::SegunSistema).map_err(|error| {
                ErrorCierre::Glob {
                    glob: g.clone(),
                    error,
                }
            })
        })
        .collect()
}

/// Calcula el cierre de `orden` en `raiz`. Con `cache`, un fichero con el
/// mismo `(tamano, mtime)` que su entrada no se vuelve a leer.
pub fn calcular(
    raiz: &Path,
    indice: &Indice,
    orden: &str,
    incluye: &[String],
    cache: Option<&[Fichero]>,
) -> Result<Cierre, ErrorCierre> {
    let cache: HashMap<&str, &Fichero> = cache
        .unwrap_or_default()
        .iter()
        .map(|f| (f.ruta.as_str(), f))
        .collect();
    // La orden nombra lo que ejecuta: entra todo fichero versionado que
    // nombre, no solo los scripts (TASK-190). Lo que nombran los scripts por
    // dentro sigue limitado a scripts.
    let mut pendientes: Vec<String> = candidatos(orden, "")
        .iter()
        .filter_map(|c| indice.versionado(c).map(str::to_owned))
        .collect();
    pendientes.extend(indice.por_nombre(orden));
    let mut globs_vacios = Vec::new();
    for (texto, g) in incluye.iter().zip(compilar_globs(incluye)?) {
        let antes = pendientes.len();
        pendientes.extend(indice.todas.iter().filter(|r| g.is_match(r)).cloned());
        if pendientes.len() == antes {
            globs_vacios.push(texto.clone());
        }
    }
    let mut vistos: BTreeMap<String, Fichero> = BTreeMap::new();
    let mut hasheados = 0u64;
    let mut vacio_sin_modulos = false;
    // TASK-197 (IMP-2 de TASK-190): lo que la orden ejecuta por nombre de
    // modulo (`python -m chequeo`) entra siempre, se declare o no
    // `confianza_incluye`; no basta para confiar (`nombra_ejecutable`). Se
    // siembra en una segunda pasada para saber si, sin ello, el cierre estaba
    // vacio (`vacio_sin_modulos`).
    for pasada in 0..2 {
        if pasada == 1 {
            vacio_sin_modulos = vistos.is_empty();
            pendientes.extend(indice.por_modulo(orden));
        }
        while let Some(rel) = pendientes.pop() {
            if vistos.contains_key(&rel) {
                continue;
            }
            let ruta = raiz.join(&rel);
            // Versionado pero borrado del arbol: no se ejecuta; que falte cambia
            // la huella.
            let Ok(meta) = std::fs::metadata(&ruta) else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let (tamano, mtime) = (meta.len(), mtime_ns(&meta));
            let escanea = es_script(&rel) && tamano <= MAX_ESCANEO;
            let f = match cache.get(rel.as_str()) {
                // Sin `mtime` del sistema (0) no hay cache: se lee siempre.
                Some(c) if c.tamano == tamano && c.mtime == mtime && mtime != 0 => {
                    // Los scripts de nombre raro dependen del indice actual, no
                    // de la cache: si el repo tiene alguno, el texto se vuelve a
                    // leer (sin hashear) para buscar su nombre.
                    if escanea && !indice.raros.is_empty() {
                        let datos = std::fs::read(&ruta).map_err(ErrorCierre::Lectura)?;
                        pendientes.extend(indice.por_nombre(&String::from_utf8_lossy(&datos)));
                    }
                    (*c).clone()
                }
                _ => {
                    let datos = std::fs::read(&ruta).map_err(ErrorCierre::Lectura)?;
                    hasheados += datos.len() as u64;
                    let dir = rel.rsplit_once('/').map_or("", |(d, _)| d);
                    let candidatos = if escanea {
                        let texto = String::from_utf8_lossy(&datos);
                        pendientes.extend(indice.por_nombre(&texto));
                        candidatos(&texto, dir)
                    } else {
                        Vec::new()
                    };
                    Fichero {
                        ruta: rel.clone(),
                        tamano,
                        mtime,
                        sha: distribucion::sha256::hex(&datos),
                        candidatos,
                    }
                }
            };
            for c in &f.candidatos {
                if let Some(r) = indice.script(c)
                    && !vistos.contains_key(r)
                {
                    pendientes.push(r.to_owned());
                }
            }
            vistos.insert(rel, f);
        }
    }
    Ok(Cierre {
        ficheros: vistos.into_values().collect(),
        hasheados,
        globs_vacios,
        vacio_sin_modulos,
    })
}

/// Huella de la orden, de los globs y del contenido del cierre.
pub fn huella(orden: &str, incluye: &[String], ficheros: &[Fichero]) -> String {
    let mut globs: Vec<&str> = incluye.iter().map(String::as_str).collect();
    globs.sort_unstable();
    let mut s = format!("orden\0{orden}\0incluye\0{}\0", globs.join("\0"));
    for f in ficheros {
        s.push_str(&f.ruta);
        s.push('\0');
        s.push_str(&f.sha);
        s.push('\n');
    }
    distribucion::sha256::hex(s.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4D-07: la huella es el sha256 de su texto con el hex de
    /// `distribucion`; el valor esperado sale de `sha256sum`.
    #[test]
    fn huella_es_el_sha256_esperado() {
        assert_eq!(
            huella("tc2 verificar", &[], &[]),
            "0f1d4e6fa91a48f7faa072dd0dd09786db7383bfabe10124db450168dad88ccf"
        );
    }

    #[test]
    fn candidatos_resuelven_dp0_barras_y_puntos() {
        let c = candidatos(
            r#"call "%~dp0lib\paso.bat" && python -I ../x.py"#,
            "scripts",
        );
        assert!(c.contains(&"scripts/lib/paso.bat".to_owned()), "{c:?}");
        assert!(c.contains(&"x.py".to_owned()), "{c:?}");
        // Tokens sin forma de ruta no cuentan.
        assert!(!c.iter().any(|x| x == "call" || x == "python"), "{c:?}");
        assert_eq!(normalizar("", "../fuera.sh"), None);
        assert_eq!(normalizar("", "/abs.sh"), None);
    }

    #[test]
    fn script_por_extension() {
        assert!(es_script("scripts/v.BAT"));
        assert!(es_script("scripts/verificar"));
        assert!(!es_script("README.md"));
    }

    /// Ronda 1, IMP-2: un glob de `confianza_incluye` que no compila no se
    /// ignora (aunque la config ya lo rechace, el cierre falla cerrado solo).
    #[test]
    fn un_glob_invalido_es_error_del_cierre() {
        let indice = Indice::de_ls_files("a.sh\0");
        let r = calcular(
            Path::new("."),
            &indice,
            "sh a.sh",
            &["x/[".to_owned()],
            None,
        );
        assert!(
            matches!(r, Err(ErrorCierre::Glob { ref glob, .. }) if glob == "x/["),
            "{:?}",
            r.err()
        );
    }

    /// TASK-197, criterio 1: `python -m chequeo` ejecuta `chequeo.py` de la
    /// raiz sin nombrarlo por ruta; `.\chequeo` lo resuelve `cmd` por
    /// `PATHEXT`. Los tokens con forma de ruta (`chequeo.py`) los sigue
    /// `candidatos`, no `por_modulo`.
    #[test]
    fn por_modulo_resuelve_un_nombre_desnudo_a_un_script_de_la_raiz() {
        let indice = Indice::de_ls_files("chequeo.py\0chequeo.sh\0tools/otro.bat\0README.md\0");
        assert_eq!(
            indice.por_modulo("python -m chequeo tools/otro.bat"),
            ["chequeo.py", "chequeo.sh"]
        );
        assert_eq!(
            indice.por_modulo(r".\chequeo tools\otro.bat"),
            ["chequeo.py", "chequeo.sh"]
        );
        assert!(indice.por_modulo("sh chequeo.py").is_empty());
        assert!(indice.por_modulo("python -m otro README").is_empty());
    }

    /// TASK-197, criterio 2: solo ficheros de la raiz, nunca carpetas ni
    /// scripts de carpetas, aunque el token case con su nombre (`src`,
    /// `test`, `chequeo`).
    #[test]
    fn por_modulo_no_mete_carpetas_ni_scripts_de_carpetas() {
        let indice = Indice::de_ls_files("src/main.rs\0test/a.py\0src/chequeo.py\0tools/build\0");
        assert!(indice.por_modulo("cargo test src").is_empty());
        assert!(indice.por_modulo("python -m chequeo").is_empty());
        assert!(indice.por_modulo("sh build").is_empty());
    }

    /// Carpeta temporal de un test de `calcular`, con `ficheros` escritos.
    #[allow(clippy::unwrap_used)]
    fn raiz_con(nombre: &str, ficheros: &[&str]) -> std::path::PathBuf {
        let raiz =
            std::env::temp_dir().join(format!("tc2-cierre-197-{}-{nombre}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        for f in ficheros {
            let ruta = raiz.join(f);
            std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            std::fs::write(ruta, format!("contenido de {f}\n")).unwrap();
        }
        raiz
    }

    /// Las rutas del cierre de `orden`, con `incluye`.
    #[allow(clippy::unwrap_used)]
    fn rutas_del_cierre(
        raiz: &Path,
        ficheros: &[&str],
        orden: &str,
        incluye: &[&str],
    ) -> Vec<String> {
        let indice = Indice::de_ls_files(&format!("{}\0", ficheros.join("\0")));
        let incluye: Vec<String> = incluye.iter().map(|g| (*g).to_owned()).collect();
        let c = calcular(raiz, &indice, orden, &incluye, None).unwrap();
        c.ficheros.into_iter().map(|f| f.ruta).collect()
    }

    /// TASK-197, criterio 1 y modo 2 de riesgos: el modulo de la orden entra
    /// en el cierre siempre, y suma a `confianza_incluye` (no lo sustituye).
    #[test]
    #[allow(clippy::unwrap_used)]
    fn el_modulo_de_la_orden_entra_con_y_sin_confianza_incluye() {
        let fs = [
            "chequeo.py",
            "tools/otro.bat",
            "tools/extra.bat",
            "src/lib.rs",
        ];
        let raiz = raiz_con("suma", &fs);
        let orden = "python -m chequeo tools/otro.bat";
        assert_eq!(
            rutas_del_cierre(&raiz, &fs, orden, &[]),
            ["chequeo.py", "tools/otro.bat"]
        );
        assert_eq!(
            rutas_del_cierre(&raiz, &fs, orden, &["tools/**"]),
            ["chequeo.py", "tools/extra.bat", "tools/otro.bat"]
        );
        std::fs::remove_dir_all(raiz).unwrap();
    }

    /// Ronda 1, H1: una palabra de la orden que casa por azar con un script de
    /// la raiz (`cargo test` con `test.bat`) suma al cierre pero no lo hace no
    /// vacio para `cierre-vacio` (`vacio_sin_modulos`): un glob mal escrito
    /// sigue fallando cerrado.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn el_cierre_vacio_no_cuenta_lo_que_entra_por_modulo() {
        let fs = ["test.bat", "tools/otro.bat"];
        let raiz = raiz_con("vacio", &fs);
        let indice = Indice::de_ls_files(&format!("{}\0", fs.join("\0")));
        let incluye = ["xtsk/**".to_owned()];
        let c = calcular(&raiz, &indice, "cargo test", &incluye, None).unwrap();
        assert_eq!(c.ficheros.len(), 1);
        assert!(c.vacio_sin_modulos);
        let c = calcular(&raiz, &indice, "cargo test tools/otro.bat", &incluye, None).unwrap();
        assert_eq!(c.ficheros.len(), 2);
        assert!(!c.vacio_sin_modulos);
        std::fs::remove_dir_all(raiz).unwrap();
    }

    /// Ronda 1, H5: `cmd` resuelve `.\chequeo` por `PATHEXT` y prueba `.exe`
    /// antes que `.bat`: ambos entran en el cierre.
    #[test]
    fn por_modulo_incluye_las_extensiones_de_pathext() {
        let indice =
            Indice::de_ls_files("chequeo.bat\0chequeo.exe\0chequeo.com\0chequeo.vbs\0chequeo.md\0");
        assert_eq!(
            indice.por_modulo(r".\chequeo"),
            ["chequeo.bat", "chequeo.com", "chequeo.exe", "chequeo.vbs"]
        );
    }

    /// Ronda 1, H3: en Windows y macOS el nombre desnudo casa sin distinguir
    /// mayusculas (`.\CHEQUEO` ejecuta `chequeo.bat`).
    #[test]
    fn por_modulo_no_distingue_mayusculas_en_windows_y_macos() {
        let indice = Indice::de_ls_files("chequeo.bat\0");
        let esperado: &[&str] = if cfg!(any(windows, target_os = "macos")) {
            &["chequeo.bat"]
        } else {
            &[]
        };
        assert_eq!(indice.por_modulo(r".\CHEQUEO"), esperado);
    }

    /// Ronda 1, H2: el modulo solo se busca en la orden, no en el texto de los
    /// scripts del cierre.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn por_modulo_no_se_aplica_al_texto_de_los_scripts() {
        let fs = ["run.sh", "chequeo.py"];
        let raiz = raiz_con("texto", &fs);
        std::fs::write(raiz.join("run.sh"), "python -m chequeo\n").unwrap();
        assert_eq!(rutas_del_cierre(&raiz, &fs, "sh run.sh", &[]), ["run.sh"]);
        std::fs::remove_dir_all(raiz).unwrap();
    }

    /// TASK-197, criterio 2: lo que la orden no nombra (`src/lib.rs`) no
    /// entra, ni el nombre de una carpeta homonima del token `src`.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn el_resto_del_arbol_no_entra_en_el_cierre() {
        let fs = [
            "chequeo.py",
            "tools/otro.bat",
            "src/lib.rs",
            "src/chequeo.py",
        ];
        let raiz = raiz_con("resto", &fs);
        assert_eq!(
            rutas_del_cierre(&raiz, &fs, "python -m chequeo tools/otro.bat src", &[]),
            ["chequeo.py", "tools/otro.bat"]
        );
        std::fs::remove_dir_all(raiz).unwrap();
    }

    /// TASK-190 SEG-10 sigue valiendo: casar un modulo suma al cierre pero no
    /// basta para confiar (`nombra_ejecutable` no lo cuenta).
    #[test]
    fn un_modulo_no_basta_para_nombrar_un_ejecutable() {
        let indice = Indice::de_ls_files("chequeo.py\0chequeo\0");
        assert!(!nombra_ejecutable(&indice, "python -m chequeo"));
        assert!(!nombra_ejecutable(&indice, "sh chequeo"));
    }
}
