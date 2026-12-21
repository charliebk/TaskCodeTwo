//! `panel.json`: el panel vivo de un proyecto (ADR F11-1, «Puerto y
//! reutilizacion»; TASK-240). Vive en la carpeta propia del proyecto, bajo la
//! carpeta comun de git, asi que es unico por clon.
//!
//! Un pid vivo no prueba nada (Windows reutiliza pids y puertos): un panel se
//! reutiliza solo si su `/api/v1/salud` responde con el mismo `id` de
//! proyecto y el mismo `nonce` del fichero; y al salir solo se borra el
//! fichero si el `nonce` sigue siendo el propio.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};

use crate::{escritura, huella};

/// Nombre del fichero.
pub const FICHERO: &str = "panel.json";

/// Espera maxima de la consulta de salud a un panel que dice estar vivo.
const ESPERA_SALUD: Duration = Duration::from_secs(2);

/// Lo que guarda `panel.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vivo {
    /// URL con el token de canje (`/?t=`).
    pub url: String,
    /// Puerto de escucha.
    pub puerto: u16,
    /// Proceso del servidor.
    pub pid: u32,
    /// Token del arranque.
    pub token: String,
    /// Aleatorio por arranque.
    pub nonce: String,
    /// Identificador del proyecto.
    pub id: String,
    /// `lectura`.
    pub modo: String,
    /// Instante de arranque (UTC).
    pub arranque: String,
}

/// Ruta de `panel.json` bajo la carpeta comun `comun`.
pub fn ruta(comun: &Path) -> PathBuf {
    huella::en_comun(comun).join(FICHERO)
}

/// `bytes` aleatorios del sistema, en hexadecimal; `None` si el sistema no da
/// azar (no se arranca sin token).
pub fn aleatorio_hex(bytes: usize) -> Option<String> {
    let mut azar = vec![0u8; bytes];
    SystemRandom::new().fill(&mut azar).ok()?;
    Some(azar.iter().map(|b| format!("{b:02x}")).collect())
}

/// Identificador del proyecto: el de su carpeta comun de git, igual desde
/// cualquier worktree del clon.
pub fn id_de(comun: &Path) -> String {
    let h = distribucion::sha256::hex(comun.display().to_string().as_bytes());
    h.chars().take(16).collect()
}

/// Lee `panel.json`; `None` si falta o no se entiende.
pub fn leer(comun: &Path) -> Option<Vivo> {
    let t = std::fs::read_to_string(ruta(comun)).ok()?;
    serde_json::from_str(&t).ok()
}

/// Escribe `panel.json` de una vez.
pub fn escribir(comun: &Path, vivo: &Vivo) -> std::io::Result<()> {
    huella::dir_propio(comun)?;
    let mut t = serde_json::to_string_pretty(vivo).map_err(std::io::Error::other)?;
    t.push('\n');
    escritura::atomica(&ruta(comun), t.as_bytes())
}

/// Borra `panel.json` solo si el `nonce` guardado es `nonce`: si otro panel lo
/// reescribio, no es nuestro.
pub fn borrar_si_es_mio(comun: &Path, nonce: &str) {
    if leer(comun).is_some_and(|v| v.nonce == nonce) {
        let _ = escritura::si_existia(std::fs::remove_file(ruta(comun)));
    }
}

/// El `id` y el `nonce` que da `/api/v1/salud` del panel en `puerto`, con
/// `token`; `None` si no responde, responde otra cosa o tarda.
pub fn salud(puerto: u16, token: &str) -> Option<(String, String)> {
    let dir = SocketAddr::from((Ipv4Addr::LOCALHOST, puerto));
    let mut s = TcpStream::connect_timeout(&dir, ESPERA_SALUD).ok()?;
    s.set_read_timeout(Some(ESPERA_SALUD)).ok()?;
    s.set_write_timeout(Some(ESPERA_SALUD)).ok()?;
    let peticion = format!(
        "GET /api/v1/salud HTTP/1.1\r\nHost: 127.0.0.1:{puerto}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
    );
    s.write_all(peticion.as_bytes()).ok()?;
    let mut crudo = Vec::new();
    s.read_to_end(&mut crudo).ok()?;
    let t = String::from_utf8_lossy(&crudo);
    let (cabeza, cuerpo) = t.split_once("\r\n\r\n")?;
    if !cabeza.lines().next()?.contains(" 200 ") {
        return None;
    }
    let v: serde_json::Value = serde_json::from_str(cuerpo).ok()?;
    Some((
        v["id"].as_str()?.to_owned(),
        v["nonce"].as_str()?.to_owned(),
    ))
}

/// El panel vivo de `comun` si de verdad lo es: `panel.json` existe y su
/// `salud` responde con el `id` del proyecto y el `nonce` del fichero.
pub fn confirmado(comun: &Path, id: &str) -> Option<Vivo> {
    let v = leer(comun)?;
    let (id_vivo, nonce_vivo) = salud(v.puerto, &v.token)?;
    (id_vivo == id && nonce_vivo == v.nonce && v.id == id).then_some(v)
}
