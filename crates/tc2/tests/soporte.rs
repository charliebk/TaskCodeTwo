//! Tests del soporte comun de los tests de integracion (`tests/comun`).
//! Van en un solo binario para no repetirse en cada fichero que declara
//! `mod comun;`.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeMap;
use std::ffi::OsStr;

/// A8-02: el lanzador comun quita las credenciales de la maquina (tokens de
/// los tres roles y GitHub Apps) y fija el idioma y el locale.
#[test]
fn el_lanzador_quita_credenciales_y_fija_el_idioma() {
    let c = comun::orden_tc2();
    base_del_lanzador(&c);
    assert_eq!(c.get_program(), OsStr::new(comun::BINARIO));
}

/// 4D-39: la copia del binario se lanza con la misma base que `orden_tc2`.
#[test]
fn el_lanzador_de_otro_binario_lleva_la_misma_base() {
    let otro = std::path::Path::new("otra-copia").join("tc2");
    let c = comun::orden_de(&otro);
    base_del_lanzador(&c);
    assert_eq!(c.get_program(), otro.as_os_str());
}

/// La base comun del lanzador en `c`: sin credenciales de la maquina y con
/// el idioma y el locale fijados.
fn base_del_lanzador(c: &std::process::Command) {
    let envs: BTreeMap<&OsStr, Option<&OsStr>> = c.get_envs().collect();
    for quitada in [
        "TC2_TOKEN_PERSONA",
        "TC2_TOKEN_AGENTE",
        "TC2_TOKEN_REVISOR",
        "TC2_APP_AGENTE_ID",
        "TC2_APP_AGENTE_CLAVE",
        "TC2_APP_REVISOR_ID",
        "TC2_APP_REVISOR_CLAVE",
    ] {
        assert_eq!(
            envs.get(OsStr::new(quitada)),
            Some(&None),
            "{quitada} tiene que quitarse del entorno"
        );
    }
    for (clave, valor) in [
        ("TC2_IDIOMA", "es"),
        ("LC_ALL", "C"),
        ("GIT_TERMINAL_PROMPT", "0"),
    ] {
        assert_eq!(
            envs.get(OsStr::new(clave)),
            Some(&Some(OsStr::new(valor))),
            "{clave}"
        );
    }
}

/// A8-20: el git de sistema comun lee la configuracion de la fixture, no la
/// del usuario que corre los tests.
#[test]
fn git_en_aisla_la_configuracion_del_usuario() {
    let f = comun::Fixture::nueva("soporte-git-en");
    let email = comun::git::git_en(&f.raiz, &f.entorno(), &["config", "--global", "user.email"]);
    assert_eq!(email.trim_end(), "prueba@example.com");
}

/// A8-20: sin `GIT_CONFIG_GLOBAL` no se lanza git (entraria la configuracion
/// global de quien corre los tests).
#[test]
#[should_panic(expected = "GIT_CONFIG_GLOBAL")]
fn git_en_sin_gitconfig_propio_no_lanza_git() {
    comun::git::git_en(std::path::Path::new("."), &[], &["--version"]);
}

/// A8-20 (MEN-1 de la revision 1): un git de escenario que falla para el
/// test, con los argumentos en el mensaje.
#[test]
#[should_panic(expected = "no-existe")]
fn git_en_con_un_git_que_falla_hace_panic() {
    let f = comun::Fixture::nueva("soporte-git-falla");
    comun::git::git_en(&f.raiz, &f.entorno(), &["rev-parse", "no-existe"]);
}

/// A8-20 (MEN-1 de la revision 1): git se lanza con `LC_ALL=C`,
/// `GIT_TERMINAL_PROMPT=0` y `GIT_CONFIG_NOSYSTEM=1`, aunque el entorno que
/// se le pasa diga otra cosa.
#[test]
fn git_en_fija_locale_y_prompt() {
    let f = comun::Fixture::nueva("soporte-git-entorno");
    // Solo el gitconfig de la fixture: `GIT_CONFIG_NOSYSTEM` lo pone git_en.
    let mut e: Vec<_> = f
        .entorno()
        .into_iter()
        .filter(|(k, _)| k != "GIT_CONFIG_NOSYSTEM")
        .collect();
    e.push(("LC_ALL".into(), "es_ES.UTF-8".into()));
    e.push(("GIT_TERMINAL_PROMPT".into(), "1".into()));
    let visto = comun::git::git_en(
        &f.raiz,
        &e,
        &[
            "-c",
            // Un echo por variable y no `printenv A B C`: el de macOS solo
            // admite un nombre.
            "alias.entorno=!echo \"$LC_ALL\"; echo \"$GIT_TERMINAL_PROMPT\"; echo \"$GIT_CONFIG_NOSYSTEM\"",
            "entorno",
        ],
    );
    assert_eq!(visto, "C\n0\n1\n");
}

/// A8-16 (MEN-2 de la revision 1): `salida` no da por bueno un exito que
/// escribe en stderr.
#[test]
#[should_panic(expected = "stderr en un exito")]
fn salida_rechaza_stderr_en_un_exito() {
    // El stderr lo escribe un alias de git, que trae su propio `sh`: el test
    // no depende de que haya un `sh` en el PATH (IMP-2 de la revision 2).
    let f = comun::Fixture::nueva("soporte-dos-salidas");
    let o = comun::git::git_salida(
        &f.raiz,
        &f.entorno(),
        &[
            "-c",
            "alias.dos-salidas=!echo ok; echo aviso >&2",
            "dos-salidas",
        ],
    );
    comun::salida(&o);
}

/// 4D-42: `partes` da el codigo, stdout y stderr de una salida, cada uno en
/// su sitio y sin exigir el contrato de `salida`.
#[test]
fn partes_da_codigo_stdout_y_stderr_en_su_sitio() {
    let f = comun::Fixture::nueva("soporte-partes");
    let o = comun::git::git_intento(
        &f.raiz,
        &f.entorno(),
        &[
            "-c",
            "alias.tres=!echo uno; echo dos; echo aviso >&2; exit 3",
            "tres",
        ],
    );
    assert_eq!(
        comun::partes(&o),
        (Some(3), "uno\ndos\n".to_owned(), "aviso\n".to_owned())
    );
}

/// IMP-1 (revision 1): `correr` lanza `tc2` con el entorno que se le da y
/// devuelve codigo, stdout y stderr.
#[test]
fn correr_lanza_con_el_entorno_dado() {
    let f = comun::Fixture::nueva("soporte-correr");
    let ingles = comun::con_pares(f.entorno(), &[(tc2::i18n::VARIABLE, "en")]);
    assert_eq!(
        comun::correr(&f.raiz, ingles, &["next", "x"]),
        (
            Some(2),
            "next uso motivo=argumentos-de-mas\n".to_owned(),
            "usage: next [--json] [--personas N]\n".to_owned()
        )
    );
}

/// IMP-1 (revision 1): `con_pares` pone los pares detras del entorno, en
/// orden (en `Command` gana el ultimo).
#[test]
fn con_pares_anade_los_pares_detras() {
    let e = comun::con_pares(vec![("A".into(), "1".into())], &[("B", "2"), ("A", "3")]);
    let esperado: Vec<(std::ffi::OsString, std::ffi::OsString)> = vec![
        ("A".into(), "1".into()),
        ("B".into(), "2".into()),
        ("A".into(), "3".into()),
    ];
    assert_eq!(e, esperado);
}

/// 4D-44: `es_hora` acepta la hora que escribe `fecha::instante` y rechaza
/// otra forma, una hora con texto de mas y una fecha que no existe.
#[test]
fn es_hora_acepta_solo_horas_utc_validas() {
    assert!(comun::es_hora(&tc2::fecha::instante(comun::tareas::BASE)));
    for mala in [
        "2026-10-01 09:00:00Z",
        "2026-10-01T09:00:00Z ",
        "2026-02-30T09:00:00Z",
        "",
    ] {
        assert!(!comun::es_hora(mala), "{mala:?}");
    }
}

/// 4D-45: `tarea_con` escribe lo que pone `ajustar` encima de la base de
/// `tarea` (sprint, estado, dependencias y el motivo de una descartada).
#[test]
fn tarea_con_aplica_el_ajuste_sobre_la_base() {
    use tc2::tarea::{self, Documento};
    let md = comun::tareas::tarea_con("TASK-009", 3, "descartada", &["TASK-001"], |t| {
        t.rama = Some("fix/task-009-x".to_owned());
    });
    let Ok(Documento::Formato2(t, _)) = tarea::leer(&md) else {
        panic!("no se lee: {md}");
    };
    assert_eq!(t.rama.as_deref(), Some("fix/task-009-x"), "{md}");
    assert_eq!((t.sprint, t.estado.as_str()), (3, "descartada"), "{md}");
    assert_eq!(t.dependencias, ["TASK-001"], "{md}");
    assert!(t.motivo.is_some(), "{md}");
}

/// 4D-47: `Fixture::refs` da `<ref> <objeto>` de todas las refs, o solo de
/// las de los patrones.
#[test]
fn refs_filtra_por_los_patrones() {
    let f = comun::Fixture::nueva("soporte-refs");
    let (_bare, clon) = f.remoto_y_clon();
    let main = f.crudo(&clon, &["rev-parse", "main"]);
    assert_eq!(
        f.refs(&clon, &["refs/heads/main"]),
        format!("refs/heads/main {main}")
    );
    let todas = f.refs(&clon, &[]);
    for r in [
        "refs/heads/develop ",
        "refs/heads/main ",
        "refs/remotes/origin/develop ",
    ] {
        assert!(todas.lines().any(|l| l.starts_with(r)), "{r}: {todas}");
    }
}

/// 4D-47: `Fixture::worktrees_con` da la lista de worktrees y la salida de
/// cada orden en cada uno, tambien en los que no son el principal.
#[test]
fn worktrees_con_lanza_las_ordenes_en_cada_worktree() {
    let f = comun::Fixture::nueva("soporte-worktrees");
    let repo = f.repo_sin_remoto("repo");
    f.crudo(&repo, &["worktree", "add", "-q", "-b", "otra", "../otro"]);
    comun::escribir(&f.raiz.join("otro"), "suelto.txt", "x\n");
    comun::escribir(&repo, "principal.txt", "y\n");
    let s = f.worktrees_con(
        &repo,
        &[
            &["status", "--porcelain"],
            &["rev-parse", "--abbrev-ref", "HEAD"],
        ],
    );
    assert_eq!(
        s.lines().filter(|l| l.starts_with("worktree ")).count(),
        2,
        "{s}"
    );
    for linea in ["?? principal.txt", "?? suelto.txt", "develop", "otra"] {
        assert!(s.lines().any(|l| l == linea), "falta {linea:?}: {s}");
    }
}

/// 4D-48: `Fixture::subir_a_develop` deja los ficheros en `develop` del
/// remoto, en un commit con el mensaje dado.
#[test]
fn subir_a_develop_publica_los_ficheros_en_el_remoto() {
    let f = comun::Fixture::nueva("soporte-subir");
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[("a/uno.txt", "1\n"), ("dos.txt", "2\n")], "subida");
    assert_eq!(
        f.crudo(&bare, &["log", "-1", "--format=%s", "develop"]),
        "subida\n"
    );
    assert_eq!(f.crudo(&bare, &["show", "develop:a/uno.txt"]), "1\n");
    assert_eq!(f.crudo(&bare, &["show", "develop:dos.txt"]), "2\n");
}

/// 4D-38: `git_intento` devuelve la salida de un git que falla sin hacer
/// panic, y sin `GIT_CONFIG_GLOBAL` tampoco lanza git.
#[test]
fn git_intento_devuelve_el_fallo_y_exige_gitconfig_propio() {
    let f = comun::Fixture::nueva("soporte-git-intento");
    let repo = f.repo_sin_remoto("repo");
    let o = comun::git::git_intento(&repo, &f.entorno(), &["rev-parse", "no-existe"]);
    assert!(!o.status.success(), "{}", comun::volcado(&o));
    assert!(
        comun::texto(&o.stderr).contains("no-existe"),
        "{}",
        comun::volcado(&o)
    );
    let sin_config = std::panic::catch_unwind(|| {
        comun::git::git_intento(&f.raiz, &[], &["--version"]);
    });
    let error = sin_config.expect_err("sin GIT_CONFIG_GLOBAL no se lanza git");
    let mensaje = error.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(mensaje.contains("GIT_CONFIG_GLOBAL"), "{mensaje}");
}

/// A8-16 (MEN-3 de la revision 1): `con_fila` exige que la fila escrita sea
/// la de la fase, el modo, el autor y la version esperados.
#[test]
#[should_panic(expected = "| start | manual | agente |")]
fn con_fila_rechaza_una_fila_de_otra_fase() {
    let hoy = tc2::fecha::instante(tc2::fecha::ahora());
    let antes = "actualizado: \"2020-01-01\"\n";
    let despues = format!(
        "actualizado: \"{}\"\n| {hoy} | start | manual | agente | {} |\n",
        &hoy[..10],
        tc2::VERSION
    );
    comun::remoto::con_fila(antes, &despues, "liberar", "agente");
}

/// A3-06: una sola `valor`, sobre la linea de contrato (la primera) y sin el
/// final de linea; no confunde una clave con otra que empieza igual.
#[test]
fn valor_recorta_y_lee_la_linea_de_contrato() {
    assert_eq!(comun::valor("k=v\n", "k"), Some("v"));
    assert_eq!(comun::valor("a k=1\nb k=2\n", "k"), Some("1"));
    assert_eq!(comun::valor("x kk=1 k=2", "k"), Some("2"));
}

/// A8-11: `http_mock` corta la primera respuesta de una ruta (cabeceras y la
/// mitad del cuerpo, y FIN) y despues sirve la entera, con los bytes exactos
/// aunque no sean UTF-8.
#[test]
fn http_mock_corta_una_vez_y_sirve_bytes_exactos() {
    use comun::http_mock::{Corte, Mock, Simulada, serie};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpStream;
    use std::time::Duration;

    let _serie = serie();
    let cuerpo = [0xff, 0x00, 0x80, 0x01];
    let m = Mock::nuevo();
    m.responder(
        "GET",
        "/b",
        Simulada::bytes(200, &cuerpo).cortada(Corte::AMitadDelCuerpo),
    );
    m.responder("GET", "/b", Simulada::bytes(200, &cuerpo));
    let pedir = || {
        let mut c = TcpStream::connect(("127.0.0.1", m.puerto)).expect("conectar");
        c.set_read_timeout(Some(Duration::from_secs(5)))
            .expect("plazo");
        c.write_all(b"GET /b HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
            .expect("enviar");
        c
    };
    // La cortada: el mock cierra (la lectura hasta el final no agota el
    // plazo) tras anunciar 4 bytes y mandar 2.
    let mut cortada = Vec::new();
    pedir()
        .read_to_end(&mut cortada)
        .expect("FIN tras el corte");
    let fin = cortada
        .windows(4)
        .position(|v| v == b"\r\n\r\n")
        .expect("cabeceras")
        + 4;
    let cabeceras = String::from_utf8_lossy(&cortada[..fin]);
    assert!(cabeceras.contains("Content-Length: 4"), "{cabeceras}");
    assert_eq!(&cortada[fin..], &cuerpo[..2]);
    // La entera, con su `Content-Length`.
    let c = pedir();
    let mut lector = BufReader::new(&c);
    loop {
        let mut l = String::new();
        assert!(
            lector.read_line(&mut l).expect("cabecera") > 0,
            "fin antes del cuerpo"
        );
        if l.trim().is_empty() {
            break;
        }
    }
    let mut leido = [0u8; 4];
    lector.read_exact(&mut leido).expect("cuerpo");
    assert_eq!(leido, cuerpo);
}

/// 4D-33: en el puerto de `puerto_cerrado` no escucha nadie.
#[test]
fn en_el_puerto_cerrado_no_escucha_nadie() {
    let puerto = comun::http_mock::puerto_cerrado();
    assert_ne!(puerto, 0);
    let c = std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], puerto)),
        std::time::Duration::from_secs(5),
    );
    assert!(c.is_err(), "conecto con el puerto {puerto}");
}

/// 4D-35: con `hook_que_deniega` el remoto rechaza el push, y lo acepta al
/// borrar la ruta que devuelve.
#[test]
fn el_hook_que_deniega_rechaza_el_push_hasta_que_se_borra() {
    let f = comun::Fixture::nueva("soporte-hook");
    let (bare, clon) = f.remoto_y_clon();
    comun::escribir(&clon, "nuevo.txt", "x\n");
    f.crudo(&clon, &["add", "nuevo.txt"]);
    f.crudo(&clon, &["commit", "-q", "-m", "nuevo"]);
    let hook = comun::hook_que_deniega(&bare);
    let push =
        || comun::git::git_intento(&clon, &f.entorno(), &["push", "-q", "origin", "develop"]);
    let o = push();
    assert!(
        !o.status.success(),
        "el remoto acepto: {}",
        comun::volcado(&o)
    );
    assert!(
        comun::texto(&o.stderr).contains("pre-receive"),
        "{}",
        comun::volcado(&o)
    );
    std::fs::remove_file(&hook).expect("borrar el hook");
    let o = push();
    assert!(o.status.success(), "{}", comun::volcado(&o));
}

/// A8-12: la instantanea comun ve una carpeta vacia nueva, un fichero en una
/// subcarpeta y un contenido cambiado con el mismo tamano.
#[test]
fn instantanea_ve_carpetas_vacias_y_subcarpetas() {
    let f = comun::Fixture::nueva("soporte-instantanea");
    let dir = f.raiz.join("foto");
    comun::escribir(&dir, "raiz.txt", "abc");
    let antes = comun::instantanea(&dir, &[]);
    assert!(antes["raiz.txt"].starts_with("3 "), "{antes:?}");

    std::fs::create_dir(dir.join("vacia")).unwrap();
    let con_vacia = comun::instantanea(&dir, &[]);
    assert_ne!(
        antes, con_vacia,
        "una carpeta vacia nueva no cambio la foto"
    );
    assert_eq!(con_vacia.get("vacia").map(String::as_str), Some("dir"));

    comun::escribir(&dir, "a/b/f.txt", "x");
    let con_sub = comun::instantanea(&dir, &[]);
    assert_ne!(
        con_vacia, con_sub,
        "un fichero en una subcarpeta no cambio la foto"
    );
    assert!(con_sub.contains_key("a/b/f.txt"), "{con_sub:?}");

    comun::escribir(&dir, "raiz.txt", "abd");
    assert_ne!(
        con_sub,
        comun::instantanea(&dir, &[]),
        "un contenido distinto del mismo tamano no cambio la foto"
    );
}

/// A8-12: los nombres excluidos no cambian la foto, en la raiz ni en una
/// subcarpeta, y una carpeta excluida se salta entera; una carpeta que no
/// existe da la foto vacia.
#[test]
fn instantanea_ignora_los_nombres_excluidos() {
    let f = comun::Fixture::nueva("soporte-instantanea-excluir");
    let dir = f.raiz.join("foto");
    comun::escribir(&dir, "sub/f.txt", "1");
    let excluir = ["marca", "cache"];
    let antes = comun::instantanea(&dir, &excluir);

    comun::escribir(&dir, "marca", "1");
    comun::escribir(&dir, "sub/marca", "2");
    comun::escribir(&dir, "cache/dentro.txt", "3");
    comun::escribir(&dir, "sub/cache/otra/dentro.txt", "4");
    assert_eq!(antes, comun::instantanea(&dir, &excluir));
    assert_ne!(
        antes,
        comun::instantanea(&dir, &[]),
        "sin excluir, lo nuevo tiene que verse"
    );

    assert!(comun::instantanea(&f.raiz.join("no-existe"), &[]).is_empty());
}

/// 4D-40 y 4D-41: `Fixture::en_target` nace bajo `CARGO_TARGET_TMPDIR`
/// vacia (salvo su gitconfig) y se borra al soltarla, con lo que haya dentro.
#[test]
fn la_fixture_en_target_nace_vacia_y_se_borra_al_soltarla() {
    let f = comun::Fixture::en_target("soporte-en-target");
    let raiz = f.raiz.clone();
    assert!(
        raiz.starts_with(std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("tc2-tests")),
        "{}",
        raiz.display()
    );
    let dentro: Vec<String> = std::fs::read_dir(&raiz)
        .expect("la carpeta existe")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(dentro, ["gitconfig"]);
    comun::escribir(&raiz, "sub/f.txt", "x");
    drop(f);
    assert!(!raiz.exists(), "{} sigue ahi", raiz.display());
}

/// A8-05: una operacion que el doble de `Plataforma` no espera hace
/// `panic!` con su nombre del contrato.
#[test]
#[should_panic(expected = "merge-pr")]
fn un_doble_vacio_no_admite_merge_pr() {
    use comun::plataforma::{Doble, Parcial};
    use tc2::plataforma::Plataforma;

    struct Vacio;
    impl Parcial for Vacio {}

    let _ = Doble(Vacio).merge_pr(1, "a");
}
