//! F3-6 (TASK-033): `tc2 start` con el binario real, como lo lanza el
//! agente (sin terminal: quien la toma sale de la cache de identidad).
//!
//! `origin` apunta a `ssh://git@github.com/o/r.git` (GitHub por el host, sin
//! clave `plataforma`) y el transporte ssh se sustituye con
//! `GIT_SSH_COMMAND`, que sirve el remoto bare de la fixture: `ls-remote
//! --get-url` aplica `insteadOf`, asi que el remoto no se puede redirigir por
//! configuracion sin cambiar el host que se detecta (como en
//! `tests/identidad.rs`). Sin terminal no se habla con la API.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::Path;
use std::process::Output;

use comun::{
    Fixture, a_la_vez, escribir, lanzar,
    remoto::{Preparar, editar, worktree},
    salida,
    tareas::bloque_estimacion,
    texto, valor,
};
use tc2::estado::{self};
use tc2::identidad::Cache;

const RAMA_ESTADO: &str = estado::RAMA;

/// `tc2 <args>` en `dir` con el remoto de la fixture.
fn tc2(f: &Fixture, dir: &Path, args: &[&str]) -> Output {
    lanzar(dir, f.entorno_ssh(), args)
}

/// Ramas `*/task-nnn-*` del clon.
fn ramas_del_id(f: &Fixture, dir: &Path, id: &str) -> String {
    f.crudo(
        dir,
        &[
            "branch",
            "--list",
            "--format=%(refname:short)",
            &format!("*/{}-*", id.to_lowercase()),
        ],
    )
}

/// `tc2 start <id>` con el contrato de salida: codigo y la unica linea.
fn start(f: &Fixture, dir: &Path, id: &str) -> (Option<i32>, String) {
    salida(&tc2(f, dir, &["start", id]))
}

/// C1: dos clones lanzan `start TASK-001` a la vez: uno sale `ok` y el otro
/// `rechazada motivo=tomada` con el login del ganador; en el remoto la lleva
/// el ganador y solo el tiene rama y worktree (el perdedor, ni commit de
/// estado local).
#[test]
fn c1_dos_clones_a_la_vez_solo_uno_la_toma() {
    let f = Fixture::nueva("toma-c1");
    let (bare, a, [b]) = f.equipo(
        &Preparar {
            altas: &[&["Primera"]],
            ..Default::default()
        },
        [(1002, "beto")],
    );
    let mut r = a_la_vez(vec![("ana", a), ("beto", b)], |(login, dir)| {
        let o = tc2(&f, &dir, &["start", "TASK-001"]);
        (
            login,
            dir,
            o.status.code(),
            texto(&o.stdout).trim_end().to_owned(),
        )
    });
    r.sort_by_key(|(_, _, codigo, _)| *codigo);
    let [(ganador, dir_g, c_g, out_g), (_, dir_p, c_p, out_p)] = r.as_slice() else {
        panic!("{r:?}");
    };
    assert_eq!(*c_g, Some(0), "{out_g}");
    assert!(out_g.starts_with("start ok id=TASK-001 "), "{out_g}");
    assert_eq!(*c_p, Some(3), "{out_p}");
    assert!(out_p.starts_with("start rechazada id=TASK-001 "), "{out_p}");
    assert_eq!(valor(out_p, "motivo"), Some("tomada"), "{out_p}");
    assert_eq!(valor(out_p, "asignado"), Some(*ganador), "{out_p}");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    let id = if *ganador == "ana" { 1001 } else { 1002 };
    assert!(
        md.contains(&format!(
            "\nasignado_a: {{id: {id}, login: \"{ganador}\"}}\n"
        )),
        "{md}"
    );
    let rama = "feature/task-001-primera";
    assert_eq!(ramas_del_id(&f, dir_g, "TASK-001").trim(), rama);
    assert!(worktree(dir_g, "TASK-001").is_dir());
    assert_eq!(ramas_del_id(&f, dir_p, "TASK-001").trim(), "");
    assert!(!worktree(dir_p, "TASK-001").exists());
    // El perdedor no tiene rama de estado local ni refs propias.
    let refs = f.crudo(
        dir_p,
        &[
            "for-each-ref",
            "refs/heads/taskcodetwo/",
            "refs/taskcodetwo/",
        ],
    );
    assert!(refs.trim().is_empty(), "{refs}");
}

/// C2: repetir `start` siendo el dueno sale 0 `sin-cambios` sin commit nuevo
/// en el estado remoto; sin worktree, o sin worktree ni rama local, recrea
/// solo lo que falta; una tarea `en-revision` suya se reanuda desde la rama
/// publicada sin reescribir el estado.
#[test]
fn c2_repetir_y_reanudar_siendo_el_dueno() {
    let f = Fixture::nueva("toma-c2");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Primera"]],
        ..Default::default()
    });
    let rama = "feature/task-001-primera";
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
    let punta = f.punta(&bare);
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(
        (c, out.as_str()),
        (
            Some(0),
            format!(
                "start sin-cambios id=TASK-001 rama={rama} worktree=.taskcodetwo/worktrees/TASK-001 asignado=ana"
            )
            .as_str()
        )
    );
    assert_eq!(f.punta(&bare), punta, "sin-cambios publico algo");
    // Sin el worktree (borrado a mano): solo el worktree.
    std::fs::remove_dir_all(worktree(&a, "TASK-001")).unwrap();
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "creado"), Some("worktree"), "{out}");
    assert!(worktree(&a, "TASK-001").join("README.md").is_file());
    // Sin worktree ni rama local (y sin rama en el remoto): las dos, desde
    // la base.
    std::fs::remove_dir_all(worktree(&a, "TASK-001")).unwrap();
    f.crudo(&a, &["worktree", "prune"]);
    f.crudo(&a, &["branch", "-D", rama]);
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "creado"), Some("rama,worktree"), "{out}");
    assert_eq!(f.punta(&bare), punta);
    // En revision, con la rama publicada y perdidos rama local y worktree:
    // se reanuda desde `origin/<rama>` sin tocar el estado.
    escribir(&worktree(&a, "TASK-001"), "hecho.txt", "hecho\n");
    let wt = worktree(&a, "TASK-001");
    f.crudo(&wt, &["add", "hecho.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "trabajo"]);
    f.git_ssh(&wt, &["push", "-q", "origin", rama]);
    let publicada = f.crudo(&a, &["rev-parse", rama]);
    editar(
        &f,
        &a,
        "TASK-001",
        "estado: \"en-curso\"",
        "estado: \"en-revision\"",
    );
    let punta = f.punta(&bare);
    std::fs::remove_dir_all(&wt).unwrap();
    f.crudo(&a, &["worktree", "prune"]);
    f.crudo(&a, &["branch", "-D", rama]);
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "creado"), Some("rama,worktree"), "{out}");
    assert_eq!(f.punta(&bare), punta, "en revision reescribio el estado");
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("estado: \"en-revision\"")
    );
    assert_eq!(f.crudo(&wt, &["rev-parse", "HEAD"]), publicada);
    assert!(wt.join("hecho.txt").is_file());
}

/// C3: con el remoto inaccesible sale 4 `sinred pendiente=no` y no cambia
/// nada: ni la rama de estado ni pendientes, ni rama ni worktree.
#[test]
fn c3_sin_red_no_deja_nada() {
    let f = Fixture::nueva("toma-c3");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Primera"]],
        ..Default::default()
    });
    // Con la rama de estado local, como tras cualquier escritura.
    f.git_ssh(
        &a,
        &[
            "branch",
            "--no-track",
            RAMA_ESTADO,
            &format!("origin/{RAMA_ESTADO}"),
        ],
    );
    let antes = f.huella(&bare, &a);
    let o = lanzar(&a, f.entorno_sin_red(), &["start", "TASK-001"]);
    let out = texto(&o.stdout);
    assert_eq!(o.status.code(), Some(4), "{out}");
    assert!(out.starts_with("start sinred id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "pendiente"), Some("no"), "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    let pendientes = f.crudo(&a, &["for-each-ref", "refs/taskcodetwo/"]);
    assert!(pendientes.trim().is_empty(), "{pendientes}");
    assert_eq!(ramas_del_id(&f, &a, "TASK-001").trim(), "");
    assert!(!worktree(&a, "TASK-001").exists());
}

/// C4: con una dependencia que no esta terminada (o esta descartada) sale 3
/// `motivo=dependencias-pendientes` con los IDs y nada escrito; terminada,
/// la toma sale.
#[test]
fn c4_dependencias_sin_terminar_no_dejan_empezar() {
    let f = Fixture::nueva("toma-c4");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[
            &["Base"],
            &["Otra base"],
            &[
                "Encima",
                "--dependencia",
                "TASK-001",
                "--dependencia",
                "TASK-002",
            ],
        ],
        ..Default::default()
    });
    editar(
        &f,
        &a,
        "TASK-002",
        "estado: \"planificada\"",
        "estado: \"terminada\"",
    );
    let antes = f.huella(&bare, &a);
    let (c, out) = start(&f, &a, "TASK-003");
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("dependencias-pendientes"));
    assert_eq!(valor(&out, "dependencias"), Some("TASK-001"));
    assert_eq!(f.huella(&bare, &a), antes);
    // Descartada tambien bloquea.
    editar(
        &f,
        &a,
        "TASK-001",
        "estado: \"planificada\"\nmotivo: null",
        "estado: \"descartada\"\nmotivo: \"no hace falta\"",
    );
    let antes = f.huella(&bare, &a);
    let (c, out) = start(&f, &a, "TASK-003");
    assert_eq!(
        (c, valor(&out, "dependencias")),
        (Some(3), Some("TASK-001"))
    );
    assert_eq!(f.huella(&bare, &a), antes);
    editar(
        &f,
        &a,
        "TASK-001",
        "estado: \"descartada\"",
        "estado: \"terminada\"",
    );
    let (c, out) = start(&f, &a, "TASK-003");
    assert_eq!(c, Some(0), "{out}");
}

/// C5: terminada, descartada, formato 1 o inexistente dan 3 con su motivo;
/// un ID mal formado, uso (2); nada escrito.
#[test]
fn c5_tareas_que_no_se_empiezan() {
    let f = Fixture::nueva("toma-c5");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Hecha"], &["Tirada"]],
        ..Default::default()
    });
    editar(
        &f,
        &a,
        "TASK-001",
        "estado: \"planificada\"",
        "estado: \"terminada\"",
    );
    editar(
        &f,
        &a,
        "TASK-002",
        "estado: \"planificada\"\nmotivo: null",
        "estado: \"descartada\"\nmotivo: \"no hace falta\"",
    );
    f.cambiar_estado(&a, "TASK-003/tarea.md", |_| {
        "---\nid: TASK-003\ntitulo: \"Vieja\"\ntipo: feature\nsprint: 0\netiquetas: []\n\
         complejidad: null\nmodelo_sugerido: sonnet\nestado: planificada\nplan_aprobado: false\n\
         rama: feature/task-003-vieja\nasignado_a: null\nagente_revisor: general-purpose\n\
         skills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\n\
         revision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\n\
         tokens_revision: null\ncreado: 2026-01-01\nactualizado: 2026-01-01\n\
         dependencias: []\n---\n"
            .to_owned()
    });
    let antes = f.huella(&bare, &a);
    for (id, motivo) in [
        ("TASK-001", "terminada"),
        ("TASK-002", "descartada"),
        ("TASK-003", "formato-1"),
        ("TASK-050", "no-existe"),
    ] {
        let (c, out) = start(&f, &a, id);
        assert_eq!(c, Some(3), "{out}");
        assert_eq!(valor(&out, "motivo"), Some(motivo), "{out}");
        assert_eq!(f.huella(&bare, &a), antes, "{id}");
    }
    let (_, out) = start(&f, &a, "TASK-003");
    assert_eq!(valor(&out, "arreglo"), Some("tc2%20actualizar"), "{out}");
    let o = tc2(&f, &a, &["start", "TASK-3"]);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(texto(&o.stdout), "start uso motivo=id-invalido\n");
    assert_eq!(f.huella(&bare, &a), antes);
}

/// TASK-151 (4D-01): una parte de un troceo (`TASK-001a`) se empieza como
/// cualquier tarea, con su rama `feature/task-001a-*`, y esa rama no ocupa
/// el ID de la `TASK-001`, que se empieza despues.
#[test]
fn start_de_una_tarea_troceada() {
    let f = Fixture::nueva("toma-troceo");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Primera", "--objetivo", "o", "--criterio", "uno"]],
        ..Default::default()
    });
    let parte = f
        .publicado(&bare, "TASK-001/tarea.md")
        .replace("TASK-001", "TASK-001a")
        .replace("task-001-", "task-001a-");
    f.cambiar_estado(&a, "TASK-001a/tarea.md", move |_| parte.clone());
    let (c, out) = start(&f, &a, "TASK-001a");
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(
        valor(&out, "worktree"),
        Some(".taskcodetwo/worktrees/TASK-001a")
    );
    assert_eq!(
        ramas_del_id(&f, &a, "TASK-001a").trim(),
        "feature/task-001a-primera"
    );
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(
        ramas_del_id(&f, &a, "TASK-001").trim(),
        "feature/task-001-primera"
    );
}

/// C6: si el ID ya tiene rama `*/task-nnn-*` en el remoto y no la lleva
/// nadie, 3 `motivo=ocupada` sin escribir nada.
#[test]
fn c6_rama_del_id_en_el_remoto_sin_dueno_es_ocupada() {
    let f = Fixture::nueva("toma-c6");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Primera"]],
        ..Default::default()
    });
    f.git_ssh(
        &a,
        &[
            "push",
            "-q",
            "origin",
            "develop:refs/heads/fix/task-001-a-mano",
        ],
    );
    let antes = f.huella(&bare, &a);
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("ocupada"), "{out}");
    assert_eq!(valor(&out, "ramas"), Some("fix/task-001-a-mano"), "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    assert!(!worktree(&a, "TASK-001").exists());
}

/// MENOR-1 de la ronda 1: con la carpeta del worktree ocupada por otra cosa,
/// 3 `motivo=carpeta-ocupada` antes de publicar la toma: sin `estado=`, la
/// tarea sigue sin asignar en el remoto y no hay rama.
#[test]
fn carpeta_del_worktree_ocupada_no_publica_la_toma() {
    let f = Fixture::nueva("toma-carpeta");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Primera"]],
        ..Default::default()
    });
    escribir(&worktree(&a, "TASK-001"), "basura.txt", "basura\n");
    let antes = f.huella(&bare, &a);
    let punta = f.punta(&bare);
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(3), "{out}");
    assert!(out.starts_with("start rechazada id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("carpeta-ocupada"), "{out}");
    assert_eq!(valor(&out, "estado"), None, "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    assert_eq!(f.punta(&bare), punta);
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(md.contains("\nasignado_a: null\n"), "{md}");
    assert!(md.contains("\nestado: \"planificada\"\n"), "{md}");
    assert_eq!(ramas_del_id(&f, &a, "TASK-001").trim(), "");
    assert!(worktree(&a, "TASK-001").join("basura.txt").is_file());
    // Libre la carpeta, la toma sale.
    std::fs::remove_dir_all(worktree(&a, "TASK-001")).unwrap();
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
}

/// M2 de la ronda 1 y TASK-234 (friccion 1): una `rama:` publicada que no
/// es de la tarea, en una tarea sin empezar (una parte troceada con la 0.23
/// hereda la de su madre), se cambia por la derivada de su id: `start` sale
/// `ok` con `rama-heredada=<la vieja>` y publica la nueva. En una tarea ya
/// empezada sigue dando 3 `motivo=rama-invalida` sin escribir nada.
#[test]
fn rama_ajena_se_hereda_sin_empezar_y_es_invalida_empezada() {
    let f = Fixture::nueva("toma-rama");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Primera"]],
        ..Default::default()
    });
    editar(
        &f,
        &a,
        "TASK-001",
        "rama: \"feature/task-001-primera\"",
        "rama: \"feature/task-002-de-otra\"",
    );
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(
        valor(&out, "rama-heredada"),
        Some("feature/task-002-de-otra"),
        "{out}"
    );
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(
        md.contains("\nrama: \"feature/task-001-primera\"\n"),
        "{md}"
    );
    assert_eq!(
        ramas_del_id(&f, &a, "TASK-001").trim(),
        "feature/task-001-primera"
    );
    assert!(worktree(&a, "TASK-001").is_dir());
    // Ya empezada, con una rama ajena: no se toca.
    editar(
        &f,
        &a,
        "TASK-001",
        "rama: \"feature/task-001-primera\"",
        "rama: \"feature/task-002-de-otra\"",
    );
    let antes = f.huella(&bare, &a);
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("rama-invalida"), "{out}");
    assert_eq!(valor(&out, "estado"), None, "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("\nrama: \"feature/task-002-de-otra\"\n")
    );
}

/// C7: tras `ok`, el `tarea.md` publicado cambia solo en estado, asignado,
/// actualizado y una fila de transicion; `ROADMAP.md` la pone en marcha; la
/// rama sale de la punta de `origin/develop` sin upstream; el worktree en
/// `.taskcodetwo/worktrees/TASK-001`; el principal, limpio.
#[test]
fn c7_lo_publicado_la_rama_y_el_worktree() {
    let f = Fixture::nueva("toma-c7");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Primera", "--objetivo", "o", "--criterio", "uno"]],
        ..Default::default()
    });
    let antes = f.publicado(&bare, "TASK-001/tarea.md");
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
    // La primera toma crea rama y worktree, pero no lo dice con `creado=`
    // (eso es de reanudar).
    assert!(valor(&out, "creado").is_none(), "{out}");
    let rama = "feature/task-001-primera";
    let despues = f.publicado(&bare, "TASK-001/tarea.md");
    let hoy = tc2::fecha::instante(tc2::fecha::ahora());
    let creado = antes
        .lines()
        .find_map(|l| l.strip_prefix("actualizado: "))
        .unwrap()
        .to_owned();
    let esperado = antes
        .replacen("estado: \"planificada\"", "estado: \"en-curso\"", 1)
        .replacen(
            "asignado_a: null",
            "asignado_a: {id: 1001, login: \"ana\"}",
            1,
        )
        .replacen(
            &format!("actualizado: {creado}"),
            &format!("actualizado: \"{}\"", &hoy[..10]),
            1,
        )
        // F3-13: la toma recalcula la estimacion (sin terminadas, sin-datos);
        // el resto, byte a byte.
        .replacen(&bloque_estimacion(&antes), &bloque_estimacion(&despues), 1);
    assert!(
        bloque_estimacion(&despues).contains("\n  nivel: \"sin-datos\"\n  n: 0\n"),
        "{despues}"
    );
    let fila = despues.lines().last().unwrap();
    assert_eq!(despues, format!("{esperado}{fila}\n"));
    assert!(fila.starts_with(&format!("| {}T", &hoy[..10])), "{fila}");
    assert!(
        fila.ends_with(&format!(" | start | manual | agente | {} |", tc2::VERSION)),
        "{fila}"
    );
    let roadmap = f.crudo(&bare, &["show", &format!("{RAMA_ESTADO}:ROADMAP.md")]);
    assert!(
        roadmap.contains("- **En marcha:** TASK-001 (en curso)\n"),
        "{roadmap}"
    );
    assert_eq!(
        f.crudo(&a, &["rev-parse", rama]),
        f.crudo(&a, &["rev-parse", "origin/develop"])
    );
    let upstream = f.crudo(
        &a,
        &[
            "for-each-ref",
            "--format=%(upstream)",
            &format!("refs/heads/{rama}"),
        ],
    );
    assert_eq!(upstream.trim(), "", "la rama tiene upstream");
    let wt = worktree(&a, "TASK-001");
    assert_eq!(
        f.crudo(&wt, &["rev-parse", "--abbrev-ref", "HEAD"]).trim(),
        rama
    );
    assert_eq!(
        valor(&out, "worktree"),
        Some(".taskcodetwo/worktrees/TASK-001")
    );
    assert_eq!(f.crudo(&a, &["status", "--porcelain"]), "");
    assert_eq!(f.crudo(&wt, &["status", "--porcelain"]), "");
}

/// C8: sin terminal y sin cache de identidad que valga (no hay, o caducada)
/// sale 3 `motivo=identidad` y nada escrito.
#[test]
fn c8_sin_identidad_no_se_toma() {
    let f = Fixture::nueva("toma-c8");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Primera"]],
        ..Default::default()
    });
    let cache = Cache::en(&a.join(".git"));
    std::fs::remove_file(cache.ruta()).unwrap();
    let antes = f.huella(&bare, &a);
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("identidad"), "{out}");
    assert_eq!(valor(&out, "cache"), Some("falta"), "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    let o = tc2(&f, &a, &["start", "TASK-001"]);
    assert!(
        texto(&o.stderr).contains("tc2 identidad"),
        "{}",
        texto(&o.stderr)
    );
    // Caducada: igual.
    let vieja = comun::remoto::cuenta(1001, "ana");
    cache
        .guardar(
            &vieja,
            tc2::fecha::ahora() - tc2::identidad::TTL_SEGUNDOS - 10,
        )
        .unwrap();
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(
        (c, valor(&out, "cache")),
        (Some(3), Some("caducada")),
        "{out}"
    );
    assert_eq!(f.huella(&bare, &a), antes);
}

/// C9: lanzado desde el worktree de otra tarea escribe el estado en el
/// principal y crea el worktree junto al principal; con `--json`, una linea
/// de JSON con las mismas claves.
#[test]
fn c9_desde_un_worktree_de_tarea_y_en_json() {
    let f = Fixture::nueva("toma-c9");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Primera"], &["Segunda"]],
        ..Default::default()
    });
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
    let wt1 = worktree(&a, "TASK-001");
    let o = tc2(&f, &wt1, &["start", "--json", "TASK-002"]);
    let out = texto(&o.stdout);
    assert_eq!(o.status.code(), Some(0), "{out} {}", texto(&o.stderr));
    assert_eq!(out.lines().count(), 1, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["comando"], "start");
    assert_eq!(v["resultado"], "ok");
    assert_eq!(v["codigo"], 0);
    let claves = &v["claves"];
    assert_eq!(claves["id"], "TASK-002");
    assert_eq!(claves["rama"], "feature/task-002-segunda");
    assert_eq!(claves["worktree"], ".taskcodetwo/worktrees/TASK-002");
    assert_eq!(claves["asignado"], "ana");
    assert!(
        f.publicado(&bare, "TASK-002/tarea.md")
            .contains("estado: \"en-curso\"")
    );
    assert!(worktree(&a, "TASK-002").is_dir());
    assert!(!worktree(&wt1, "TASK-002").exists());
    assert!(!wt1.join("tareas").exists());
    assert_eq!(f.crudo(&wt1, &["status", "--porcelain"]), "");
    assert_eq!(f.crudo(&a, &["status", "--porcelain"]), "");
    // Un rechazo en JSON tambien es una linea, con el motivo.
    let o = tc2(&f, &wt1, &["start", "--json", "TASK-050"]);
    let out = texto(&o.stdout);
    assert_eq!(
        (o.status.code(), out.lines().count()),
        (Some(3), 1),
        "{out}"
    );
    assert!(out.contains("\"motivo\":\"no-existe\""), "{out}");
}

/// D4 de TASK-033: un `hotfix` sale del ultimo tag de `origin/main` (o de su
/// punta sin tags) y un `release` no se empieza con `start`.
#[test]
fn d4_hotfix_desde_el_ultimo_tag_y_release_rechazada() {
    let f = Fixture::nueva("toma-d4");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[
            &["Parche", "--tipo", "hotfix"],
            &["Version", "--tipo", "release"],
            &["Sin tags", "--tipo", "hotfix"],
        ],
        ..Default::default()
    });
    // Sin tags: la punta de origin/main.
    let (c, out) = start(&f, &a, "TASK-003");
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(
        f.crudo(&a, &["rev-parse", "hotfix/task-003-sin-tags"]),
        f.crudo(&a, &["rev-parse", "origin/main"])
    );
    // Con tags en main y main por delante: el ultimo tag por version.
    let prep = f.raiz.join("clon");
    f.crudo(&prep, &["checkout", "-q", "main"]);
    f.crudo(&prep, &["tag", "-a", "v0.9.0", "-m", "v0.9.0"]);
    f.crudo(&prep, &["commit", "-q", "--allow-empty", "-m", "uno"]);
    f.crudo(&prep, &["tag", "-a", "v0.10.0", "-m", "v0.10.0"]);
    f.crudo(&prep, &["commit", "-q", "--allow-empty", "-m", "dos"]);
    f.crudo(&prep, &["push", "-q", "--follow-tags", "origin", "main"]);
    // Un tag mas nuevo en una rama que no esta fusionada en main no cuenta
    // (I1 de la ronda 1): gana el ultimo tag contenido en origin/main.
    f.crudo(&prep, &["checkout", "-q", "-b", "sin-fusionar"]);
    f.crudo(&prep, &["commit", "-q", "--allow-empty", "-m", "fuera"]);
    f.crudo(&prep, &["tag", "-a", "v1.0.0", "-m", "v1.0.0"]);
    f.crudo(&prep, &["push", "-q", "origin", "sin-fusionar", "v1.0.0"]);
    f.crudo(&prep, &["checkout", "-q", "main"]);
    let (c, out) = start(&f, &a, "TASK-001");
    assert_eq!(c, Some(0), "{out}");
    // El tag de fuera llego al clon: si no, la prueba no distinguiria nada.
    assert_ne!(
        f.crudo(&a, &["rev-parse", "v1.0.0^{commit}"]),
        f.crudo(&a, &["rev-parse", "v0.10.0^{commit}"])
    );
    assert_eq!(
        f.crudo(&a, &["rev-parse", "hotfix/task-001-parche"]),
        f.crudo(&a, &["rev-parse", "v0.10.0^{commit}"])
    );
    let antes = f.huella(&bare, &a);
    let (c, out) = start(&f, &a, "TASK-002");
    assert_eq!(
        (c, valor(&out, "motivo")),
        (Some(3), Some("tipo-release")),
        "{out}"
    );
    assert_eq!(f.huella(&bare, &a), antes);
}
