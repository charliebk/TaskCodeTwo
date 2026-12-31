//! Ordenes de solo lectura del sistema, con plazo (TASK-296, D1): las de
//! `doctor` (aviso `entorno hello`, TASK-257) y las del detector de
//! credenciales de persona ([`crate::credenciales_persona`]).
//!
//! Los programas de Windows van por ruta absoluta de `System32`
//! ([`REG_SISTEMA`], [`WHOAMI_SISTEMA`], [`FINDSTR_SISTEMA`],
//! [`CMDKEY_SISTEMA`]), no por el `PATH`; `gh` si sale del `PATH`, como
//! [`crate::presencia::GhAuthToken`]. Todo con [`ESPERA`].
//!
//! Para no meter en `tc2` el valor de un secreto, [`existe`] solo mira el
//! codigo de salida: stdout y stderr van a `Stdio::null()` (no
//! [`crate::actualizar_cli::ejecutar_con_limite`], que fuerza tuberias).

use std::process::{Command, Stdio};
use std::time::Duration;

/// `reg.exe` de Windows, por ruta absoluta (no el del `PATH`).
pub const REG_SISTEMA: &str = r"C:\Windows\System32\reg.exe";

/// `whoami.exe` de Windows, por ruta absoluta (no el del `PATH`).
pub const WHOAMI_SISTEMA: &str = r"C:\Windows\System32\whoami.exe";

/// `findstr.exe` de Windows, por ruta absoluta (no el del `PATH`).
pub const FINDSTR_SISTEMA: &str = r"C:\Windows\System32\findstr.exe";

/// `cmdkey.exe` de Windows, por ruta absoluta (no el del `PATH`).
pub const CMDKEY_SISTEMA: &str = r"C:\Windows\System32\cmdkey.exe";

/// Lo que se espera a cada orden.
pub const ESPERA: Duration = Duration::from_secs(10);

/// La salida de `programa args` con [`ESPERA`]: `Ok(None)` si acabo con
/// codigo 1 y sin stdout (`reg query` de una clave que no existe, `findstr`
/// sin coincidencias), `Err` si no se pudo lanzar, se agoto el plazo u otro
/// codigo.
pub fn salida_de(programa: &str, args: &[&str]) -> Result<Option<String>, String> {
    let mut c = Command::new(programa);
    c.args(args);
    let s = crate::actualizar_cli::ejecutar_con_limite(c, ESPERA)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("{programa}: sin respuesta"))?;
    let stdout = String::from_utf8_lossy(&s.stdout).into_owned();
    match s.status.code() {
        Some(0) => Ok(Some(stdout)),
        Some(1) if stdout.trim().is_empty() => Ok(None),
        c => Err(format!("{programa}:codigo={c:?}")),
    }
}

/// La salida de `programa args` (del `PATH`) con [`ESPERA`]: `Ok(None)` si
/// el programa no esta instalado, `Ok(Some(stdout))` con codigo 0 y `Err`
/// con otro codigo, sin respuesta o si no se pudo lanzar por otra causa.
pub fn salida_si_instalado(programa: &str, args: &[&str]) -> Result<Option<String>, String> {
    let mut c = Command::new(programa);
    c.args(args);
    let s = match crate::actualizar_cli::ejecutar_con_limite(c, ESPERA) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
        Ok(None) => return Err(format!("{programa}:sin-respuesta")),
        Ok(Some(s)) => s,
    };
    match s.status.code() {
        Some(0) => Ok(Some(String::from_utf8_lossy(&s.stdout).into_owned())),
        c => Err(format!("{programa}:codigo={c:?}")),
    }
}

/// Si `programa args` sale con 0 (`true`) o con 1 (`false`), sin leer nada
/// de lo que escribe: stdin, stdout y stderr a `Stdio::null()` (D4 de
/// TASK-296: `reg query <clave> /v <nombre>` no deja el valor en `tc2`).
/// Otro codigo, plazo agotado o sin poder lanzar: `Err` (falla cerrado).
pub fn existe(programa: &str, args: &[&str]) -> Result<bool, String> {
    let mut c = Command::new(programa);
    c.args(args);
    let mut hijo = crate::proceso::grupo_propio(&mut c)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    match crate::proceso::esperar_con_plazo(&mut hijo, ESPERA) {
        Ok(Some(s)) => match s.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            c => Err(format!("{programa}:codigo={c:?}")),
        },
        Ok(None) => Err(format!("{programa}:sin-respuesta")),
        Err(e) => Err(e.to_string()),
    }
}
