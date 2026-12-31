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

use std::path::Path;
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
    salida_si_instalado_con(programa, args, ESPERA)
}

/// [`salida_si_instalado`] con el plazo `plazo` (R1-SISTEMA: los tests
/// prueban el fallo cerrado del plazo agotado sin esperar [`ESPERA`]).
fn salida_si_instalado_con(
    programa: &str,
    args: &[&str],
    plazo: Duration,
) -> Result<Option<String>, String> {
    let mut c = Command::new(programa);
    c.args(args);
    let s = match crate::actualizar_cli::ejecutar_con_limite(c, plazo) {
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
    existe_con(programa, args, None, ESPERA)
}

/// [`existe`] lanzado con `dir` como carpeta de trabajo (R2-FINDSTR-ANSI:
/// `findstr` no abre una ruta con caracteres fuera de la pagina ANSI y sale
/// con 1, como si no hubiera coincidencias; con la carpeta como carpeta de
/// trabajo y el nombre relativo en ASCII si la abre).
pub fn existe_en(programa: &str, args: &[&str], dir: &Path) -> Result<bool, String> {
    existe_con(programa, args, Some(dir), ESPERA)
}

/// [`existe`] con la carpeta de trabajo `dir` y el plazo `plazo`
/// (R1-SISTEMA, como [`salida_si_instalado_con`]).
fn existe_con(
    programa: &str,
    args: &[&str],
    dir: Option<&Path>,
    plazo: Duration,
) -> Result<bool, String> {
    let mut c = Command::new(programa);
    c.args(args);
    if let Some(d) = dir {
        c.current_dir(d);
    }
    let mut hijo = crate::proceso::grupo_propio(&mut c)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    match crate::proceso::esperar_con_plazo(&mut hijo, plazo) {
        Ok(Some(s)) => match s.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            c => Err(format!("{programa}:codigo={c:?}")),
        },
        Ok(None) => Err(format!("{programa}:sin-respuesta")),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// `cmd.exe` de Windows, por ruta absoluta.
    const CMD: &str = r"C:\Windows\System32\cmd.exe";
    /// `ping.exe` de Windows: con `-n 5` tarda unos 4 s.
    const PING: &str = r"C:\Windows\System32\ping.exe";
    /// Un plazo que `ping -n 5` no cumple.
    const CORTO: Duration = Duration::from_millis(300);

    /// R1-SISTEMA: [`existe`] solo da `Ok` con 0 o 1; otro codigo o el
    /// plazo agotado son `Err` (falla cerrado, no `Ok(false)`).
    #[test]
    fn t296_existe_falla_cerrado() {
        assert_eq!(existe(CMD, &["/c", "exit", "0"]), Ok(true));
        assert_eq!(existe(CMD, &["/c", "exit", "1"]), Ok(false));
        assert_eq!(
            existe(CMD, &["/c", "exit", "2"]),
            Err(format!("{CMD}:codigo=Some(2)"))
        );
        assert_eq!(
            existe_con(PING, &["-n", "5", "127.0.0.1"], None, CORTO),
            Err(format!("{PING}:sin-respuesta"))
        );
    }

    /// R1-SISTEMA: [`salida_si_instalado`] da `Ok(None)` solo si el
    /// programa no esta; no poder lanzarlo por otra causa, otro codigo o el
    /// plazo agotado son `Err`.
    #[test]
    fn t296_salida_si_instalado_falla_cerrado() {
        assert_eq!(salida_si_instalado("tc2-no-existe-task-296", &[]), Ok(None));
        // Una carpeta no se puede lanzar, pero no es `NotFound`.
        assert!(salida_si_instalado(r"C:\Windows\System32", &[]).is_err());
        assert_eq!(
            salida_si_instalado(CMD, &["/c", "exit", "2"]),
            Err(format!("{CMD}:codigo=Some(2)"))
        );
        assert_eq!(
            salida_si_instalado_con(PING, &["-n", "5", "127.0.0.1"], CORTO),
            Err(format!("{PING}:sin-respuesta"))
        );
    }
}
