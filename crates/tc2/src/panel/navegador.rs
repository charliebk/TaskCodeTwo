//! Abrir la URL del panel en el navegador de la persona (TASK-240). Lo que
//! falle aqui nunca para el servidor: quien llama avisa con la URL.

use std::io;
use std::process::{Command, Stdio};

/// Variable con el ejecutable que sustituye al navegador del sistema (costura
/// de los tests: un registrador que recibe la URL como unico argumento).
pub const VARIABLE: &str = "TC2_PANEL_NAVEGADOR";

/// Lanza el navegador sobre `url` sin esperar a que termine.
pub fn abrir(url: &str) -> io::Result<()> {
    let mut orden = match std::env::var_os(VARIABLE) {
        Some(exe) => {
            let mut c = Command::new(exe);
            c.arg(url);
            c
        }
        None => del_sistema(url),
    };
    orden
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|mut hijo| {
            // Se recoge en segundo plano para no dejar un zombi.
            std::thread::spawn(move || {
                let _ = hijo.wait();
            });
        })
}

#[cfg(windows)]
fn del_sistema(url: &str) -> Command {
    // `start` toma el primer argumento entre comillas como titulo de la
    // ventana; la URL va entre comillas para que `&` no corte la orden.
    use std::os::windows::process::CommandExt;
    let mut c = Command::new("cmd");
    c.raw_arg(format!("/c start \"\" \"{url}\""));
    c
}

#[cfg(target_os = "macos")]
fn del_sistema(url: &str) -> Command {
    let mut c = Command::new("open");
    c.arg(url);
    c
}

#[cfg(all(not(windows), not(target_os = "macos")))]
fn del_sistema(url: &str) -> Command {
    let mut c = Command::new("xdg-open");
    c.arg(url);
    c
}
