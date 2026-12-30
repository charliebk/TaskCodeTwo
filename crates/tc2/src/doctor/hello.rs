//! Aviso `entorno hello` (TASK-257): si Windows Hello puede usar la cara.
//!
//! La confirmacion `--confirmar so` (TASK-245) firma con una clave `-sk` y
//! Windows Hello pone el bit de presencia. Con la cara basta estar delante
//! de la pantalla: el gesto es presencia, no intencion (nota TASK-257 de la
//! adenda TASK-245 del ADR F11-1). Carlos acepto ese riesgo el 2026-12-25;
//! `doctor` lo dice con un `aviso` (no `falla`: el codigo de salida no
//! cambia).
//!
//! Se lee, sin privilegios y sin escribir nada, `reg query` de
//! [`CLAVE_WINBIO`] (`FaceBioUnitConfigured`, `SensorInfo\AvailableFactors` y
//! `AccountInfo\<SID>\EnrolledFactors` del usuario; formato independiente
//! del idioma) y el SID con `whoami /user`. Los dos por ruta absoluta de
//! `System32` ([`REG_SISTEMA`], [`WHOAMI_SISTEMA`]), con plazo ([`ESPERA`]).
//! No se mira el sensor virtual `Bootstrap` (existe en todo Windows 11) ni
//! la cuenta `.DEFAULT` ni la de otro usuario. Solo la cara ([`CARA`]): el
//! iris queda fuera (D4).
//!
//! Sin validar en un equipo con cara: el formato se midio en uno solo con
//! PIN (2026-12-30). Por eso las tres senales van en OR.

use std::process::Command;
use std::time::Duration;

use super::{Estado, Hallazgo};

/// `reg.exe` de Windows, por ruta absoluta (no el del `PATH`).
pub const REG_SISTEMA: &str = r"C:\Windows\System32\reg.exe";

/// `whoami.exe` de Windows, por ruta absoluta (no el del `PATH`).
pub const WHOAMI_SISTEMA: &str = r"C:\Windows\System32\whoami.exe";

/// La clave de la biometria de Windows (`WinBio`).
pub const CLAVE_WINBIO: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\WinBio";

/// El bit de la cara en las mascaras de factores (`0x8` huella, `0x10`
/// iris).
pub const CARA: u32 = 0x2;

/// Lo que se espera a `reg.exe` y a `whoami.exe`.
pub const ESPERA: Duration = Duration::from_secs(10);

/// Arreglo del aviso: donde se explica el riesgo y que hacer.
pub const ARREGLO: &str = "ver-adenda-TASK-245-F11-1";

/// Lo que dice el registro de la biometria.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Factores {
    /// `FaceBioUnitConfigured` distinto de 0.
    pub configurada: bool,
    /// `SensorInfo\AvailableFactors` (mascara).
    pub disponibles: u32,
    /// `AccountInfo\<SID>\EnrolledFactors` del usuario (0 si no esta);
    /// `None` si no se sabe el SID.
    pub inscritos: Option<u32>,
}

/// De donde salen los [`Factores`] (en produccion, [`BiometriaDelSistema`];
/// en los tests, un doble).
pub trait Biometria {
    /// Los factores, o por que no se pudieron leer.
    fn factores(&self) -> Result<Factores, String>;
}

/// El SID de la linea CSV de `whoami /user /fo csv /nh`
/// (`"equipo\usuario","S-1-5-21-..."`); `None` si no se entiende.
pub fn sid_de(whoami: &str) -> Option<String> {
    let linea = whoami.lines().map(str::trim).find(|l| !l.is_empty())?;
    let sid = linea.rsplit(',').next()?.trim().trim_matches('"');
    let valido = sid.starts_with("S-1-")
        && sid
            .get(4..)
            .is_some_and(|r| r.chars().all(|c| c.is_ascii_digit() || c == '-'));
    valido.then(|| sid.to_owned())
}

/// Un `REG_DWORD` en hexadecimal (`0x2`).
fn dword(v: &str) -> Option<u32> {
    u32::from_str_radix(v.strip_prefix("0x")?, 16).ok()
}

/// Los [`Factores`] de la salida de `reg query <CLAVE_WINBIO> /s` (funcion
/// pura). `EnrolledFactors` solo cuenta bajo `AccountInfo\<sid>`; sin `sid`,
/// `inscritos` es `None`. Una salida vacia (no existe la clave) no tiene
/// nada.
pub fn factores_de(reg: &str, sid: Option<&str>) -> Factores {
    let raiz = r"\Microsoft\Windows\CurrentVersion\WinBio";
    let cuenta = sid.map(|s| format!(r"{raiz}\AccountInfo\{s}").to_ascii_lowercase());
    let mut f = Factores {
        inscritos: sid.map(|_| 0),
        ..Factores::default()
    };
    let mut clave = String::new();
    for l in reg.lines() {
        if l.starts_with("HKEY_") {
            clave = l.trim().to_ascii_lowercase();
            continue;
        }
        let mut partes = l.split_whitespace();
        let (Some(nombre), Some(_tipo), Some(valor)) =
            (partes.next(), partes.next(), partes.next())
        else {
            continue;
        };
        let Some(v) = dword(valor) else { continue };
        let en = |sufijo: &str| clave.ends_with(&sufijo.to_ascii_lowercase());
        match nombre {
            "FaceBioUnitConfigured" if en(raiz) => f.configurada = v != 0,
            "AvailableFactors" if en(&format!(r"{raiz}\SensorInfo")) => f.disponibles = v,
            "EnrolledFactors" if cuenta.as_deref().is_some_and(|c| clave.ends_with(c)) => {
                f.inscritos = Some(v);
            }
            _ => {}
        }
    }
    f
}

/// El hallazgo `entorno hello` (funcion pura): `aviso
/// motivo=cara-es-presencia inscrita=<si|no|desconocido>` si la cara esta
/// configurada, disponible o inscrita; `ok` sin cara; `no-comprobado
/// motivo=hello-ilegible` si no se pudo leer.
pub fn hallazgo(r: &Result<Factores, String>) -> Hallazgo {
    let h = |e: Estado| Hallazgo::nuevo("entorno", "hello", e);
    let f = match r {
        Ok(f) => f,
        Err(_) => return h(Estado::NoComprobado).motivo("hello-ilegible"),
    };
    let inscrita = f.inscritos.map(|i| i & CARA != 0);
    let cara = f.configurada || f.disponibles & CARA != 0 || inscrita == Some(true);
    if !cara {
        return h(Estado::Ok);
    }
    let texto = match inscrita {
        Some(true) => "si",
        Some(false) => "no",
        None => "desconocido",
    };
    h(Estado::Aviso)
        .motivo("cara-es-presencia")
        .con("inscrita", texto)
        .arreglo(ARREGLO)
}

/// La salida de `programa args` con [`ESPERA`]: `Ok(None)` si acabo con
/// codigo 1 y sin stdout (`reg query` de una clave que no existe), `Err` si
/// no se pudo lanzar, se agoto el plazo u otro codigo.
fn salida_de(programa: &str, args: &[&str]) -> Result<Option<String>, String> {
    let mut c = Command::new(programa);
    c.args(args);
    let s = crate::actualizar_cli::ejecutar_con_limite(c, ESPERA)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("{programa}: sin respuesta"))?;
    let stdout = String::from_utf8_lossy(&s.stdout).into_owned();
    match s.status.code() {
        Some(0) => Ok(Some(stdout)),
        Some(1) if stdout.trim().is_empty() => Ok(None),
        c => Err(format!("{programa}: codigo {c:?}")),
    }
}

/// La lectura real: `reg.exe` y `whoami.exe` de `System32`, solo lectura.
#[derive(Debug, Clone, Copy)]
pub struct BiometriaDelSistema;

impl Biometria for BiometriaDelSistema {
    fn factores(&self) -> Result<Factores, String> {
        let reg = salida_de(REG_SISTEMA, &["query", CLAVE_WINBIO, "/s"])?.unwrap_or_default();
        // Sin SID se sigue: `inscrita=desconocido`.
        let sid = salida_de(WHOAMI_SISTEMA, &["/user", "/fo", "csv", "/nh"])
            .ok()
            .flatten()
            .and_then(|w| sid_de(&w));
        Ok(factores_de(&reg, sid.as_deref()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SID: &str = "S-1-5-21-421967918-43349867-981546237-1001";

    /// La salida medida el 2026-12-30 (equipo solo con PIN), con `{cara}`
    /// en `FaceBioUnitConfigured`, `{disp}` en `AvailableFactors`, `{def}`
    /// en `.DEFAULT` y `extra` (cuentas de mas) al final de `AccountInfo`.
    fn reg(cara: &str, disp: &str, def: &str, extra: &str) -> String {
        format!(
            "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WinBio\r\n    SecureBioAvailabilityInCensus    REG_DWORD    0xc\r\n    ESSCapableOnLastStart    REG_DWORD    0x0\r\n    FaceBioUnitConfigured    REG_DWORD    {cara}\r\n    EnableESSPreviousValue    REG_DWORD    0x1\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WinBio\\AccountInfo\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WinBio\\AccountInfo\\.DEFAULT\r\n    EnrolledFactors    REG_DWORD    {def}\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WinBio\\AccountInfo\\.DEFAULT\\Policy\\00000002\r\n    AntiSpoofing    REG_DWORD    0x0\r\n{extra}\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WinBio\\SensorInfo\r\n    AvailableFactors    REG_DWORD    {disp}\r\n\r\n"
        )
    }

    /// `AccountInfo\<sid>` con `EnrolledFactors` `v`.
    fn cuenta(sid: &str, v: &str) -> String {
        format!(
            "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WinBio\\AccountInfo\\{sid}\r\n    EnrolledFactors    REG_DWORD    {v}\r\n"
        )
    }

    fn linea(reg: &str, sid: Option<&str>) -> String {
        hallazgo(&Ok(factores_de(reg, sid))).linea()
    }

    /// T2.1 (TASK-257): la cara configurada, disponible o inscrita en el SID
    /// propio avisa, con `inscrita=` segun `EnrolledFactors` del usuario; la
    /// huella sola, `.DEFAULT` u otro SID con la cara no; sin SID,
    /// `inscrita=desconocido`; sin clave, `ok`; sin poder leer,
    /// `no-comprobado`. `sid_de` con la linea CSV medida y con basura.
    #[test]
    fn t257_factores_y_hallazgo_de_hello() {
        let ok = "entorno hello ok";
        let aviso = |i: &str| {
            format!(
                "entorno hello aviso motivo=cara-es-presencia inscrita={i} arreglo=ver-adenda-TASK-245-F11-1"
            )
        };
        // Lo medido en el equipo de la parada 2: todo a 0, sin cuenta propia.
        let medido = reg("0x0", "0x0", "0x0", "");
        assert_eq!(
            factores_de(&medido, Some(SID)),
            Factores {
                configurada: false,
                disponibles: 0,
                inscritos: Some(0),
            }
        );
        assert_eq!(linea(&medido, Some(SID)), ok);
        assert_eq!(linea(&reg("0x0", "0x2", "0x0", ""), Some(SID)), aviso("no"));
        assert_eq!(linea(&reg("0x1", "0x0", "0x0", ""), Some(SID)), aviso("no"));
        let propia = reg("0x0", "0x0", "0x0", &cuenta(SID, "0xa"));
        assert_eq!(linea(&propia, Some(SID)), aviso("si"));
        // Solo la huella, en todas partes: sin aviso.
        let huella = reg("0x0", "0x8", "0x8", &cuenta(SID, "0x8"));
        assert_eq!(linea(&huella, Some(SID)), ok);
        // La cara solo en `.DEFAULT` y en otra cuenta: no es del usuario.
        let ajenas = reg("0x0", "0x0", "0x2", &cuenta("S-1-5-21-1-2-3-1002", "0x2"));
        assert_eq!(factores_de(&ajenas, Some(SID)).inscritos, Some(0));
        assert_eq!(linea(&ajenas, Some(SID)), ok);
        // Sin SID: no se sabe si esta inscrita.
        assert_eq!(
            linea(&reg("0x0", "0x2", "0x0", &cuenta(SID, "0x2")), None),
            aviso("desconocido")
        );
        // Sin la clave (`reg` sale con 1 y nada): sin cara.
        assert_eq!(linea("", Some(SID)), ok);
        assert_eq!(
            hallazgo(&Err("reg.exe: sin respuesta".to_owned())).linea(),
            "entorno hello no-comprobado motivo=hello-ilegible"
        );
        assert_eq!(
            sid_de("\"nullcad\\nullcad2025\",\"S-1-5-21-421967918-43349867-981546237-1001\"\r\n")
                .as_deref(),
            Some(SID)
        );
        for basura in ["", "\r\n", "hola", "\"a\",\"S-1-x\"", "\"a\",\"T-1-5\""] {
            assert_eq!(sid_de(basura), None, "{basura:?}");
        }
    }
}
