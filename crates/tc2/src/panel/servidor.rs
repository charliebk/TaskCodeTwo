//! El servidor local de `tc2 panel` (ADR F11-1, «Modo lectura» y «Puerto y
//! reutilizacion»; TASK-240): `std::net` sincrono, un hilo por conexion,
//! `Connection: close`, solo `127.0.0.1`.
//!
//! Orden de arranque: se confirma que el directorio es un proyecto, se mira
//! si ya hay un panel vivo (`vivo`), se abre el puerto, se escribe
//! `panel.json`, se imprime la URL y, por ultimo, se abre el navegador (que
//! falle no para nada). Seguridad: `Host` y `Origin` propios, token canjeado
//! por una cookie por puerto, solo `GET`/`HEAD`, y las cabeceras de la CSP.
//! Nada de lo que sirve escribe en el repo.
//!
//! Modo trabajo (`tc2 panel --trabajo`, TASK-246; adenda TASK-246 del ADR
//! F11-1): ademas, `POST /api/v1/trabajos` lanza un lote de `approve`
//! ([`super::trabajo`]) y `GET /api/v1/trabajos/<id>` lo consulta. Todo
//! metodo que no es `GET`/`HEAD` exige `Origin` propio (403, defensa CSRF:
//! no prueba que sea la persona) y un `POST` lleva un cuerpo JSON de como
//! mucho [`MAX_CUERPO`] con `Content-Length`. En modo trabajo no se escribe
//! `panel.json` ni el token en ningun fichero y no se reutiliza un panel
//! vivo: la URL solo sale por la terminal de quien lo lanza.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use super::accion::{Verbo, Vista};
use super::trabajo::{EjecutorReal, Lanzado, Trabajos};
use super::{NOMBRE, datos, navegador, panel_de, vivo, web};
use crate::Salida;
use crate::contrato::{Informe, Resultado};
use crate::git::{self, Git};
use crate::i18n::catalogo::panel as txt;
use crate::i18n::{Idioma, Mensaje};
use crate::metricas::fuente;

/// Variable que pone el servidor en modo prueba: su valor son los segundos
/// de vida maxima, y ademas termina al cerrarse su stdin. Asi un test que
/// muere no deja un proceso huerfano (que en Windows bloquea `tc2.exe`).
pub const VARIABLE_PRUEBA: &str = "TC2_PANEL_PRUEBA";

/// Lo que se espera a que una conexion mande su peticion: una ociosa se cierra
/// sin frenar a las demas.
const ESPERA_LECTURA: Duration = Duration::from_secs(5);
/// Lo que se espera a poder escribir la respuesta.
const ESPERA_ESCRITURA: Duration = Duration::from_secs(10);
/// Tope de la cabecera de una peticion.
const MAX_CABECERA: usize = 16 * 1024;
/// Conexiones atendidas a la vez; las demas se cierran.
const MAX_CONEXIONES: usize = 64;
/// Tope del cuerpo de un `POST` (un lote de 5 cabe de sobra; TASK-246).
pub const MAX_CUERPO: usize = 8 * 1024;
/// Plazo total de una peticion entera, cabecera y cuerpo (frente a un
/// emisor lento; TASK-246).
const PLAZO_PETICION: Duration = Duration::from_secs(10);
/// Ruta del lote de `approve` en modo trabajo.
const RUTA_TRABAJOS: &str = "/api/v1/trabajos";

/// Opciones de `tc2 panel` sin `--json`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Opciones {
    /// `--puerto N`: sin el, lo asigna el sistema.
    pub puerto: Option<u16>,
    /// `--sin-navegador`.
    pub sin_navegador: bool,
    /// `--trabajo` (TASK-246): admite el lote de `approve` por POST.
    pub trabajo: bool,
}

/// Lo que comparten los hilos del servidor.
struct Contexto {
    puerto: u16,
    token: String,
    nonce: String,
    id: String,
    dir: PathBuf,
    /// En modo trabajo, el hueco de trabajos; en lectura, `None`.
    trabajos: Option<Arc<Trabajos>>,
    /// Si el proyecto es de la 0.16 (sin rama de estado: no hay lote).
    formato_016: bool,
}

struct Peticion {
    metodo: String,
    objetivo: String,
    cabeceras: Vec<(String, String)>,
    /// El cuerpo, si vino `Content-Length`.
    cuerpo: Option<Vec<u8>>,
}

impl Peticion {
    fn cabecera(&self, nombre: &str) -> Option<&str> {
        self.cabeceras
            .iter()
            .find(|(k, _)| k == nombre)
            .map(|(_, v)| v.as_str())
    }
}

struct Respuesta {
    estado: u16,
    motivo: &'static str,
    mime: &'static str,
    cuerpo: Vec<u8>,
    extra: Vec<(&'static str, String)>,
}

impl Respuesta {
    fn nueva(estado: u16, motivo: &'static str, mime: &'static str, cuerpo: Vec<u8>) -> Self {
        Self {
            estado,
            motivo,
            mime,
            cuerpo,
            extra: Vec::new(),
        }
    }

    /// Error sin mas detalle que su estado: nada del sistema sale en el texto.
    fn error(estado: u16, motivo: &'static str) -> Self {
        let cuerpo = format!("{estado} {motivo}\n").into_bytes();
        Self::nueva(estado, motivo, "text/plain; charset=utf-8", cuerpo)
    }

    fn con_cabecera(mut self, cabecera: &'static str, valor: impl Into<String>) -> Self {
        self.extra.push((cabecera, valor.into()));
        self
    }
}

fn escribir_linea(texto: &str, a_stderr: bool) {
    if a_stderr {
        let mut e = std::io::stderr();
        let _ = writeln!(e, "{texto}");
        let _ = e.flush();
    } else {
        let mut o = std::io::stdout();
        let _ = writeln!(o, "{texto}");
        let _ = o.flush();
    }
}

fn fallo(motivo: &str, mensaje: Mensaje, idioma: Idioma) -> Salida {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", motivo)
        .diagnostico(mensaje)
        .salida_en(false, idioma)
}

/// Abre el navegador sobre `url`; si falla, avisa con la URL y sigue.
fn abrir_navegador(url: &str, idioma: Idioma) {
    if let Err(e) = navegador::abrir(url) {
        let m = Mensaje::nuevo(&txt::NAVEGADOR_FALLO)
            .con("error", e.to_string())
            .con("url", url);
        escribir_linea(&m.texto(idioma), true);
    }
}

/// Arranca el panel del proyecto de `dir` y no vuelve hasta que el servidor
/// termina (en uso normal, nunca: se sale con Ctrl+C). La URL se imprime en
/// cuanto el puerto esta abierto, no al final.
pub fn arrancar(op: Opciones, idioma: Idioma, dir: &Path, g: &Git) -> Salida {
    // Un directorio sin proyecto de tc2 falla aqui, antes de crear nada.
    let formato_016 = match fuente::abrir(g, dir) {
        Ok(a) => a.origen != fuente::Origen::Rama20,
        Err(i) => return i.renombrado(NOMBRE).salida_en(false, idioma),
    };
    let comun = match git::estado::dir_comun(g, dir, NOMBRE) {
        Ok(c) => c,
        Err(i) => return i.salida_en(false, idioma),
    };
    let id = vivo::id_de(&comun);

    // Un panel de trabajo nunca reutiliza uno vivo (adenda TASK-245).
    if let Some(v) = vivo::confirmado(&comun, &id)
        .filter(|v| !op.trabajo && op.puerto.is_none_or(|p| p == v.puerto))
    {
        let m = Mensaje::nuevo(&txt::REUSADO).con("url", v.url.as_str());
        escribir_linea(&m.texto(idioma), false);
        if !op.sin_navegador {
            abrir_navegador(&v.url, idioma);
        }
        return Salida {
            codigo: Resultado::Ok.codigo(),
            stdout: String::new(),
            stderr: String::new(),
        };
    }

    let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, op.puerto.unwrap_or(0))) {
        Ok(l) => l,
        Err(e) => {
            let m = Mensaje::nuevo(&txt::PUERTO_NO_DISPONIBLE)
                .con("puerto", op.puerto.unwrap_or(0).to_string())
                .con("error", e.to_string());
            return fallo("puerto-no-disponible", m, idioma);
        }
    };
    // La URL sale del listener abierto, nunca de un puerto calculado antes.
    let puerto = match listener.local_addr() {
        Ok(a) => a.port(),
        Err(e) => {
            let m = Mensaje::nuevo(&txt::PUERTO_NO_DISPONIBLE)
                .con("puerto", 0.to_string())
                .con("error", e.to_string());
            return fallo("puerto-no-disponible", m, idioma);
        }
    };
    let (Some(token), Some(nonce)) = (vivo::aleatorio_hex(32), vivo::aleatorio_hex(16)) else {
        return fallo("sin-azar", Mensaje::nuevo(&txt::SIN_AZAR), idioma);
    };
    let url = format!("http://127.0.0.1:{puerto}/?t={token}");
    let ficha = vivo::Vivo {
        url: url.clone(),
        puerto,
        pid: std::process::id(),
        token: token.clone(),
        nonce: nonce.clone(),
        id: id.clone(),
        modo: datos::MODO_LECTURA.to_owned(),
        arranque: crate::fecha::instante(crate::fecha::ahora()),
    };
    // En modo trabajo el token no va a ningun fichero (riesgos R9 y C1.6 de
    // TASK-246): ni `panel.json` ni otro.
    if !op.trabajo
        && let Err(e) = vivo::escribir(&comun, &ficha)
    {
        let m = Mensaje::nuevo(&txt::VIVO_NO_ESCRITO).con("error", e.to_string());
        escribir_linea(&m.texto(idioma), true);
    }

    let m = Mensaje::nuevo(&txt::URL_PANEL).con("url", url.as_str());
    escribir_linea(&m.texto(idioma), false);
    if !op.sin_navegador {
        abrir_navegador(&url, idioma);
    }

    let parar = Arc::new(AtomicBool::new(false));
    vigilar_prueba(&parar, puerto);
    let ctx = Arc::new(Contexto {
        puerto,
        token,
        nonce: nonce.clone(),
        id,
        dir: dir.to_path_buf(),
        trabajos: op.trabajo.then(|| {
            Trabajos::nuevos(Arc::new(EjecutorReal {
                dir: dir.to_path_buf(),
            }))
        }),
        formato_016,
    });
    servir(&listener, &ctx, &parar);

    if !op.trabajo {
        vivo::borrar_si_es_mio(&comun, &nonce);
    }
    Salida {
        codigo: Resultado::Ok.codigo(),
        stdout: String::new(),
        stderr: String::new(),
    }
}

/// En modo prueba, el servidor se para al cerrarse su stdin o al pasar el
/// tope de segundos de [`VARIABLE_PRUEBA`].
fn vigilar_prueba(parar: &Arc<AtomicBool>, puerto: u16) {
    let Some(tope) = std::env::var(VARIABLE_PRUEBA)
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    else {
        return;
    };
    let p = parar.clone();
    std::thread::spawn(move || {
        let mut buf = [0u8; 256];
        let mut stdin = std::io::stdin();
        while matches!(stdin.read(&mut buf), Ok(n) if n > 0) {}
        detener(&p, puerto);
    });
    let p = parar.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(tope));
        detener(&p, puerto);
    });
}

/// Pide parar y despierta el `accept` con una conexion propia.
fn detener(parar: &AtomicBool, puerto: u16) {
    parar.store(true, Ordering::SeqCst);
    let _ = TcpStream::connect(SocketAddr::from((Ipv4Addr::LOCALHOST, puerto)));
}

static ACTIVAS: AtomicUsize = AtomicUsize::new(0);

/// Libera una conexion contada, tambien si el hilo se interrumpe.
struct Cuenta;

impl Drop for Cuenta {
    fn drop(&mut self) {
        ACTIVAS.fetch_sub(1, Ordering::SeqCst);
    }
}

fn servir(listener: &TcpListener, ctx: &Arc<Contexto>, parar: &AtomicBool) {
    for conexion in listener.incoming() {
        if parar.load(Ordering::SeqCst) {
            return;
        }
        let Ok(s) = conexion else { continue };
        if ACTIVAS.fetch_add(1, Ordering::SeqCst) >= MAX_CONEXIONES {
            ACTIVAS.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _cuenta = Cuenta;
            // Git no es Sync ni Send: cada hilo abre el suyo, con el
            // entorno del proceso (el mismo que el de la orden).
            atender(s, &ctx, &Git::nuevo());
        });
    }
}

fn atender(mut s: TcpStream, ctx: &Contexto, g: &Git) {
    let _ = s.set_read_timeout(Some(ESPERA_LECTURA));
    let _ = s.set_write_timeout(Some(ESPERA_ESCRITURA));
    let (respuesta, es_head) = match leer_peticion(&mut s) {
        Ok(p) => (responder(ctx, g, &p), p.metodo == "HEAD"),
        Err(Some(r)) => (r, false),
        Err(None) => return,
    };
    let _ = escribir_respuesta(&mut s, &respuesta, es_head);
    let _ = s.shutdown(Shutdown::Write);
}

/// Lee la linea, las cabeceras y, con `Content-Length`, el cuerpo (como
/// mucho [`MAX_CUERPO`]: si no, 413; con `Transfer-Encoding`, 400), todo en
/// [`PLAZO_PETICION`]; `Err(None)` si la conexion se cierra o se agota sin
/// mandar una peticion entera.
fn leer_peticion(s: &mut TcpStream) -> Result<Peticion, Option<Respuesta>> {
    let limite = Instant::now() + PLAZO_PETICION;
    let leer = |s: &mut TcpStream, buf: &mut [u8]| -> Option<usize> {
        let resto = limite.saturating_duration_since(Instant::now());
        if resto.is_zero() {
            return None;
        }
        let _ = s.set_read_timeout(Some(resto.min(ESPERA_LECTURA)));
        match s.read(buf) {
            Ok(0) | Err(_) => None,
            Ok(n) => Some(n),
        }
    };
    let mut buf = Vec::new();
    let mut trozo = [0u8; 2048];
    let fin = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if buf.len() > MAX_CABECERA {
            return Err(Some(Respuesta::error(
                431,
                "Request Header Fields Too Large",
            )));
        }
        let n = leer(s, &mut trozo).ok_or(None)?;
        buf.extend_from_slice(&trozo[..n]);
    };
    let cabeza = String::from_utf8_lossy(&buf[..fin]).into_owned();
    let mut lineas = cabeza.split("\r\n");
    let mala = || Err(Some(Respuesta::error(400, "Bad Request")));
    let mut partes = lineas.next().unwrap_or_default().split(' ');
    let (Some(metodo), Some(objetivo), Some(version)) =
        (partes.next(), partes.next(), partes.next())
    else {
        return mala();
    };
    if !version.starts_with("HTTP/1.") || partes.next().is_some() {
        return mala();
    }
    let cabeceras: Vec<(String, String)> = lineas
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_owned()))
        .collect();
    let de = |nombre: &str| cabeceras.iter().filter(|(k, _)| k == nombre).count();
    if de("transfer-encoding") > 0 || de("content-length") > 1 {
        return mala();
    }
    let largo = match cabeceras.iter().find(|(k, _)| k == "content-length") {
        None => None,
        Some((_, v)) => match v.parse::<usize>() {
            Ok(n) if n > MAX_CUERPO => {
                return Err(Some(Respuesta::error(413, "Content Too Large")));
            }
            Ok(n) => Some(n),
            Err(_) => return mala(),
        },
    };
    let cuerpo = match largo {
        None => None,
        Some(n) => {
            let mut c = buf[fin + 4..].to_vec();
            while c.len() < n {
                let k = leer(s, &mut trozo).ok_or(None)?;
                c.extend_from_slice(&trozo[..k]);
            }
            c.truncate(n);
            Some(c)
        }
    };
    Ok(Peticion {
        metodo: metodo.to_owned(),
        objetivo: objetivo.to_owned(),
        cabeceras,
        cuerpo,
    })
}
fn escribir_respuesta(s: &mut TcpStream, r: &Respuesta, es_head: bool) -> std::io::Result<()> {
    let mut cabeza = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nContent-Security-Policy: default-src 'self'\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCache-Control: no-store\r\n",
        r.estado,
        r.motivo,
        r.mime,
        r.cuerpo.len()
    );
    for (k, v) in &r.extra {
        cabeza.push_str(&format!("{k}: {v}\r\n"));
    }
    cabeza.push_str("\r\n");
    s.write_all(cabeza.as_bytes())?;
    if !es_head {
        s.write_all(&r.cuerpo)?;
    }
    s.flush()
}

/// Si `host` es `127.0.0.1:<puerto>` o `localhost:<puerto>`.
fn host_valido(host: Option<&str>, puerto: u16) -> bool {
    host.is_some_and(|h| {
        let h = h.to_ascii_lowercase();
        h == format!("127.0.0.1:{puerto}") || h == format!("localhost:{puerto}")
    })
}

/// Si `origin` es el propio origen del panel.
fn origin_valido(origin: &str, puerto: u16) -> bool {
    let o = origin.to_ascii_lowercase();
    o == format!("http://127.0.0.1:{puerto}") || o == format!("http://localhost:{puerto}")
}

fn iguales(a: &str, b: &str) -> bool {
    // Comparacion en tiempo constante (ring deja la suya como obsoleta): se
    // recorre siempre `a` entero y la longitud es publica.
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

fn nombre_cookie(puerto: u16) -> String {
    format!("tc2_panel_{puerto}")
}

/// Si la peticion lleva el token, por `Authorization: Bearer` o por la cookie
/// del puerto.
fn autorizada(ctx: &Contexto, p: &Peticion) -> bool {
    if let Some(t) = p
        .cabecera("authorization")
        .and_then(|a| a.strip_prefix("Bearer "))
        && iguales(t.trim(), &ctx.token)
    {
        return true;
    }
    let nombre = nombre_cookie(ctx.puerto);
    p.cabecera("cookie").is_some_and(|c| {
        c.split(';').any(|par| {
            par.trim()
                .split_once('=')
                .is_some_and(|(k, v)| k == nombre && iguales(v, &ctx.token))
        })
    })
}

/// Orden de las comprobaciones (TASK-246): `Host` (421); `Origin` ajeno, o
/// sin `Origin` en todo metodo que no es `GET`/`HEAD` (403, defensa CSRF y
/// de DNS rebinding: un `curl` con el `Origin` falsificado pasa esta capa,
/// no prueba que sea la persona); metodo o ruta (405); token (401).
fn responder(ctx: &Contexto, g: &Git, p: &Peticion) -> Respuesta {
    if !host_valido(p.cabecera("host"), ctx.puerto) {
        return Respuesta::error(421, "Misdirected Request");
    }
    let lee = p.metodo == "GET" || p.metodo == "HEAD";
    match p.cabecera("origin") {
        Some(o) if !origin_valido(o, ctx.puerto) => return Respuesta::error(403, "Forbidden"),
        None if !lee => return Respuesta::error(403, "Forbidden"),
        _ => {}
    }
    let (ruta, consulta) = p
        .objetivo
        .split_once('?')
        .unwrap_or((p.objetivo.as_str(), ""));
    if !lee {
        return match (&ctx.trabajos, p.metodo.as_str(), ruta) {
            (Some(t), "POST", RUTA_TRABAJOS) if autorizada(ctx, p) => post_trabajo(ctx, t, p),
            (Some(_), "POST", RUTA_TRABAJOS) => Respuesta::error(401, "Unauthorized"),
            (Some(_), _, _) => {
                Respuesta::error(405, "Method Not Allowed").con_cabecera("Allow", "GET, HEAD, POST")
            }
            (None, _, _) => {
                Respuesta::error(405, "Method Not Allowed").con_cabecera("Allow", "GET, HEAD")
            }
        };
    }
    // El token de la URL se canjea por la cookie y se redirige: asi no queda
    // en el historial ni en `Referer`.
    if ruta == "/"
        && let Some(t) = consulta.split('&').find_map(|kv| kv.strip_prefix("t="))
    {
        if !iguales(t, &ctx.token) {
            return Respuesta::error(403, "Forbidden");
        }
        let cookie = format!(
            "{}={}; HttpOnly; SameSite=Strict; Path=/",
            nombre_cookie(ctx.puerto),
            ctx.token
        );
        return Respuesta::nueva(303, "See Other", "text/plain; charset=utf-8", Vec::new())
            .con_cabecera("Location", "/")
            .con_cabecera("Set-Cookie", cookie);
    }
    if !autorizada(ctx, p) {
        return Respuesta::error(401, "Unauthorized");
    }
    match ruta {
        "/api/v1/salud" => {
            let cuerpo = serde_json::json!({"ok": true, "id": ctx.id, "nonce": ctx.nonce});
            Respuesta::nueva(200, "OK", web::JSON, cuerpo.to_string().into_bytes())
        }
        "/api/v1/panel" => match panel_de(g, &ctx.dir, crate::fecha::ahora()) {
            Ok(mut panel) => {
                if ctx.trabajos.is_some() {
                    panel.modo = datos::MODO_TRABAJO;
                }
                match serde_json::to_vec(&panel) {
                    Ok(c) => Respuesta::nueva(200, "OK", web::JSON, c),
                    Err(_) => Respuesta::error(500, "Internal Server Error"),
                }
            }
            Err(_) => Respuesta::error(500, "Internal Server Error"),
        },
        _ => {
            if let (Some(t), Some(id)) = (
                &ctx.trabajos,
                ruta.strip_prefix(RUTA_TRABAJOS)
                    .and_then(|r| r.strip_prefix('/')),
            ) {
                return match t.consultar(id).map(|x| serde_json::to_vec(&x)) {
                    Some(Ok(c)) => Respuesta::nueva(200, "OK", web::JSON, c),
                    Some(Err(_)) => Respuesta::error(500, "Internal Server Error"),
                    None => Respuesta::error(404, "Not Found"),
                };
            }
            match web::buscar(ruta, ctx.trabajos.is_some()) {
                Some((_, bytes, mime)) => Respuesta::nueva(200, "OK", mime, bytes.to_vec()),
                None => Respuesta::error(404, "Not Found"),
            }
        }
    }
}

/// Error de un `POST` con un `motivo` estable en JSON.
fn error_json(estado: u16, texto: &'static str, motivo: &str) -> Respuesta {
    let cuerpo = serde_json::json!({ "error": motivo })
        .to_string()
        .into_bytes();
    Respuesta::nueva(estado, texto, web::JSON, cuerpo)
}

/// Cuerpo de `POST /api/v1/trabajos`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Pedido {
    verbo: String,
    tareas: Vec<PedidoTarea>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoTarea {
    id: String,
    /// Obligatoria en `approve`; en `finish` falta o es `null` (TASK-258).
    #[serde(default)]
    version: Option<String>,
}

/// `POST /api/v1/trabajos` con `{"verbo":"approve","tareas":[{"id","version"}]}`
/// o, desde la TASK-258, `{"verbo":"finish","tareas":[{"id"}]}` (una sola
/// tarea; la punta la firma el hijo): 202 con el id del trabajo y los
/// dialogos que vera la persona ([`Verbo::dialogos`]), o 415 (no JSON), 411
/// (sin `Content-Length`), 400 (cuerpo malo o con la `version` que no toca,
/// otro verbo, sin tareas, mas de [`crate::presencia::MAX_LOTE`] o, en
/// `finish`, mas de una; proyecto de la 0.16) o 409 (otro trabajo en curso).
/// Lo demas lo valida la accion antes de lanzar y lo dice el trabajo.
fn post_trabajo(ctx: &Contexto, t: &Arc<Trabajos>, p: &Peticion) -> Respuesta {
    let json = p.cabecera("content-type").is_some_and(|c| {
        c.split(';')
            .next()
            .is_some_and(|m| m.trim().eq_ignore_ascii_case("application/json"))
    });
    if !json {
        return Respuesta::error(415, "Unsupported Media Type");
    }
    let Some(cuerpo) = &p.cuerpo else {
        return Respuesta::error(411, "Length Required");
    };
    if ctx.formato_016 {
        return error_json(400, "Bad Request", "formato-016");
    }
    let Ok(pedido) = serde_json::from_slice::<Pedido>(cuerpo) else {
        return error_json(400, "Bad Request", "cuerpo-invalido");
    };
    // `approve` en lote y `finish` de una tarea (TASK-258, D1).
    let Some(verbo) = Verbo::TODOS.into_iter().find(|v| v.orden() == pedido.verbo) else {
        return error_json(400, "Bad Request", "verbo-invalido");
    };
    let n = pedido.tareas.len();
    if n == 0 || n > crate::presencia::MAX_LOTE || (verbo == Verbo::Finish && n != 1) {
        return error_json(400, "Bad Request", "tareas-invalidas");
    }
    // D4: la version vista solo en `approve`; `finish` la confirma el hijo
    // con la punta de la rama.
    let vistas: Option<Vec<Vista>> = pedido
        .tareas
        .into_iter()
        .map(|x| {
            let version = match (verbo, x.version) {
                (Verbo::Approve, Some(v)) => v,
                (Verbo::Finish, None) => "-".to_owned(),
                _ => return None,
            };
            Some(Vista { id: x.id, version })
        })
        .collect();
    let Some(vistas) = vistas else {
        return error_json(400, "Bad Request", "cuerpo-invalido");
    };
    match t.lanzar(verbo, vistas) {
        Lanzado::Aceptado { id, dialogos } => {
            let cuerpo = serde_json::json!({ "trabajo": id, "dialogos_esperados": dialogos });
            Respuesta::nueva(202, "Accepted", web::JSON, cuerpo.to_string().into_bytes())
        }
        Lanzado::Ocupado => error_json(409, "Conflict", "ocupado"),
        Lanzado::SinAzar => Respuesta::error(500, "Internal Server Error"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrato::Informe;
    use crate::panel::trabajo::Ejecutor;
    use std::sync::Mutex;

    /// Doble de [`Ejecutor`] que apunta cada lote con su verbo y contesta en
    /// el acto.
    #[derive(Default)]
    struct Apunta(Mutex<Vec<(Verbo, Vec<Vista>)>>);

    impl Apunta {
        fn lotes(&self) -> Vec<(Verbo, Vec<Vista>)> {
            self.0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone()
        }

        /// Espera (como mucho 10 s) a que haya algun lote apuntado.
        fn esperar(&self) -> Vec<(Verbo, Vec<Vista>)> {
            let limite = std::time::Instant::now() + Duration::from_secs(10);
            while self.lotes().is_empty() && std::time::Instant::now() < limite {
                std::thread::sleep(Duration::from_millis(10));
            }
            self.lotes()
        }
    }

    impl Ejecutor for Apunta {
        fn ejecutar(&self, verbo: Verbo, vistas: &[Vista]) -> Result<Vec<String>, Informe> {
            self.0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push((verbo, vistas.to_vec()));
            Ok(vec!["approve ok id=TASK-001 commit=abc".to_owned()])
        }
    }

    const PUERTO: u16 = 4321;
    const TOKEN: &str = "token-de-prueba";

    fn contexto(e: Arc<Apunta>, trabajo: bool) -> Contexto {
        Contexto {
            puerto: PUERTO,
            token: TOKEN.to_owned(),
            nonce: "n".to_owned(),
            id: "i".to_owned(),
            dir: std::env::temp_dir(),
            trabajos: trabajo.then(|| Trabajos::nuevos(e)),
            formato_016: false,
        }
    }

    /// Un `POST` a `ruta` con `Host` propio, el token bueno, cuerpo JSON
    /// valido y `origin` (si lo hay).
    fn post(ruta: &str, origin: Option<&str>) -> Peticion {
        post_de(ruta, origin, 1)
    }

    /// [`post`] con un lote de `n` tareas.
    fn post_de(ruta: &str, origin: Option<&str>, n: usize) -> Peticion {
        let tareas: Vec<String> = (1..=n)
            .map(|i| format!(r#"{{"id":"TASK-00{i}","version":"{}"}}"#, "ab".repeat(20)))
            .collect();
        let cuerpo = format!(r#"{{"verbo":"approve","tareas":[{}]}}"#, tareas.join(","));
        post_con(ruta, origin, &cuerpo)
    }

    /// Un `POST` a `ruta` como [`post`] con el `cuerpo` JSON dado.
    fn post_con(ruta: &str, origin: Option<&str>, cuerpo: &str) -> Peticion {
        let cuerpo = cuerpo.to_owned();
        let mut p = peticion("POST", ruta, origin);
        p.cabeceras.extend([
            ("content-type".to_owned(), "application/json".to_owned()),
            ("content-length".to_owned(), cuerpo.len().to_string()),
        ]);
        p.cuerpo = Some(cuerpo.into_bytes());
        p
    }

    /// Una peticion `metodo` a `ruta` sin cuerpo, con `Host` propio, el token
    /// bueno y `origin` (si lo hay).
    fn peticion(metodo: &str, ruta: &str, origin: Option<&str>) -> Peticion {
        let mut cabeceras = vec![
            ("host".to_owned(), format!("127.0.0.1:{PUERTO}")),
            ("authorization".to_owned(), format!("Bearer {TOKEN}")),
        ];
        if let Some(o) = origin {
            cabeceras.push(("origin".to_owned(), o.to_owned()));
        }
        Peticion {
            metodo: metodo.to_owned(),
            objetivo: ruta.to_owned(),
            cabeceras,
            cuerpo: None,
        }
    }

    /// Criterio 1 de la TASK-264: el chunk de la familia Accion da 404 en
    /// lectura, como cualquier ruta fuera de la tabla, y 200 con MIME JS en
    /// modo trabajo; el bundle principal se sirve en los dos.
    #[test]
    fn el_chunk_de_accion_solo_se_sirve_en_trabajo() {
        let g = Git::nuevo();
        let lectura = contexto(Arc::new(Apunta::default()), false);
        let trabajo = contexto(Arc::new(Apunta::default()), true);
        let r = responder(&lectura, &g, &peticion("GET", "/app-accion.js", None));
        assert_eq!(r.estado, 404);
        let r = responder(&trabajo, &g, &peticion("GET", "/app-accion.js", None));
        assert_eq!(r.estado, 200);
        assert_eq!(r.mime, web::JS);
        assert_eq!(r.cuerpo, web::RECURSOS_TRABAJO[0].1);
        for ctx in [&lectura, &trabajo] {
            assert_eq!(
                responder(ctx, &g, &peticion("GET", "/app.js", None)).estado,
                200
            );
        }
    }

    /// Criterio 2 de la TASK-264: en lectura, todo metodo que no es `GET` ni
    /// `HEAD` (tambien `get` en minusculas y uno inventado), a cualquier ruta
    /// (de la tabla, la del chunk de Accion, la API, la del lote o una que no
    /// existe), da 405 con `Allow: GET, HEAD` con el `Origin` propio y 403
    /// sin el; nada llega al ejecutor.
    #[test]
    fn en_lectura_todo_lo_que_no_es_get_head_da_405() {
        let e = Arc::new(Apunta::default());
        let ctx = contexto(e.clone(), false);
        let g = Git::nuevo();
        let propio = format!("http://127.0.0.1:{PUERTO}");
        for metodo in [
            "POST", "PUT", "DELETE", "PATCH", "OPTIONS", "TRACE", "FOO", "get",
        ] {
            for ruta in [
                "/",
                "/app.js",
                "/app-accion.js",
                "/api/v1/panel",
                RUTA_TRABAJOS,
                "/no-existe",
            ] {
                let r = responder(&ctx, &g, &peticion(metodo, ruta, Some(&propio)));
                assert_eq!(r.estado, 405, "{metodo} {ruta}");
                assert_eq!(
                    r.extra,
                    [("Allow", "GET, HEAD".to_owned())],
                    "{metodo} {ruta}"
                );
                let r = responder(&ctx, &g, &peticion(metodo, ruta, None));
                assert_eq!(r.estado, 403, "{metodo} {ruta} sin Origin");
            }
        }
        let r = responder(&ctx, &g, &post(RUTA_TRABAJOS, Some(&propio)));
        assert_eq!(r.estado, 405);
        std::thread::sleep(Duration::from_millis(100));
        assert!(
            e.0.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .is_empty()
        );
    }

    /// P1.1 (criterio 1 de TASK-246, defensa CSRF): en modo trabajo, todo
    /// `POST` a cada ruta POST declarada, con `Host` propio, token bueno y
    /// cuerpo valido, da **exactamente** 403 sin `Origin`, con `Origin:
    /// null`, con uno ajeno y con el de otro puerto de `127.0.0.1`, y no
    /// llega a lanzar nada. Control positivo: con el `Origin` propio, 202 y
    /// un lote al ejecutor. En modo lectura, un `POST` con `Origin` propio
    /// sigue siendo 405. `Origin` no prueba que sea la persona: un proceso
    /// local lo falsifica (adenda TASK-246).
    #[test]
    fn post_sin_origin_da_403_y_no_lanza_nada() {
        let e = Arc::new(Apunta::default());
        let ctx = contexto(e.clone(), true);
        let g = Git::nuevo();
        let otro = format!("http://127.0.0.1:{}", PUERTO + 1);
        for ruta in [RUTA_TRABAJOS] {
            for origin in [
                None,
                Some("null"),
                Some("http://evil.example"),
                Some(otro.as_str()),
            ] {
                let r = responder(&ctx, &g, &post(ruta, origin));
                assert_eq!(r.estado, 403, "{ruta} {origin:?}");
            }
        }
        std::thread::sleep(Duration::from_millis(100));
        assert!(
            e.0.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .is_empty()
        );

        let propio = format!("http://127.0.0.1:{PUERTO}");
        let r = responder(&ctx, &g, &post(RUTA_TRABAJOS, Some(&propio)));
        assert_eq!(r.estado, 202, "{}", String::from_utf8_lossy(&r.cuerpo));
        let v: serde_json::Value = serde_json::from_slice(&r.cuerpo).unwrap_or_default();
        assert_eq!(v["dialogos_esperados"], 2);
        let limite = std::time::Instant::now() + Duration::from_secs(10);
        while e
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_empty()
            && std::time::Instant::now() < limite
        {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            e.0.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .len(),
            1
        );

        // H2 y H3 de la ronda 1: sin `application/json`, 415; un lote de 6,
        // 400; uno de exactamente 5 entra (un panel nuevo: el hueco del
        // anterior puede seguir en curso).
        let mut texto = post(RUTA_TRABAJOS, Some(&propio));
        for (k, v) in &mut texto.cabeceras {
            if k == "content-type" {
                "text/plain".clone_into(v);
            }
        }
        assert_eq!(responder(&ctx, &g, &texto).estado, 415);
        let otro = contexto(Arc::new(Apunta::default()), true);
        assert_eq!(
            responder(&otro, &g, &post_de(RUTA_TRABAJOS, Some(&propio), 6)).estado,
            400
        );
        let r = responder(&otro, &g, &post_de(RUTA_TRABAJOS, Some(&propio), 5));
        assert_eq!(r.estado, 202, "{}", String::from_utf8_lossy(&r.cuerpo));

        let lectura = contexto(Arc::new(Apunta::default()), false);
        let r = responder(&lectura, &g, &post(RUTA_TRABAJOS, Some(&propio)));
        assert_eq!(r.estado, 405);
        let r = responder(&lectura, &g, &post(RUTA_TRABAJOS, None));
        assert_eq!(r.estado, 403);
    }

    /// T1.1 (criterio 1 de la TASK-258): `finish` por el POST solo con una
    /// tarea y sin `version` (o `null`); con dos, `400 tareas-invalidas` sin
    /// lanzar; con `version`, `400 cuerpo-invalido`. Con una, 202 con un solo
    /// dialogo y el ejecutor recibe `Verbo::Finish`. En `approve` la
    /// `version` sigue siendo obligatoria.
    #[test]
    fn post_de_finish_solo_con_una_tarea() {
        let g = Git::nuevo();
        let propio = format!("http://127.0.0.1:{PUERTO}");
        let v = "ab".repeat(20);
        let error = |r: &Respuesta| {
            let j: serde_json::Value = serde_json::from_slice(&r.cuerpo).unwrap_or_default();
            (r.estado, j["error"].as_str().unwrap_or_default().to_owned())
        };
        let rechazos = [
            (
                r#"{"verbo":"finish","tareas":[{"id":"TASK-001"},{"id":"TASK-002"}]}"#.to_owned(),
                "tareas-invalidas",
            ),
            (
                format!(r#"{{"verbo":"finish","tareas":[{{"id":"TASK-001","version":"{v}"}}]}}"#),
                "cuerpo-invalido",
            ),
            (
                r#"{"verbo":"approve","tareas":[{"id":"TASK-001"}]}"#.to_owned(),
                "cuerpo-invalido",
            ),
            (
                r#"{"verbo":"approve","tareas":[{"id":"TASK-001","version":null}]}"#.to_owned(),
                "cuerpo-invalido",
            ),
        ];
        let e = Arc::new(Apunta::default());
        let ctx = contexto(e.clone(), true);
        for (cuerpo, motivo) in &rechazos {
            let r = responder(&ctx, &g, &post_con(RUTA_TRABAJOS, Some(&propio), cuerpo));
            assert_eq!(error(&r), (400, (*motivo).to_owned()), "{cuerpo}");
        }
        std::thread::sleep(Duration::from_millis(100));
        assert!(e.lotes().is_empty());

        for cuerpo in [
            r#"{"verbo":"finish","tareas":[{"id":"TASK-001"}]}"#,
            r#"{"verbo":"finish","tareas":[{"id":"TASK-001","version":null}]}"#,
        ] {
            let e = Arc::new(Apunta::default());
            let ctx = contexto(e.clone(), true);
            let r = responder(&ctx, &g, &post_con(RUTA_TRABAJOS, Some(&propio), cuerpo));
            assert_eq!(r.estado, 202, "{}", String::from_utf8_lossy(&r.cuerpo));
            let j: serde_json::Value = serde_json::from_slice(&r.cuerpo).unwrap_or_default();
            assert_eq!(j["dialogos_esperados"], 1, "{cuerpo}");
            let lotes = e.esperar();
            assert_eq!(lotes.len(), 1, "{cuerpo}");
            assert_eq!(lotes[0].0, Verbo::Finish);
            assert_eq!(
                lotes[0].1,
                [Vista {
                    id: "TASK-001".to_owned(),
                    version: "-".to_owned()
                }]
            );
        }

        // Control: `approve` de dos tareas con version, 1 + 2 dialogos.
        let e = Arc::new(Apunta::default());
        let ctx = contexto(e.clone(), true);
        let r = responder(&ctx, &g, &post_de(RUTA_TRABAJOS, Some(&propio), 2));
        let j: serde_json::Value = serde_json::from_slice(&r.cuerpo).unwrap_or_default();
        assert_eq!((r.estado, j["dialogos_esperados"].clone()), (202, 3.into()));
        assert_eq!(e.esperar()[0].0, Verbo::Approve);
    }
}
