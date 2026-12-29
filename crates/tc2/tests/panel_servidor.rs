//! F11-4a (TASK-240): el servidor local de `tc2 panel`: puerto libre, panel
//! vivo, seguridad y pagina estatica. Cada test lanza `tc2 panel` como proceso
//! hijo con un guardian que lo mata al soltarse, y en modo prueba
//! (`TC2_PANEL_PRUEBA`) el servidor termina al cerrarse su stdin o tras un
//! tope, para que un test que muere no deje un `tc2.exe` huerfano.
//!
//! El navegador se sustituye por un registrador (`TC2_PANEL_NAVEGADOR`). El
//! unico `bind` de los tests esta en `comun/http_mock.rs` (TASK-159): aqui
//! solo se conecta como cliente.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use comun::http_mock::{Mock, serie};
use comun::tareas::{rama_de_estado, tarea_con};
use comun::{Fixture, escribir, orden_tc2, texto};
use tc2::panel::web::carga_externa;

const ROADMAP: &str = "# Roadmap\n\n<!-- manual:inicio -->\n### H1 — Unico\n<!-- manual:fin -->\n";

/// Vida maxima de un servidor de prueba, en segundos, si el test no lo
/// cierra antes.
const TOPE: &str = "120";

/// Un proyecto de tc2 de juguete (rama de estado local con una tarea).
fn proyecto(f: &Fixture, nombre: &str) -> PathBuf {
    let repo = f.repo_sin_remoto(nombre);
    let ficheros = vec![
        (
            "TASK-001/tarea.md".to_owned(),
            tarea_con("TASK-001", 1, "planificada", &[], |_| {}),
        ),
        ("ROADMAP.md".to_owned(), ROADMAP.to_owned()),
    ];
    rama_de_estado(
        f,
        &repo,
        &[(&ficheros, "estado: new\n\nOperacion: new|todo\n")],
    );
    repo
}

/// Un `tc2 panel` en marcha. Al soltarlo se mata al hijo.
struct Servidor {
    hijo: Child,
    stdin: Option<ChildStdin>,
    url: String,
    puerto: u16,
    token: String,
    stderr: Arc<Mutex<String>>,
    _lineas: Receiver<String>,
}

impl Drop for Servidor {
    fn drop(&mut self) {
        self.stdin.take();
        let _ = self.hijo.kill();
        let _ = self.hijo.wait();
    }
}

/// Lo que da un `tc2 panel` que termina antes de dar su URL.
struct Salio {
    codigo: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Servidor {
    /// Lanza `tc2 panel <args>` en `repo`; da el servidor en cuanto imprime
    /// su URL, o lo que dijo si termina sin darla. Un servidor que ni da la
    /// URL ni termina en 30 s hace fallar el test (y se mata).
    fn lanzar(
        f: &Fixture,
        repo: &Path,
        args: &[&str],
        entorno: &[(&str, &Path)],
    ) -> Result<Self, Salio> {
        let mut c = orden_tc2();
        c.arg("panel")
            .args(args)
            .current_dir(repo)
            .envs(f.entorno())
            .env("TC2_PANEL_PRUEBA", TOPE)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (k, v) in entorno {
            c.env(k, v);
        }
        let mut hijo = c.spawn().expect("lanzar tc2 panel");
        let stdin = hijo.stdin.take();
        let stderr: Arc<Mutex<String>> = Arc::default();
        let (e, destino) = (hijo.stderr.take().unwrap(), stderr.clone());
        std::thread::spawn(move || {
            for l in BufReader::new(e).lines().map_while(Result::ok) {
                let mut d = destino.lock().unwrap();
                d.push_str(&l);
                d.push('\n');
            }
        });
        let (tx, lineas) = mpsc::channel();
        let out = hijo.stdout.take().unwrap();
        std::thread::spawn(move || {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        let mut s = Self {
            hijo,
            stdin,
            url: String::new(),
            puerto: 0,
            token: String::new(),
            stderr,
            _lineas: mpsc::channel().1,
        };
        let mut vistas = String::new();
        let limite = Instant::now() + Duration::from_secs(30);
        loop {
            let resto = limite.saturating_duration_since(Instant::now());
            match lineas.recv_timeout(resto) {
                Ok(l) => {
                    let url = l
                        .split_whitespace()
                        .find(|p| p.starts_with("http://127.0.0.1:"))
                        .map(str::to_owned);
                    vistas.push_str(&l);
                    vistas.push('\n');
                    if let Some(url) = url {
                        let (_, resto) = url.split_once("127.0.0.1:").unwrap();
                        s.puerto = resto.split('/').next().unwrap().parse().unwrap();
                        s.token = url.split_once("?t=").map_or("", |(_, t)| t).to_owned();
                        s.url = url;
                        s._lineas = lineas;
                        return Ok(s);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => {
                    let codigo = s.hijo.wait().ok().and_then(|x| x.code());
                    std::thread::sleep(Duration::from_millis(200));
                    let stderr = s.stderr.lock().unwrap().clone();
                    return Err(Salio {
                        codigo,
                        stdout: vistas,
                        stderr,
                    });
                }
                Err(RecvTimeoutError::Timeout) => {
                    panic!("tc2 panel no dio su URL en 30 s: {vistas}")
                }
            }
        }
    }

    fn arrancar(f: &Fixture, repo: &Path, args: &[&str], entorno: &[(&str, &Path)]) -> Self {
        match Self::lanzar(f, repo, args, entorno) {
            Ok(s) => s,
            Err(x) => panic!(
                "tc2 panel termino sin URL: {:?}\nstdout: {}\nstderr: {}",
                x.codigo, x.stdout, x.stderr
            ),
        }
    }

    /// Cierra su stdin y espera a que salga solo; da su codigo.
    fn cerrar(mut self) -> Option<i32> {
        self.stdin.take();
        let limite = Instant::now() + Duration::from_secs(15);
        loop {
            if let Some(e) = self.hijo.try_wait().unwrap() {
                return e.code();
            }
            assert!(
                Instant::now() < limite,
                "tc2 panel no salio al cerrar stdin"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Espera a que stderr contenga `trozo` (hasta 10 s) y da su texto.
    fn stderr_con(&self, trozo: &str) -> String {
        let limite = Instant::now() + Duration::from_secs(10);
        loop {
            let t = self.stderr.lock().unwrap().clone();
            if t.contains(trozo) || Instant::now() > limite {
                return t;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn pedir(&self, metodo: &str, ruta: &str, cabeceras: &[(&str, &str)]) -> Respuesta {
        pedir(self.puerto, metodo, ruta, cabeceras)
    }

    fn pedir_con(
        &self,
        metodo: &str,
        ruta: &str,
        cabeceras: &[(&str, &str)],
        cuerpo: &str,
    ) -> Respuesta {
        pedir_con(self.puerto, metodo, ruta, cabeceras, Some(cuerpo))
    }

    /// `GET` con el token en `Authorization: Bearer`.
    fn con_token(&self, ruta: &str) -> Respuesta {
        let b = format!("Bearer {}", self.token);
        self.pedir("GET", ruta, &[("Authorization", &b)])
    }

    /// Canjea el token y da la cookie que pone el servidor.
    fn cookie(&self) -> String {
        let r = self.pedir("GET", &format!("/?t={}", self.token), &[]);
        assert_eq!(r.estado, 303, "{r:?}");
        r.cabecera("set-cookie")
            .expect("sin Set-Cookie")
            .split(';')
            .next()
            .unwrap()
            .to_owned()
    }

    fn panel_json(&self, de: &Path) -> PathBuf {
        de.join(".git").join("taskcodetwo").join("panel.json")
    }
}

#[derive(Debug)]
struct Respuesta {
    estado: u16,
    cabeceras: Vec<(String, String)>,
    cuerpo: String,
}

impl Respuesta {
    fn cabecera(&self, nombre: &str) -> Option<&str> {
        self.cabeceras
            .iter()
            .find(|(k, _)| k == nombre)
            .map(|(_, v)| v.as_str())
    }
}

/// Una peticion cruda a 127.0.0.1:`puerto`; el `Host` es el propio salvo que
/// `cabeceras` ponga otro. Si en 3 s no hay respuesta entera, falla.
fn pedir(puerto: u16, metodo: &str, ruta: &str, cabeceras: &[(&str, &str)]) -> Respuesta {
    pedir_con(puerto, metodo, ruta, cabeceras, None)
}

/// [`pedir`] con `cuerpo` (y su `Content-Length`), si lo hay (TASK-246).
fn pedir_con(
    puerto: u16,
    metodo: &str,
    ruta: &str,
    cabeceras: &[(&str, &str)],
    cuerpo: Option<&str>,
) -> Respuesta {
    let mut s = conectar(puerto);
    s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let mut p = format!("{metodo} {ruta} HTTP/1.1\r\n");
    if !cabeceras
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("host"))
    {
        p.push_str(&format!("Host: 127.0.0.1:{puerto}\r\n"));
    }
    for (k, v) in cabeceras {
        p.push_str(&format!("{k}: {v}\r\n"));
    }
    if let Some(c) = cuerpo {
        p.push_str(&format!("Content-Length: {}\r\n", c.len()));
    }
    p.push_str("\r\n");
    if let Some(c) = cuerpo {
        p.push_str(c);
    }
    s.write_all(p.as_bytes()).unwrap();
    let mut crudo = Vec::new();
    s.read_to_end(&mut crudo)
        .unwrap_or_else(|e| panic!("sin respuesta a {metodo} {ruta}: {e}"));
    let t = texto(&crudo);
    let (cabeza, cuerpo) = t.split_once("\r\n\r\n").expect("respuesta sin cabecera");
    let mut lineas = cabeza.lines();
    let estado = lineas
        .next()
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let cabeceras = lineas
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_owned()))
        .collect();
    Respuesta {
        estado,
        cabeceras,
        cuerpo: cuerpo.to_owned(),
    }
}

fn conectar(puerto: u16) -> TcpStream {
    TcpStream::connect_timeout(
        &SocketAddr::from((Ipv4Addr::LOCALHOST, puerto)),
        Duration::from_secs(5),
    )
    .expect("conectar con el panel")
}

/// Un registrador de navegador: un script que escribe su primer argumento en
/// `registro`. Da `(script, registro)`.
fn registrador(f: &Fixture) -> (PathBuf, PathBuf) {
    let registro = f.raiz.join("navegador.registro");
    let script = if cfg!(windows) {
        let s = f.raiz.join("navegador.cmd");
        escribir(&f.raiz, "navegador.cmd", "@echo %*> \"%TC2_REGISTRO%\"\r\n");
        s
    } else {
        let s = f.raiz.join("navegador.sh");
        escribir(
            &f.raiz,
            "navegador.sh",
            "#!/bin/sh\necho \"$1\" > \"$TC2_REGISTRO\"\n",
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&s, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        s
    };
    (script, registro)
}

/// Lo que el registrador recibio, si llego a recibir algo (hasta 10 s).
fn registrado(registro: &Path) -> Option<String> {
    let limite = Instant::now() + Duration::from_secs(10);
    while Instant::now() < limite {
        if let Ok(t) = std::fs::read_to_string(registro)
            && t.ends_with('\n')
        {
            return Some(t.trim().trim_matches('"').to_owned());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}

// ---------------------------------------------------------------- C1

/// Criterio 1: `tc2 panel` abre el navegador en la URL del puerto, y tras
/// canjear el token la pagina trae las pestanas Dashboard y Planificacion.
#[test]
fn abre_el_navegador_en_la_url_y_sirve_las_pestanas() {
    let f = Fixture::nueva("panel-srv-navegador");
    let repo = proyecto(&f, "uno");
    let (script, registro) = registrador(&f);
    let s = Servidor::arrancar(
        &f,
        &repo,
        &[],
        &[
            ("TC2_PANEL_NAVEGADOR", &script),
            ("TC2_REGISTRO", &registro),
        ],
    );
    assert!(s.url.starts_with("http://127.0.0.1:"), "{}", s.url);
    assert!(s.url.contains("/?t="), "{}", s.url);
    assert_eq!(s.token.len(), 64, "{}", s.url);
    assert_eq!(registrado(&registro).as_deref(), Some(s.url.as_str()));

    let cookie = s.cookie();
    let r = s.pedir("GET", "/", &[("Cookie", &cookie)]);
    assert_eq!(r.estado, 200, "{r:?}");
    assert!(r.cabecera("content-type").unwrap().starts_with("text/html"));
    assert!(r.cuerpo.contains("/app.js") && r.cuerpo.contains("/app.css"));
    for ruta in ["/app.css", "/app.js"] {
        assert_eq!(s.pedir("GET", ruta, &[("Cookie", &cookie)]).estado, 200);
    }
    // La app Vue (TASK-241) trae las pestanas en su bundle.
    let js = s.pedir("GET", "/app.js", &[("Cookie", &cookie)]);
    assert!(js.cuerpo.contains("Dashboard"), "pestana Dashboard");
    assert!(js.cuerpo.contains("Planificación"), "pestana Planificacion");
    let api = s.pedir("GET", "/api/v1/panel", &[("Cookie", &cookie)]);
    assert_eq!(api.estado, 200, "{api:?}");
    let v: serde_json::Value = serde_json::from_str(&api.cuerpo).unwrap();
    assert_eq!(v["version"], 1);
    assert_eq!(v["tareas"][0]["id"], "TASK-001");
    assert_eq!(s.cerrar(), Some(0));
}

/// Criterio 1: si el navegador falla, avisa con la URL y el servidor sigue.
#[test]
fn si_el_navegador_falla_avisa_con_la_url_y_sigue() {
    let f = Fixture::nueva("panel-srv-navegador-roto");
    let repo = proyecto(&f, "uno");
    let inexistente = f.raiz.join("no-existe-este-navegador");
    let s = Servidor::arrancar(&f, &repo, &[], &[("TC2_PANEL_NAVEGADOR", &inexistente)]);
    let err = s.stderr_con("abre ");
    assert!(err.contains("no se pudo abrir el navegador"), "{err}");
    assert!(err.contains(&s.url), "{err}");
    assert_eq!(s.con_token("/api/v1/salud").estado, 200);
}

/// `--sin-navegador` no lo abre.
#[test]
fn sin_navegador_no_lo_abre() {
    let f = Fixture::nueva("panel-srv-sin-navegador");
    let repo = proyecto(&f, "uno");
    let (script, registro) = registrador(&f);
    let s = Servidor::arrancar(
        &f,
        &repo,
        &["--sin-navegador"],
        &[
            ("TC2_PANEL_NAVEGADOR", &script),
            ("TC2_REGISTRO", &registro),
        ],
    );
    assert_eq!(s.con_token("/api/v1/salud").estado, 200);
    std::thread::sleep(Duration::from_millis(1500));
    assert!(
        !registro.exists(),
        "el navegador se abrio con --sin-navegador"
    );
}

// ---------------------------------------------------------------- C2

/// Criterio 2: dos proyectos a la vez, cada uno en su puerto libre, con su
/// `id` y su `panel.json`; el token y la cookie de uno no valen en el otro.
#[test]
fn dos_proyectos_arrancan_a_la_vez_en_puertos_distintos() {
    let f = Fixture::nueva("panel-srv-dos");
    let (a, b) = (proyecto(&f, "a"), proyecto(&f, "b"));
    let sa = Servidor::arrancar(&f, &a, &["--sin-navegador"], &[]);
    let sb = Servidor::arrancar(&f, &b, &["--sin-navegador"], &[]);
    assert_ne!(sa.puerto, sb.puerto);
    assert_ne!(sa.token, sb.token);
    let id = |s: &Servidor| {
        let r = s.con_token("/api/v1/salud");
        assert_eq!(r.estado, 200, "{r:?}");
        serde_json::from_str::<serde_json::Value>(&r.cuerpo).unwrap()
    };
    let (ja, jb) = (id(&sa), id(&sb));
    assert_ne!(ja["id"], jb["id"]);
    assert_ne!(ja["nonce"], jb["nonce"]);
    // Cada uno deja su panel.json con su puerto.
    for (s, repo) in [(&sa, &a), (&sb, &b)] {
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(s.panel_json(repo)).unwrap()).unwrap();
        assert_eq!(v["puerto"], s.puerto);
        assert_eq!(v["token"], s.token.as_str());
    }
    // La cookie de uno (por puerto) no abre el otro.
    let cookie_a = sa.cookie();
    assert!(
        cookie_a.starts_with(&format!("tc2_panel_{}=", sa.puerto)),
        "{cookie_a}"
    );
    let r = sb.pedir("GET", "/api/v1/salud", &[("Cookie", &cookie_a)]);
    assert_eq!(r.estado, 401, "{r:?}");
    let r = sb.pedir(
        "GET",
        "/api/v1/salud",
        &[("Authorization", &format!("Bearer {}", sa.token))],
    );
    assert_eq!(r.estado, 401, "{r:?}");
}

/// Criterio 2: con `--puerto N` ocupado falla con el motivo, sin buscar otro
/// puerto ni escribir `panel.json`.
#[test]
fn puerto_ocupado_falla_con_motivo() {
    let _serie = serie();
    let f = Fixture::nueva("panel-srv-ocupado");
    let repo = proyecto(&f, "uno");
    let ocupante = Mock::nuevo();
    let n = ocupante.puerto.to_string();
    match Servidor::lanzar(&f, &repo, &["--puerto", &n, "--sin-navegador"], &[]) {
        Ok(s) => panic!("arranco en {} con el puerto {n} ocupado", s.url),
        Err(x) => {
            assert_ne!(x.codigo, Some(0), "{}{}", x.stdout, x.stderr);
            assert!(x.stderr.contains(&n), "{}", x.stderr);
            assert!(x.stderr.contains("127.0.0.1"), "{}", x.stderr);
            assert!(!x.stdout.contains("http://"), "{}", x.stdout);
        }
    }
    assert!(!repo.join(".git/taskcodetwo/panel.json").exists());
}

/// Fuera de un proyecto: error sin arrancar ni crear nada.
#[test]
fn sin_proyecto_falla_y_no_crea_nada() {
    let f = Fixture::nueva("panel-srv-sin-proyecto");
    let vacia = f.raiz.join("nada");
    std::fs::create_dir_all(&vacia).unwrap();
    match Servidor::lanzar(&f, &vacia, &["--sin-navegador"], &[]) {
        Ok(s) => panic!("arranco fuera de un proyecto: {}", s.url),
        Err(x) => {
            assert_ne!(x.codigo, Some(0), "{}{}", x.stdout, x.stderr);
            assert!(!x.stdout.contains("http://"), "{}", x.stdout);
        }
    }
    assert_eq!(std::fs::read_dir(&vacia).unwrap().count(), 0);
}

/// Segundo arranque en el mismo proyecto: reutiliza el panel vivo (misma
/// URL, salida 0) porque su salud da el mismo `id` y `nonce`.
#[test]
fn el_segundo_arranque_reutiliza_el_panel_vivo() {
    let f = Fixture::nueva("panel-srv-reuso");
    let repo = proyecto(&f, "uno");
    let s = Servidor::arrancar(&f, &repo, &["--sin-navegador"], &[]);
    // Imprime la URL del vivo y sale solo, con 0 (no se queda sirviendo).
    let otro = Servidor::arrancar(&f, &repo, &["--sin-navegador"], &[]);
    assert_eq!(otro.url, s.url);
    assert_eq!(otro.cerrar(), Some(0));
    assert_eq!(s.con_token("/api/v1/salud").estado, 200);
}

/// Un pid vivo o un fichero viejo no bastan: con otro `nonce` en
/// `panel.json` no se reutiliza (se arranca uno nuevo), y el panel que sale
/// no borra un `panel.json` que ya no es suyo.
#[test]
fn panel_json_solo_se_reutiliza_y_se_borra_con_el_nonce_propio() {
    let f = Fixture::nueva("panel-srv-nonce");
    let repo = proyecto(&f, "uno");
    let s = Servidor::arrancar(&f, &repo, &["--sin-navegador"], &[]);
    let ruta = s.panel_json(&repo);
    let original = std::fs::read_to_string(&ruta).unwrap();
    let ajeno = original.replace(
        &serde_json::from_str::<serde_json::Value>(&original).unwrap()["nonce"]
            .as_str()
            .unwrap()
            .to_owned(),
        "ajeno",
    );
    assert_ne!(original, ajeno);
    std::fs::write(&ruta, &ajeno).unwrap();

    // Otro nonce: no es el panel vivo; arranca uno nuevo en otro puerto.
    let otro = Servidor::arrancar(&f, &repo, &["--sin-navegador"], &[]);
    assert_ne!(otro.puerto, s.puerto);
    let ahora: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&ruta).unwrap()).unwrap();
    assert_eq!(ahora["puerto"], otro.puerto);
    // El nuevo sale limpiamente y borra su panel.json (el nonce es el suyo).
    assert_eq!(otro.cerrar(), Some(0));
    assert!(!ruta.exists());

    // El primero escribe de nuevo el suyo ajeno y sale: no lo borra.
    std::fs::write(&ruta, &ajeno).unwrap();
    assert_eq!(s.cerrar(), Some(0));
    assert_eq!(std::fs::read_to_string(&ruta).unwrap(), ajeno);
}

// ---------------------------------------------------------------- C3

/// `Host` ajeno (o de otro puerto): 421, aunque el token sea bueno.
#[test]
fn host_ajeno_da_421() {
    let f = Fixture::nueva("panel-srv-host");
    let s = Servidor::arrancar(&f, &proyecto(&f, "uno"), &["--sin-navegador"], &[]);
    let bearer = format!("Bearer {}", s.token);
    let otro_puerto = format!("127.0.0.1:{}", s.puerto.wrapping_add(1));
    for host in [
        "evil.example",
        "evil.example:80",
        otro_puerto.as_str(),
        "127.0.0.1",
    ] {
        let r = s.pedir(
            "GET",
            "/api/v1/salud",
            &[("Host", host), ("Authorization", &bearer)],
        );
        assert_eq!(r.estado, 421, "{host}: {r:?}");
    }
    // `localhost:<puerto>` es propio.
    let propio = format!("localhost:{}", s.puerto);
    let r = s.pedir(
        "GET",
        "/api/v1/salud",
        &[("Host", &propio), ("Authorization", &bearer)],
    );
    assert_eq!(r.estado, 200, "{r:?}");
}

/// `Origin` ajeno: rechazado; el propio: pasa.
#[test]
fn origin_ajeno_se_rechaza() {
    let f = Fixture::nueva("panel-srv-origin");
    let s = Servidor::arrancar(&f, &proyecto(&f, "uno"), &["--sin-navegador"], &[]);
    let bearer = format!("Bearer {}", s.token);
    for origen in ["http://evil.example", "null", "http://127.0.0.1:1"] {
        let r = s.pedir(
            "GET",
            "/api/v1/salud",
            &[("Origin", origen), ("Authorization", &bearer)],
        );
        assert_eq!(r.estado, 403, "{origen}: {r:?}");
    }
    let propio = format!("http://127.0.0.1:{}", s.puerto);
    let r = s.pedir(
        "GET",
        "/api/v1/salud",
        &[("Origin", &propio), ("Authorization", &bearer)],
    );
    assert_eq!(r.estado, 200, "{r:?}");
}

/// Solo `GET` y `HEAD` en modo lectura: el resto (tambien `get` en
/// minusculas y un metodo inventado), con el `Origin` propio, da 405 con
/// `Allow` a toda ruta, la del chunk de Accion y la del lote incluidas
/// (TASK-246 y criterio 2 de la TASK-264); sin `Origin`, 403 antes de mirar
/// el metodo. `HEAD` no lleva cuerpo.
#[test]
fn solo_get_y_head() {
    let f = Fixture::nueva("panel-srv-metodos");
    let s = Servidor::arrancar(&f, &proyecto(&f, "uno"), &["--sin-navegador"], &[]);
    let bearer = format!("Bearer {}", s.token);
    let propio = format!("http://127.0.0.1:{}", s.puerto);
    for m in [
        "POST", "PUT", "DELETE", "PATCH", "OPTIONS", "TRACE", "FOO", "get",
    ] {
        for ruta in [
            "/",
            "/app.js",
            "/app-accion.js",
            "/api/v1/panel",
            "/api/v1/trabajos",
            "/no-existe",
        ] {
            let r = s.pedir(m, ruta, &[("Authorization", &bearer), ("Origin", &propio)]);
            assert_eq!(r.estado, 405, "{m} {ruta}: {r:?}");
            assert_eq!(r.cabecera("allow"), Some("GET, HEAD"), "{m} {ruta}");
            let r = s.pedir(m, ruta, &[("Authorization", &bearer)]);
            assert_eq!(r.estado, 403, "{m} {ruta} sin Origin: {r:?}");
        }
    }
    let r = s.pedir("HEAD", "/api/v1/salud", &[("Authorization", &bearer)]);
    assert_eq!(r.estado, 200, "{r:?}");
    assert_eq!(r.cuerpo, "");
    assert!(
        r.cabecera("content-length")
            .unwrap()
            .parse::<usize>()
            .unwrap()
            > 0
    );
}

/// Criterio 1 de la TASK-264 con el servidor real: en `tc2 panel` (lectura)
/// se sirven el indice y el bundle, pero el chunk de la familia Accion da
/// 404; con `tc2 panel --trabajo`, el chunk se sirve. Prueba que el cableado
/// real usa el modo, no solo `web::buscar`.
#[test]
fn accion_no_se_descarga_en_lectura() {
    let f = Fixture::nueva("panel-srv-accion");
    let repo = proyecto(&f, "uno");
    let lectura = Servidor::arrancar(&f, &repo, &["--sin-navegador"], &[]);
    for ruta in ["/", "/app.js"] {
        assert_eq!(lectura.con_token(ruta).estado, 200, "{ruta}");
    }
    let r = lectura.con_token("/app-accion.js");
    assert_eq!(r.estado, 404, "{r:?}");
    assert_eq!(lectura.cerrar(), Some(0));

    let trabajo = Servidor::arrancar(&f, &repo, &["--sin-navegador", "--trabajo"], &[]);
    let r = trabajo.con_token("/app-accion.js");
    assert_eq!(r.estado, 200, "{r:?}");
    assert_eq!(
        r.cabecera("content-type"),
        Some("text/javascript; charset=utf-8")
    );
    assert!(r.cuerpo.contains("familia-accion"));
}

/// Sin token (o con uno malo) no se sirve nada; el token bueno se canjea por
/// una cookie `HttpOnly; SameSite=Strict` nombrada por puerto y se redirige a
/// una URL sin token.
#[test]
fn sin_token_falla_y_con_token_se_canjea_por_cookie() {
    let f = Fixture::nueva("panel-srv-token");
    let s = Servidor::arrancar(&f, &proyecto(&f, "uno"), &["--sin-navegador"], &[]);
    for ruta in ["/", "/app.js", "/api/v1/panel", "/api/v1/salud"] {
        assert_eq!(s.pedir("GET", ruta, &[]).estado, 401, "{ruta}");
    }
    assert_eq!(s.pedir("GET", "/?t=malo", &[]).estado, 403);
    let mala = format!("tc2_panel_{}=malo", s.puerto);
    assert_eq!(s.pedir("GET", "/", &[("Cookie", &mala)]).estado, 401);
    assert_eq!(
        s.pedir("GET", "/", &[("Authorization", "Bearer malo")])
            .estado,
        401
    );

    let r = s.pedir("GET", &format!("/?t={}", s.token), &[]);
    assert_eq!(r.estado, 303, "{r:?}");
    assert_eq!(r.cabecera("location"), Some("/"));
    let c = r.cabecera("set-cookie").unwrap();
    assert!(
        c.starts_with(&format!("tc2_panel_{}={}", s.puerto, s.token)),
        "{c}"
    );
    assert!(c.contains("HttpOnly"), "{c}");
    assert!(c.contains("SameSite=Strict"), "{c}");
    assert!(!r.cuerpo.contains(&s.token));
    // Con la cookie, entra; con otro nombre de cookie, no.
    let cookie = s.cookie();
    assert_eq!(s.pedir("GET", "/", &[("Cookie", &cookie)]).estado, 200);
    let sin_puerto = format!("tc2_panel={}", s.token);
    assert_eq!(s.pedir("GET", "/", &[("Cookie", &sin_puerto)]).estado, 401);
}

/// Una conexion ociosa (sin mandar nada, o a medias) no bloquea a las demas.
#[test]
fn una_conexion_ociosa_no_bloquea_a_las_demas() {
    let f = Fixture::nueva("panel-srv-ocioso");
    let s = Servidor::arrancar(&f, &proyecto(&f, "uno"), &["--sin-navegador"], &[]);
    let _vacia = conectar(s.puerto);
    let mut a_medias = conectar(s.puerto);
    a_medias.write_all(b"GET /api/v1/salud HTT").unwrap();
    let t = Instant::now();
    for _ in 0..3 {
        assert_eq!(s.con_token("/api/v1/salud").estado, 200);
    }
    assert!(t.elapsed() < Duration::from_secs(3), "{:?}", t.elapsed());
}

// ---------------------------------------------------------------- C4

/// Toda respuesta, buena o mala, lleva la CSP, `nosniff` y `no-referrer`, y
/// el tipo MIME de lo servido es el de la tabla cerrada.
#[test]
fn toda_respuesta_lleva_csp_nosniff_y_el_mime_cerrado() {
    let f = Fixture::nueva("panel-srv-cabeceras");
    let s = Servidor::arrancar(&f, &proyecto(&f, "uno"), &["--sin-navegador"], &[]);
    let cookie = s.cookie();
    let c = [("Cookie", cookie.as_str())];
    let casos = [
        (s.pedir("GET", "/", &c), 200, "text/html; charset=utf-8"),
        (
            s.pedir("GET", "/app.css", &c),
            200,
            "text/css; charset=utf-8",
        ),
        (
            s.pedir("GET", "/app.js", &c),
            200,
            "text/javascript; charset=utf-8",
        ),
        (s.pedir("GET", "/api/v1/panel", &c), 200, "application/json"),
        (s.pedir("GET", "/api/v1/salud", &c), 200, "application/json"),
        (
            s.pedir("GET", "/no-existe", &c),
            404,
            "text/plain; charset=utf-8",
        ),
        (
            s.pedir("GET", "/../Cargo.toml", &c),
            404,
            "text/plain; charset=utf-8",
        ),
        (s.pedir("GET", "/", &[]), 401, "text/plain; charset=utf-8"),
        (
            s.pedir(
                "POST",
                "/",
                &[
                    ("Cookie", cookie.as_str()),
                    ("Origin", &format!("http://127.0.0.1:{}", s.puerto)),
                ],
            ),
            405,
            "text/plain; charset=utf-8",
        ),
        (s.pedir("POST", "/", &c), 403, "text/plain; charset=utf-8"),
        (
            s.pedir("GET", "/", &[("Host", "x")]),
            421,
            "text/plain; charset=utf-8",
        ),
        (
            s.pedir("GET", "/", &[("Origin", "http://x")]),
            403,
            "text/plain; charset=utf-8",
        ),
    ];
    for (r, estado, mime) in &casos {
        assert_eq!(r.estado, *estado, "{r:?}");
        assert_eq!(r.cabecera("content-type"), Some(*mime), "{r:?}");
        assert_eq!(
            r.cabecera("content-security-policy"),
            Some("default-src 'self'"),
            "{r:?}"
        );
        assert_eq!(
            r.cabecera("x-content-type-options"),
            Some("nosniff"),
            "{r:?}"
        );
        assert_eq!(r.cabecera("referrer-policy"), Some("no-referrer"), "{r:?}");
        assert_eq!(r.cabecera("connection"), Some("close"), "{r:?}");
        assert!(
            !r.cabeceras
                .iter()
                .any(|(k, _)| k.starts_with("access-control-")),
            "sin CORS: {r:?}"
        );
    }
    // Lo servido no llama a nada externo.
    for ruta in ["/", "/app.css", "/app.js"] {
        let r = s.pedir("GET", ruta, &c);
        assert_eq!(carga_externa(&r.cuerpo), None, "{ruta}");
    }
}

// ---------------------------------------------------------------- TASK-246

/// P1.2 (criterio 1 de TASK-246) con el servidor real en modo trabajo
/// (`tc2 panel --trabajo`): no deja `panel.json` (el token solo sale por la
/// terminal); un `POST` como el de `curl`, sin `Origin`, da 403 con la CSP y
/// las refs del repo iguales. Control positivo: con el `Origin` propio, 202
/// con `dialogos_esperados`, y el trabajo, consultado hasta que termina, sale
/// `rechazada` con el motivo del canario de la clave desechable (nunca se
/// llega a Windows Hello: la configuracion de git esta aislada y la clave de
/// firma no es FIDO) y las refs siguen iguales. `finish` de dos tareas da
/// 400 `tareas-invalidas` (TASK-258) y la API dice `modo: trabajo`.
#[test]
fn post_como_curl_da_403_con_el_servidor_real() {
    let f = Fixture::nueva("panel-srv-trabajo");
    let repo = proyecto(&f, "uno");
    let clave = f.clave_ssh();
    // TASK-266: el hijo toma el cerrojo de la confirmacion en la raiz de
    // datos del usuario; la de la fixture, no el perfil real.
    let datos = f.datos();
    let s = Servidor::arrancar(
        &f,
        &repo,
        &["--sin-navegador", "--trabajo"],
        &[
            ("GIT_CONFIG_COUNT", Path::new("2")),
            ("GIT_CONFIG_KEY_0", Path::new("gpg.format")),
            ("GIT_CONFIG_VALUE_0", Path::new("ssh")),
            ("GIT_CONFIG_KEY_1", Path::new("user.signingkey")),
            ("GIT_CONFIG_VALUE_1", &clave),
            ("LOCALAPPDATA", &datos),
            ("XDG_CACHE_HOME", &datos),
        ],
    );
    assert_eq!(s.token.len(), 64, "{}", s.url);
    assert!(!s.panel_json(&repo).exists(), "modo trabajo sin panel.json");
    let refs = || f.crudo(&repo, &["for-each-ref"]);
    let antes = refs();
    let bearer = format!("Bearer {}", s.token);
    let cuerpo = format!(
        r#"{{"verbo":"approve","tareas":[{{"id":"TASK-001","version":"{}"}}]}}"#,
        "ab".repeat(20)
    );
    let json = ("Content-Type", "application/json");
    let r = s.pedir_con(
        "POST",
        "/api/v1/trabajos",
        &[("Authorization", &bearer), json],
        &cuerpo,
    );
    assert_eq!(r.estado, 403, "{r:?}");
    assert_eq!(
        r.cabecera("content-security-policy"),
        Some("default-src 'self'")
    );
    assert_eq!(refs(), antes);

    let propio = format!("http://127.0.0.1:{}", s.puerto);
    let con = [
        ("Authorization", bearer.as_str()),
        json,
        ("Origin", propio.as_str()),
    ];
    // TASK-258 (T1.2): `finish` entra por el POST, pero de una sola tarea;
    // con dos, 400 `tareas-invalidas` sin lanzar nada.
    let r = s.pedir_con(
        "POST",
        "/api/v1/trabajos",
        &con,
        r#"{"verbo":"finish","tareas":[{"id":"TASK-001"},{"id":"TASK-002"}]}"#,
    );
    assert_eq!(r.estado, 400, "{r:?}");
    let v: serde_json::Value = serde_json::from_str(&r.cuerpo).unwrap();
    assert_eq!(v["error"], "tareas-invalidas", "{r:?}");
    assert_eq!(refs(), antes);
    // H2 de la ronda 1: un `Content-Length` de mas de 8 KiB, 413 sin leer
    // el cuerpo (no se manda: el servidor contesta con la cabecera); con
    // `Transfer-Encoding`, 400; ninguno lanza nada.
    let grande = (8 * 1024 + 1).to_string();
    let r = s.pedir(
        "POST",
        "/api/v1/trabajos",
        &[
            ("Authorization", bearer.as_str()),
            json,
            ("Origin", propio.as_str()),
            ("Content-Length", grande.as_str()),
        ],
    );
    assert_eq!(r.estado, 413, "{r:?}");
    let r = s.pedir(
        "POST",
        "/api/v1/trabajos",
        &[
            ("Authorization", bearer.as_str()),
            json,
            ("Origin", propio.as_str()),
            ("Transfer-Encoding", "chunked"),
        ],
    );
    assert_eq!(r.estado, 400, "{r:?}");
    assert_eq!(refs(), antes);
    let r = s.pedir_con("POST", "/api/v1/trabajos", &con, &cuerpo);
    assert_eq!(r.estado, 202, "{r:?}");
    assert_eq!(
        r.cabecera("content-security-policy"),
        Some("default-src 'self'")
    );
    let v: serde_json::Value = serde_json::from_str(&r.cuerpo).unwrap();
    assert_eq!(v["dialogos_esperados"], 2, "{v}");
    let id = v["trabajo"].as_str().unwrap().to_owned();
    let limite = Instant::now() + Duration::from_secs(60);
    let t = loop {
        let r = s.con_token(&format!("/api/v1/trabajos/{id}"));
        assert_eq!(r.estado, 200, "{r:?}");
        let t: serde_json::Value = serde_json::from_str(&r.cuerpo).unwrap();
        if t["estado"] == "terminado" {
            break t;
        }
        assert!(Instant::now() < limite, "el trabajo no termino: {t}");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(t["tareas"][0]["resultado"], "rechazada", "{t}");
    let motivo = t["tareas"][0]["motivo"].as_str().unwrap_or_default();
    assert!(
        [
            "clave-sin-proteger",
            "confirmacion",
            "confirmacion-no-disponible"
        ]
        .contains(&motivo),
        "{t}"
    );
    assert_eq!(refs(), antes);
    assert_eq!(s.con_token("/api/v1/trabajos/otro").estado, 404);
    let api = s.con_token("/api/v1/panel");
    let p: serde_json::Value = serde_json::from_str(&api.cuerpo).unwrap();
    assert_eq!(p["modo"], "trabajo");
    assert!(!s.panel_json(&repo).exists());
}
