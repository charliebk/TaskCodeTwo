//! `tc2 version [--json]` y `tc2 compatible --protocolo A-B` (F2-12, ADR
//! F1-14 punto 5): lo que el lanzador del plugin pregunta a un `tc2`
//! instalado aparte para decidir si lo usa.
//!
//! `version --json` devuelve exactamente `{"version", "protocolo", "target",
//! "sha256"}`. El sha256 es el del fichero del propio ejecutable: sirve para
//! compararlo con `cli.lock`, pero quien comprueba es siempre otro proceso
//! (punto 4): un binario manipulado podria mentir sobre si mismo.

use std::path::{Path, PathBuf};

use distribucion::Target;

use crate::contrato::{Informe, Resultado, cadena_json};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;
use crate::instalacion::Modo;

/// Protocolo entre el plugin y el CLI: sube cuando cambia algo que el plugin
/// usa (subcomandos, `--json`, codigos de salida). ADR F1-14, punto 5. Es
/// el de la caja `distribucion`, el mismo que escribe `cargo xtask cli-lock`.
pub const PROTOCOLO: u32 = distribucion::PROTOCOLO;

/// Nombre de la orden `version`.
pub const VERSION: &str = "version";
/// Nombre de la orden `compatible`.
pub const COMPATIBLE: &str = "compatible";

/// Lo que devuelve `version`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatosVersion {
    /// Version del CLI.
    pub version: String,
    /// [`PROTOCOLO`].
    pub protocolo: u32,
    /// Alias de P12 (`win-x64`...) o `<os>-<arch>` fuera de P12.
    pub target: String,
    /// sha256 del fichero del ejecutable.
    pub sha256: String,
}

impl DatosVersion {
    /// El JSON de una linea con exactamente las cuatro claves, en este orden.
    pub fn json(&self) -> String {
        format!(
            "{{\"version\":{},\"protocolo\":{},\"target\":{},\"sha256\":{}}}",
            cadena_json(&self.version),
            self.protocolo,
            cadena_json(&self.target),
            cadena_json(&self.sha256)
        )
    }
}

/// Alias de P12 de este binario o, fuera de P12, `<os>-<arch>`.
pub fn target_actual() -> String {
    Target::actual().map_or_else(
        || format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
        |t| t.alias.to_owned(),
    )
}

/// El ejecutable de este proceso (`current_exe`), o el informe `{op} error`
/// de [`ilegible`] si no se sabe (4D-56: `version` y `actualizar --cli`).
pub(crate) fn ejecutable(op: &str) -> Result<PathBuf, Informe> {
    std::env::current_exe().map_err(|e| ilegible(op, Path::new("current_exe"), e))
}

/// Informe `{op} error` de que el ejecutable de `ruta` no se lee
/// (`NO_SE_LEE_EL_EJECUTABLE`, sin `ruta=` en la linea).
fn ilegible(op: &str, ruta: &Path, e: impl std::fmt::Display) -> Informe {
    crate::lectura::no_se_lee(op, &txt::NO_SE_LEE_EL_EJECUTABLE, ruta, e, false)
}

/// Datos de `version` para el ejecutable de `ruta`.
pub fn datos(ruta: &Path) -> Result<DatosVersion, Informe> {
    let bytes = std::fs::read(ruta).map_err(|e| ilegible(VERSION, ruta, e))?;
    Ok(DatosVersion {
        version: crate::VERSION.to_owned(),
        protocolo: PROTOCOLO,
        target: target_actual(),
        sha256: distribucion::sha256::hex(&bytes),
    })
}

/// `version` sin `--json`: la linea de contrato.
pub fn informe(d: &DatosVersion) -> Informe {
    Informe::nuevo(VERSION, Resultado::Ok)
        .con("version", d.version.clone())
        .con("protocolo", d.protocolo.to_string())
        .con("target", d.target.clone())
        .con("sha256", d.sha256.clone())
}

/// Un rango de protocolo `A-B` (o `A`, que es `A-A`), con `A <= B`.
pub fn leer_rango(texto: &str) -> Option<(u32, u32)> {
    let numero = |t: &str| {
        (!t.is_empty() && t.len() <= 9 && t.bytes().all(|b| b.is_ascii_digit()))
            .then(|| t.parse::<u32>().ok())
            .flatten()
    };
    let (a, b) = match texto.split_once('-') {
        Some((a, b)) => (numero(a)?, numero(b)?),
        None => {
            let a = numero(texto)?;
            (a, a)
        }
    };
    (a <= b).then_some((a, b))
}

/// `compatible --protocolo A-B` sobre este `tc2`, que gestiona `modo`
/// ([`crate::instalacion::Entorno::modo`]): `ok` si [`PROTOCOLO`] cae en el
/// rango; si no, `rechazada` (3) con `motivo=protocolo-incompatible` y el
/// arreglo de [`fuera_de_rango`]. Lo pregunta el lanzador del plugin a un
/// `tc2` instalado aparte y propaga su salida tal cual (D1 de TASK-114).
pub fn compatible(args: &[String], modo: Modo) -> Informe {
    let rango = match args {
        [p, r] if p == "--protocolo" => leer_rango(r).map(|x| (x, r.as_str())),
        _ => None,
    };
    let Some(((a, b), texto)) = rango else {
        return Informe::nuevo(COMPATIBLE, Resultado::Uso)
            .con("motivo", "argumentos")
            .diagnostico(&txt::USO_COMPATIBLE);
    };
    let base = |r| {
        Informe::nuevo(COMPATIBLE, r)
            .con("protocolo", PROTOCOLO.to_string())
            .con("rango", texto)
    };
    if (a..=b).contains(&PROTOCOLO) {
        return base(Resultado::Ok);
    }
    fuera_de_rango(base(Resultado::Rechazada), modo, PROTOCOLO > b, texto)
}

/// El arreglo de un protocolo fuera de rango, segun hacia donde va el
/// desajuste y quien gestiona este `tc2` (D1 de TASK-114):
///
/// - este `tc2` es mas nuevo que el rango (`mas_nuevo`): el viejo es el
///   plugin, y se actualiza el plugin;
/// - es mas viejo: se actualiza este `tc2` con quien lo gestiona: el
///   instalador (`tc2 actualizar --cli`), el plugin (es el de su cache, donde
///   `actualizar --cli` se niega con `gestionado-por-plugin`) o su gestor de
///   paquetes.
fn fuera_de_rango(informe: Informe, modo: Modo, mas_nuevo: bool, rango: &str) -> Informe {
    let informe = informe.con("motivo", "protocolo-incompatible");
    let mensaje = |m: &'static crate::i18n::Texto| {
        Mensaje::nuevo(m)
            .con("protocolo", PROTOCOLO.to_string())
            .con("rango", rango)
    };
    match (mas_nuevo, modo) {
        (true, _) | (false, Modo::Plugin) => informe
            .con("arreglo", "actualizar-el-plugin")
            .diagnostico(mensaje(&txt::PROTOCOLO_INCOMPATIBLE_PLUGIN)),
        (false, Modo::Instalador) => informe
            .con("arreglo", "tc2 actualizar --cli")
            .diagnostico(mensaje(&txt::PROTOCOLO_INCOMPATIBLE)),
        (false, Modo::Gestor(g)) => informe
            .con("arreglo", "actualizar-con-el-gestor")
            .con("gestor", g)
            .diagnostico(mensaje(&txt::PROTOCOLO_INCOMPATIBLE_GESTOR).con("gestor", g)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4D-56: el fallo de `current_exe` es `{op} error` sin `ruta=` en la
    /// linea, y el diagnostico dice `current_exe` y el error.
    #[test]
    fn ilegible_sin_ruta_en_la_linea() {
        let i = ilegible(VERSION, Path::new("current_exe"), "sin permiso");
        assert_eq!(i.linea(), "version error");
        assert_eq!(
            i.diagnostico_en(crate::i18n::Idioma::Es).as_deref(),
            Some("no se puede leer el ejecutable de tc2 (current_exe): sin permiso")
        );
    }

    #[test]
    fn rangos_de_protocolo() {
        assert_eq!(leer_rango("1-1"), Some((1, 1)));
        assert_eq!(leer_rango("1-3"), Some((1, 3)));
        assert_eq!(leer_rango("2"), Some((2, 2)));
        for malo in ["", "-", "1-", "-1", "3-1", "a-b", "1-2-3", "+1-2", "1 - 2"] {
            assert_eq!(leer_rango(malo), None, "{malo}");
        }
    }

    /// D1 de TASK-114: el arreglo segun la direccion del desajuste y quien
    /// gestiona el `tc2`: el instalador se actualiza solo, la cache del plugin
    /// y un plugin viejo con el plugin, y un gestor con el gestor.
    #[test]
    fn el_arreglo_depende_de_la_direccion_y_del_modo() {
        let mas_viejo = format!("{}-{}", PROTOCOLO + 1, PROTOCOLO + 2);
        let mas_nuevo = format!("0-{}", PROTOCOLO - 1);
        let linea = |rango: &str, modo| {
            compatible(&["--protocolo".to_owned(), rango.to_owned()], modo).linea()
        };
        let fin = |rango: &str, arreglo: &str| {
            format!(
                "compatible rechazada protocolo={PROTOCOLO} rango={rango} motivo=protocolo-incompatible arreglo={arreglo}"
            )
        };
        assert_eq!(
            linea(&mas_viejo, Modo::Instalador),
            fin(&mas_viejo, "tc2%20actualizar%20--cli")
        );
        assert_eq!(
            linea(&mas_viejo, Modo::Plugin),
            fin(&mas_viejo, "actualizar-el-plugin")
        );
        assert_eq!(
            linea(&mas_viejo, Modo::Gestor("scoop")),
            format!(
                "{} gestor=scoop",
                fin(&mas_viejo, "actualizar-con-el-gestor")
            )
        );
        for modo in [Modo::Instalador, Modo::Plugin, Modo::Gestor("npm")] {
            assert_eq!(
                linea(&mas_nuevo, modo),
                fin(&mas_nuevo, "actualizar-el-plugin"),
                "{modo:?}"
            );
        }
        let gestor = compatible(
            &["--protocolo".to_owned(), mas_viejo.clone()],
            Modo::Gestor("winget"),
        );
        assert!(
            gestor
                .diagnostico_en(crate::i18n::Idioma::Es)
                .is_some_and(|d| d.ends_with("arreglo=\"actualiza tc2 con winget\"")),
            "{:?}",
            gestor.diagnostico_en(crate::i18n::Idioma::Es)
        );
    }

    #[test]
    fn json_con_las_cuatro_claves() {
        let d = DatosVersion {
            version: "2.0.0".into(),
            protocolo: 1,
            target: "win-x64".into(),
            sha256: "ab".into(),
        };
        assert_eq!(
            d.json(),
            "{\"version\":\"2.0.0\",\"protocolo\":1,\"target\":\"win-x64\",\"sha256\":\"ab\"}"
        );
    }
}
