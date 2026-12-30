//! F3-10 (TASK-081): `tc2 liberar` y `tc2 reasignar` con el binario real,
//! como los lanza el agente (sin terminal: quien los lanza sale de la cache
//! de identidad), y con la biblioteca cuando hace falta una persona en un
//! terminal (`Quien::Persona`, que el binario solo da con un token real).
//!
//! Como en `tests/ciclo.rs`: `origin` apunta a `ssh://git@github.com/o/r.git`
//! y el transporte ssh se sustituye con `GIT_SSH_COMMAND`, que sirve el
//! remoto bare de la fixture; sin red, un «ssh» que responde «Connection
//! refused».

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::Path;

use comun::{
    Fixture, escribir, lanzar,
    remoto::{Preparar, como_persona, con_fila, cuenta, editar, worktree},
    salida, texto, valor,
};
use tc2::ciclo::dejar_en;
use tc2::estado::{self};

const RAMA_ESTADO: &str = estado::RAMA;

/// `tc2 <args>` en `dir` con el remoto: (codigo, la unica linea de stdout).
fn tc2(f: &Fixture, dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    salida(&lanzar(dir, f.entorno_ssh(), args))
}

/// Un commit en el worktree de la tarea y su rama publicada; con `fecha`,
/// la del commit (autor y committer).
fn trabajar(f: &Fixture, dir: &Path, id: &str, rama: &str, fecha: Option<&str>) -> String {
    let wt = worktree(dir, id);
    let n = std::fs::read_dir(&wt).unwrap().count();
    escribir(&wt, &format!("trabajo-{n}.txt"), "hecho\n");
    f.git_ssh(&wt, &["add", "."]);
    let env: Vec<(&str, &str)> = fecha
        .map(|d| vec![("GIT_COMMITTER_DATE", d), ("GIT_AUTHOR_DATE", d)])
        .unwrap_or_default();
    f.git_ssh_con(&wt, &["commit", "-q", "-m", "trabajo"], &env);
    f.git_ssh(&wt, &["push", "-q", "origin", rama]);
    f.git_ssh(&wt, &["rev-parse", "HEAD"]).trim().to_owned()
}

/// Envejece a 2020-01-01 la fecha de cada fila de `## Transiciones` del
/// `tarea.md` publicado de `id` (por la transaccion, como otra fase).
fn envejecer(f: &Fixture, dir: &Path, id: &str) {
    let ruta = format!("{id}/tarea.md");
    f.cambiar_estado(dir, &ruta, |t| {
        t.unwrap_or_default()
            .split_inclusive('\n')
            .map(|l| match l.strip_prefix("| 20") {
                Some(resto) if resto.get(18..20) == Some(" |") => {
                    format!("| 2020-01-01T00:00:00Z{}", &resto[18..])
                }
                _ => l.to_owned(),
            })
            .collect()
    });
    assert!(
        f.publicado(&f.raiz.join("remoto.git"), &ruta)
            .contains("| 2020-01-01T00:00:00Z | start |"),
        "no se envejecio"
    );
}

/// C1 y C2: el dueno libera su tarea en curso (publicada): `planificada`,
/// `asignado_a: null` y la fila, con rama, `plan_aprobado` y el resto byte a
/// byte; el ROADMAP en el mismo commit; `asignado-anterior=ana`; las ramas
/// local y remota, en el mismo commit. Otra persona hace `start` en otro
/// clon y sigue en esa rama con los commits de la primera.
#[test]
fn c1_c2_el_dueno_libera_y_otra_persona_la_retoma() {
    let f = Fixture::nueva("liberar-c1");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let rama = "feature/task-001-uno";
    let de_ana = trabajar(&f, &a, "TASK-001", rama, None);
    let antes = f.publicado(&bare, "TASK-001/tarea.md");
    let (c, out) = tc2(&f, &a, &["liberar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("liberar ok id=TASK-001 commit="), "{out}");
    assert_eq!(valor(&out, "asignado-anterior"), Some("ana"), "{out}");
    assert_eq!(valor(&out, "worktree"), Some("quitado"), "{out}");
    let despues = f.publicado(&bare, "TASK-001/tarea.md");
    let esperado = con_fila(
        &antes
            .replacen("estado: \"en-curso\"", "estado: \"planificada\"", 1)
            .replacen(
                "asignado_a: {id: 1001, login: \"ana\"}",
                "asignado_a: null",
                1,
            ),
        &despues,
        "liberar",
        "agente",
    );
    assert_eq!(despues, esperado);
    assert!(
        despues.contains(&format!("\nrama: \"{rama}\"\n")),
        "{despues}"
    );
    let cambiados = f.crudo(&bare, &["show", "--name-only", "--format=", RAMA_ESTADO]);
    let mut cambiados: Vec<&str> = cambiados.lines().collect();
    cambiados.sort_unstable();
    assert_eq!(cambiados, ["ROADMAP.md", "TASK-001/tarea.md"]);
    let local = f.crudo(&a, &["rev-parse", &format!("refs/heads/{rama}")]);
    let remota = f.crudo(&bare, &["rev-parse", &format!("refs/heads/{rama}")]);
    assert_eq!(
        (local.trim(), remota.trim()),
        (de_ana.as_str(), de_ana.as_str())
    );
    // C2: beto la empieza en su clon y sigue en la misma rama.
    let b = f.clon_de(&bare, "b", 1002, "beto");
    let (c, out) = tc2(&f, &b, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("start ok id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "asignado"), Some("beto"), "{out}");
    let suya = f.crudo(&b, &["rev-parse", &format!("refs/heads/{rama}")]);
    assert_eq!(suya.trim(), de_ana);
    f.crudo(&b, &["merge-base", "--is-ancestor", &de_ana, rama]);
    let wt = worktree(&b, "TASK-001");
    assert_eq!(f.git_ssh(&wt, &["rev-parse", "HEAD"]).trim(), de_ana);
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("\nasignado_a: {id: 1002, login: \"beto\"}\n")
    );
}

/// Paso 7 del plan: aceptar la rama propia no debilita `ocupada`; con la
/// propia y otra `*/task-001-*` ajena, `start` sigue dando 3 `ocupada` y
/// solo nombra la ajena.
#[test]
fn la_rama_propia_no_debilita_ocupada() {
    let f = Fixture::nueva("liberar-ocupada");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    trabajar(&f, &a, "TASK-001", "feature/task-001-uno", None);
    let (c, out) = tc2(&f, &a, &["liberar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    f.git_ssh(
        &a,
        &[
            "push",
            "-q",
            "origin",
            "develop:refs/heads/fix/task-001-a-mano",
        ],
    );
    let b = f.clon_de(&bare, "b", 1002, "beto");
    let antes = f.huella(&bare, &b);
    let (c, out) = tc2(&f, &b, &["start", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("ocupada"), "{out}");
    assert_eq!(valor(&out, "ramas"), Some("fix/task-001-a-mano"), "{out}");
    assert_eq!(f.huella(&bare, &b), antes);
}

/// C3: ana en su terminal (reasignar solo lo lanza una persona, TASK-286)
/// reasigna a beto (escrito con mayusculas): cambia solo `asignado_a` al
/// objeto de la lista y anade la fila `persona`, sin cambiar el estado; beto
/// hace `start` y obtiene la rama existente sin perder commits.
#[test]
fn c3_reasignar_y_el_nuevo_sigue_en_la_rama() {
    let f = Fixture::nueva("liberar-c3");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let rama = "feature/task-001-uno";
    let de_ana = trabajar(&f, &a, "TASK-001", rama, None);
    let antes = f.publicado(&bare, "TASK-001/tarea.md");
    let out = como_persona(&a, f.entorno_ssh(), cuenta(1001, "ana"), |e| {
        dejar_en(e, "TASK-001", Some("BETO"))
    });
    assert!(out.starts_with("reasignar ok id=TASK-001 commit="), "{out}");
    assert_eq!(valor(&out, "asignado-anterior"), Some("ana"), "{out}");
    assert_eq!(valor(&out, "asignado"), Some("beto"), "{out}");
    let despues = f.publicado(&bare, "TASK-001/tarea.md");
    let esperado = con_fila(
        &antes.replacen(
            "asignado_a: {id: 1001, login: \"ana\"}",
            "asignado_a: {id: 1002, login: \"beto\"}",
            1,
        ),
        &despues,
        "reasignar",
        "persona",
    );
    assert_eq!(despues, esperado);
    assert!(despues.contains("\nestado: \"en-curso\"\n"));
    let b = f.clon_de(&bare, "b", 1002, "beto");
    let (c, out) = tc2(&f, &b, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(
        f.crudo(&b, &["rev-parse", &format!("refs/heads/{rama}")])
            .trim(),
        de_ana
    );
    assert!(worktree(&b, "TASK-001").is_dir());
}

/// C4: un login que no esta en la lista, mal escrito o un bot da 3
/// `fuera-de-lista` sin commit en la rama de estado.
#[test]
fn c4_fuera_de_lista_sin_commit() {
    let f = Fixture::nueva("liberar-c4");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let p = f.punta(&bare);
    for login in ["carla", "bet0", "dependabot[bot]"] {
        let (c, out) = tc2(&f, &a, &["reasignar", "TASK-001", login]);
        assert_eq!(c, Some(3), "{out}");
        assert!(out.starts_with("reasignar rechazada id=TASK-001 "), "{out}");
        assert_eq!(valor(&out, "motivo"), Some("fuera-de-lista"), "{out}");
        assert_eq!(f.punta(&bare), p, "{login}");
    }
}

/// C5, C6 y C10: la tarea de beto con actividad reciente no la libera ni
/// la reasigna nadie mas (3 `activa dias=0 umbral=3`, el umbral de la
/// configuracion), tampoco con las filas viejas si su rama tiene un commit
/// reciente; con filas y rama envejecidas, el agente de ana sigue sin poder
/// (`requiere-persona`) y ana en un terminal si. En el clon de beto, `status`
/// avisa `ya-no-tuyas=` con quien la lleva ahora.
#[test]
fn c5_c6_c10_tarea_de_otra_persona_por_actividad() {
    let f = Fixture::nueva("liberar-c5");
    let (bare, a) = f.preparar(&Preparar {
        config: Some("---\nformato: 2\ndias_sin_actividad: 3\n"),
        altas: &[&["Uno"], &["Dos"]],
        ..Default::default()
    });
    let b = f.clon_de(&bare, "b", 1002, "beto");
    for (id, rama) in [
        ("TASK-001", "feature/task-001-uno"),
        ("TASK-002", "feature/task-002-dos"),
    ] {
        // F3-11 y TASK-128: las dos son de beto, asi que el `start` de
        // TASK-002 no avisa de TASK-001 (ya publicada) ni saca la `nota:`:
        // nadie se avisa contra si mismo. stderr vacio en los dos.
        let o = lanzar(&b, f.entorno_ssh(), &["start", id]);
        let out = texto(&o.stdout);
        assert_eq!(o.status.code(), Some(0), "{out}");
        assert_eq!(out.lines().count(), 1, "{out}");
        assert!(out.starts_with(&format!("start ok id={id} ")), "{out}");
        assert!(
            !out.contains(" solape") && !out.contains(" en-curso-modulos="),
            "{out}"
        );
        let err = texto(&o.stderr);
        assert!(err.is_empty(), "stderr en un exito: {err}");
        trabajar(&f, &b, id, rama, None);
    }
    // La orden trae antes de decidir: lo que traiga no es una escritura.
    f.git_ssh(&a, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &a);
    for args in [
        vec!["liberar", "TASK-001"],
        vec!["reasignar", "TASK-001", "ana"],
    ] {
        let (c, out) = tc2(&f, &a, &args);
        assert_eq!(c, Some(3), "{out}");
        assert_eq!(valor(&out, "motivo"), Some("activa"), "{out}");
        assert_eq!(valor(&out, "dias"), Some("0"), "{out}");
        assert_eq!(valor(&out, "umbral"), Some("3"), "{out}");
        assert_eq!(valor(&out, "asignado"), Some("beto"), "{out}");
        assert_eq!(f.huella(&bare, &a), antes, "{args:?}");
    }
    // Filas viejas, rama con un commit reciente: sigue activa.
    for id in ["TASK-001", "TASK-002"] {
        envejecer(&f, &a, id);
    }
    let out = como_persona(&a, f.entorno_ssh(), cuenta(1001, "ana"), |e| {
        dejar_en(e, "TASK-001", None)
    });
    assert_eq!(valor(&out, "motivo"), Some("activa"), "{out}");
    // La rama tambien envejecida: el agente no puede, ana en persona si.
    let viejo = Some("2020-01-02T00:00:00Z");
    trabajar(&f, &b, "TASK-001", "feature/task-001-uno", viejo);
    trabajar(&f, &b, "TASK-002", "feature/task-002-dos", viejo);
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &a, &["liberar", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("requiere-persona"), "{out}");
    assert_eq!(valor(&out, "asignado"), Some("beto"), "{out}");
    assert_eq!(f.punta(&bare), p);
    let out = como_persona(&a, f.entorno_ssh(), cuenta(1001, "ana"), |e| {
        dejar_en(e, "TASK-001", Some("ana"))
    });
    assert!(out.starts_with("reasignar ok id=TASK-001 commit="), "{out}");
    assert_eq!(valor(&out, "asignado-anterior"), Some("beto"), "{out}");
    assert_eq!(valor(&out, "asignado"), Some("ana"), "{out}");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(md.ends_with(&format!(
        " | reasignar | manual | persona | {} |\n",
        tc2::VERSION
    )));
    let out = como_persona(&a, f.entorno_ssh(), cuenta(1001, "ana"), |e| {
        dejar_en(e, "TASK-002", None)
    });
    assert!(out.starts_with("liberar ok id=TASK-002 commit="), "{out}");
    assert_eq!(valor(&out, "asignado-anterior"), Some("beto"), "{out}");
    assert!(
        f.publicado(&bare, "TASK-002/tarea.md")
            .contains("\nestado: \"planificada\"\n")
    );
    // C10: beto conserva sus worktrees; `status` le avisa con codigo 0.
    let o = lanzar(&b, f.entorno_ssh(), &["status", "--json"]);
    assert_eq!(o.status.code(), Some(0));
    let v: serde_json::Value = serde_json::from_str(&texto(&o.stdout)).unwrap();
    assert_eq!(
        v["claves"]["ya-no-tuyas"],
        serde_json::json!(["TASK-001", "TASK-002"])
    );
    // TASK-231: con codigo 0 los avisos van en `avisos_persona`.
    let err = comun::avisos_persona(&texto(&o.stdout), &texto(&o.stderr));
    assert!(
        err.contains("aviso: TASK-001 ya no es tuya: la lleva @ana;")
            && err.contains("aviso: TASK-002 ya no es tuya: esta libre"),
        "{err}"
    );
    assert!(worktree(&b, "TASK-001").is_dir());
    // En el clon de ana no hay aviso: no tiene esos worktrees.
    let o = lanzar(&a, f.entorno_ssh(), &["status", "--json"]);
    assert!(
        !texto(&o.stdout).contains("ya-no-tuyas"),
        "{}",
        texto(&o.stdout)
    );
}

/// TASK-286, criterios 1 y 3 (N20 del ADR F11-2): sin terminal, el agente
/// no reasigna ni su propia tarea ni una libre (3 `requiere-persona`, sin
/// `asignado=` y sin escribir nada); su propia tarea si la libera (0,
/// `asignado-anterior=ana`, fila `liberar` del agente).
#[test]
fn n20_el_agente_no_reasigna_la_propia_y_si_la_libera() {
    let f = Fixture::nueva("liberar-n20");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    trabajar(&f, &a, "TASK-001", "feature/task-001-uno", None);
    // La orden trae antes de decidir: lo que traiga no es una escritura.
    f.git_ssh(&a, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &a);
    for id in ["TASK-001", "TASK-002"] {
        let (c, out) = tc2(&f, &a, &["reasignar", id, "beto"]);
        assert_eq!(c, Some(3), "{out}");
        assert!(
            out.starts_with(&format!("reasignar rechazada id={id} ")),
            "{out}"
        );
        assert_eq!(valor(&out, "motivo"), Some("requiere-persona"), "{out}");
        assert_eq!(valor(&out, "asignado"), None, "{out}");
        assert_eq!(f.huella(&bare, &a), antes, "{id}");
    }
    let (c, out) = tc2(&f, &a, &["liberar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("liberar ok id=TASK-001 commit="), "{out}");
    assert_eq!(valor(&out, "asignado-anterior"), Some("ana"), "{out}");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(
        md.ends_with(&format!(
            " | liberar | manual | agente | {} |\n",
            tc2::VERSION
        )),
        "{md}"
    );
    assert!(md.contains("\nasignado_a: null\n"), "{md}");
}

/// C7: sin red `liberar` y `reasignar` dan 4 `sinred pendiente=no` sin
/// commit ni ref pendiente.
#[test]
fn c7_sin_red_no_deja_nada() {
    let f = Fixture::nueva("liberar-c7");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let antes = f.huella(&bare, &a);
    for args in [
        vec!["liberar", "TASK-001"],
        vec!["reasignar", "TASK-001", "beto"],
    ] {
        let (c, out) = salida(&lanzar(&a, f.entorno_sin_red(), &args));
        assert_eq!(c, Some(4), "{out}");
        assert!(
            out.starts_with(&format!("{} sinred id=TASK-001", args[0])),
            "{out}"
        );
        assert_eq!(valor(&out, "pendiente"), Some("no"), "{out}");
        assert_eq!(f.huella(&bare, &a), antes, "{args:?}");
        assert!(
            f.crudo(&a, &["for-each-ref", estado::REFS_PENDIENTES])
                .trim()
                .is_empty()
        );
    }
}

/// C8: con cambios sin guardar o commits sin publicar en el worktree, 3
/// `sin-publicar` antes de la transaccion con el estado intacto; publicado
/// y limpio, `worktree=quitado` y la rama sigue.
#[test]
fn c8_trabajo_sin_publicar_no_se_suelta() {
    let f = Fixture::nueva("liberar-c8");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let rama = "feature/task-001-uno";
    let wt = worktree(&a, "TASK-001");
    escribir(&wt, "a-medias.txt", "sin guardar\n");
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &a, &["liberar", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("sin-publicar"), "{out}");
    assert_eq!(
        valor(&out, "worktree-motivo"),
        Some("cambios-sin-guardar"),
        "{out}"
    );
    assert_eq!(f.punta(&bare), p);
    f.git_ssh(&wt, &["add", "a-medias.txt"]);
    f.git_ssh(&wt, &["commit", "-q", "-m", "local"]);
    // Reasignar solo lo lanza una persona (TASK-286).
    let out = como_persona(&a, f.entorno_ssh(), cuenta(1001, "ana"), |e| {
        dejar_en(e, "TASK-001", Some("beto"))
    });
    assert!(out.starts_with("reasignar rechazada id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("sin-publicar"), "{out}");
    assert_eq!(
        valor(&out, "worktree-motivo"),
        Some("sin-publicar"),
        "{out}"
    );
    assert_eq!(f.punta(&bare), p);
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("\nestado: \"en-curso\"\n")
    );
    f.git_ssh(&wt, &["push", "-q", "origin", rama]);
    let (c, out) = tc2(&f, &a, &["liberar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "worktree"), Some("quitado"), "{out}");
    assert!(!wt.exists());
    f.crudo(
        &a,
        &["rev-parse", "--verify", &format!("refs/heads/{rama}")],
    );
    f.crudo(
        &bare,
        &["rev-parse", "--verify", &format!("refs/heads/{rama}")],
    );
}

/// C11: liberar una terminada, descartada o en revision da su rechazo por
/// estado; repetir sobre una ya libre, `sin-cambios` sin commit.
#[test]
fn c11_rechazos_por_estado_y_repetir() {
    let f = Fixture::nueva("liberar-c11");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"], &["Tres"], &["Cuatro"]],
        ..Default::default()
    });
    // Antes de `editar`, que publica sin regenerar el ROADMAP (la siguiente
    // transaccion lo regeneraria y no seria `sin-cambios`).
    let p = f.punta(&bare);
    for _ in 0..2 {
        let (c, out) = tc2(&f, &a, &["liberar", "TASK-004"]);
        assert_eq!(c, Some(0), "{out}");
        assert!(out.starts_with("liberar sin-cambios id=TASK-004"), "{out}");
        assert_eq!(valor(&out, "asignado-anterior"), None, "{out}");
    }
    assert_eq!(f.punta(&bare), p);
    editar(
        &f,
        &a,
        "TASK-001",
        "estado: \"planificada\"",
        "estado: \"terminada\"",
    );
    let (c, out) = tc2(&f, &a, &["descartar", "TASK-002", "no"]);
    assert_eq!(c, Some(0), "{out}");
    let (c, out) = tc2(&f, &a, &["start", "TASK-003"]);
    assert_eq!(c, Some(0), "{out}");
    editar(
        &f,
        &a,
        "TASK-003",
        "estado: \"en-curso\"",
        "estado: \"en-revision\"",
    );
    let p = f.punta(&bare);
    for (id, motivo) in [
        ("TASK-001", "terminada"),
        ("TASK-002", "descartada"),
        ("TASK-003", "estado-no-valido"),
    ] {
        let (c, out) = tc2(&f, &a, &["liberar", id]);
        assert_eq!((c, valor(&out, "motivo")), (Some(3), Some(motivo)), "{out}");
    }
    assert_eq!(f.punta(&bare), p);
}

/// C12: un `asignado_a` heredado de la 0.16 se reasigna (lo decide una
/// persona, sin esperar N dias) y queda como objeto `{id, login}`; el
/// agente da `requiere-persona`.
#[test]
fn c12_heredado_queda_como_objeto() {
    let f = Fixture::nueva("liberar-c12");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    editar(
        &f,
        &a,
        "TASK-001",
        "asignado_a: null",
        "asignado_a: \"ana@x.com\"",
    );
    let (c, out) = tc2(&f, &a, &["reasignar", "TASK-001", "beto"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("requiere-persona"), "{out}");
    let antes = f.publicado(&bare, "TASK-001/tarea.md");
    let out = como_persona(&a, f.entorno_ssh(), cuenta(1002, "beto"), |e| {
        dejar_en(e, "TASK-001", Some("beto"))
    });
    assert!(out.starts_with("reasignar ok id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "asignado-anterior"), Some("ana@x.com"), "{out}");
    let despues = f.publicado(&bare, "TASK-001/tarea.md");
    let esperado = con_fila(
        &antes.replacen(
            "asignado_a: \"ana@x.com\"",
            "asignado_a: {id: 1002, login: \"beto\"}",
            1,
        ),
        &despues,
        "reasignar",
        "persona",
    );
    assert_eq!(despues, esperado);
}

/// Uso y `--json`: sin ID, ID mal formado, sin login o con argumentos de
/// mas es 2 sin tocar nada; `--json` da el mismo contenido en una linea.
#[test]
fn uso_y_json() {
    let f = Fixture::nueva("liberar-uso");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let antes = f.huella(&bare, &a);
    for (args, linea) in [
        (vec!["liberar"], "liberar uso motivo=sin-id"),
        (vec!["liberar", "TASK-1"], "liberar uso motivo=id-invalido"),
        (
            vec!["liberar", "TASK-001", "x"],
            "liberar uso motivo=argumentos-de-mas",
        ),
        (vec!["reasignar"], "reasignar uso motivo=sin-id"),
        (
            vec!["reasignar", "TASK-001"],
            "reasignar uso motivo=sin-login",
        ),
        (
            vec!["reasignar", "TASK-01", "beto"],
            "reasignar uso motivo=id-invalido",
        ),
        (
            vec!["reasignar", "TASK-001", "beto", "x"],
            "reasignar uso motivo=argumentos-de-mas",
        ),
    ] {
        let (c, out) = tc2(&f, &a, &args);
        assert_eq!((c, out.as_str()), (Some(2), linea));
    }
    assert_eq!(f.huella(&bare, &a), antes);
    // El agente no reasigna (TASK-286): el rechazo, tambien en `--json`. La
    // orden trae antes de decidir: lo que traiga no es una escritura.
    f.git_ssh(&a, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &a);
    let (c, out) = tc2(&f, &a, &["reasignar", "--json", "TASK-001", "beto"]);
    assert_eq!(c, Some(3), "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["comando"], "reasignar");
    assert_eq!(v["claves"]["id"], "TASK-001");
    assert_eq!(v["claves"]["motivo"], "requiere-persona");
    assert_eq!(f.huella(&bare, &a), antes);
}

/// TASK-234, criterio 1 (integracion): `replanificar` rechaza sin escribir
/// nada con cambios sin guardar (`cambios-sin-guardar`) o con un commit sin
/// publicar (`sin-publicar`); con el worktree limpio y publicado, `ok` con
/// `arreglo=tc2 plan TASK-001`: `en-diseno`, `plan_aprobado: false`, rama y
/// worktree intactos, y repetirlo da `sin-cambios`.
#[test]
fn replanificar_rechaza_lo_que_se_perderia_y_devuelve_al_plan() {
    let f = Fixture::nueva("replanificar");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let rama = "feature/task-001-uno";
    let wt = worktree(&a, "TASK-001");
    let punta = f.punta(&bare);
    // Un fichero sin commit.
    escribir(&wt, "a-medias.txt", "a medias\n");
    let (c, out) = tc2(&f, &a, &["replanificar", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.starts_with("replanificar rechazada id=TASK-001 "),
        "{out}"
    );
    assert_eq!(valor(&out, "motivo"), Some("cambios-sin-guardar"), "{out}");
    assert_eq!(f.punta(&bare), punta);
    // Un commit sin publicar.
    f.git_ssh(&wt, &["add", "."]);
    f.git_ssh(&wt, &["commit", "-q", "-m", "local"]);
    let (c, out) = tc2(&f, &a, &["replanificar", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("sin-publicar"), "{out}");
    assert_eq!(f.punta(&bare), punta);
    // Publicado: se devuelve al plan.
    f.git_ssh(&wt, &["push", "-q", "origin", rama]);
    let antes = f.publicado(&bare, "TASK-001/tarea.md");
    let (c, out) = tc2(&f, &a, &["replanificar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(
        out.starts_with("replanificar ok id=TASK-001 commit="),
        "{out}"
    );
    assert!(out.contains("arreglo=tc2%20plan%20TASK-001"), "{out}");
    let despues = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(despues.contains("\nestado: \"en-diseno\"\n"), "{despues}");
    assert!(despues.contains("\nplan_aprobado: false\n"), "{despues}");
    assert!(
        despues.contains(&format!("\nrama: \"{rama}\"\n")),
        "{despues}"
    );
    assert!(antes.contains("\nestado: \"en-curso\"\n"), "{antes}");
    assert!(wt.is_dir());
    let (c, out) = tc2(&f, &a, &["replanificar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(
        out.starts_with("replanificar sin-cambios id=TASK-001"),
        "{out}"
    );
}

// --- TASK-291: `liberar` y `reasignar` con `--confirmar so` ---

/// El agente como `quien` del entorno: el camino confirmado no lo usa.
fn agente() -> Result<tc2::identidad::Quien, tc2::contrato::Informe> {
    Ok(tc2::identidad::Quien::Agente(cuenta(1001, "ana")))
}

/// `liberar` (sin `destino`) o `reasignar` a `destino` de TASK-001 en `a`
/// por el camino confirmado con `c`.
fn dejar_confirmado(
    f: &Fixture,
    a: &Path,
    destino: Option<&str>,
    c: &tc2::presencia::Confirmacion<'_>,
) -> String {
    comun::remoto::con_quien(a, f.entorno_ssh(), &agente, tc2::fecha::ahora(), |e| {
        tc2::ciclo::dejar_en_con(e, "TASK-001", destino, Some(c))
    })
}

/// Criterio 1 de TASK-291: con cada veredicto que no concede, `liberar` y
/// `reasignar --confirmar so` salen con su linea entera y su motivo, sin
/// escribir (huella intacta tras el `fetch` previo), con un solo desafio de
/// su verbo y sin token ni resolver.
#[test]
fn t291_liberar_y_reasignar_sin_firma_no_escriben() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, no_conceden, resolver};
    let f = Fixture::nueva("liberar-291-sin-firma");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    f.git_ssh(&a, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &a);
    for (orden, destino) in [("liberar", None), ("reasignar", Some("beto"))] {
        for (v, motivo) in no_conceden() {
            let r = Registro::default();
            let confirmador = Fijo::nuevo(v.clone(), &r);
            let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
            let resolver = resolver(&r, cuenta(1001, "ana"));
            let usuario = f.carpeta_usuario();
            let c = tc2::presencia::Confirmacion {
                confirmador: &confirmador,
                fuente: &fuente,
                resolver: &resolver,
                carpeta_usuario: Some(&usuario),
            };
            let out = dejar_confirmado(&f, &a, destino, &c);
            assert_eq!(
                out,
                format!("{orden} rechazada id=TASK-001 motivo={motivo}"),
                "{v:?}"
            );
            assert_eq!(f.huella(&bare, &a), antes, "{orden} {v:?}");
            assert_eq!(
                r.cuantas(&format!("confirmar {orden} TASK-001 ")),
                1,
                "{v:?}"
            );
            assert_eq!(
                r.lineas().len(),
                1,
                "sin token ni resolver: {:?}",
                r.lineas()
            );
        }
    }
}

/// Criterio 2 de TASK-291: si la tarea publicada cambio desde otro clon,
/// `reasignar --confirmar so` lo ve al traer antes del gesto
/// (`version-cambiada` sin desafio ni token y sin escribir); un login fuera
/// de la lista sale `fuera-de-lista` tambien sin gesto. Control positivo:
/// relanzado, escribe con un solo desafio de `reasignar`, confirmado como
/// `BETO` y asignado a `beto` de la lista.
#[test]
fn t291_reasignar_version_remota_distinta_no_pide_el_gesto() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("liberar-291-remota");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let b = f.clon_github(&bare, "b");
    editar(&f, &b, "TASK-001", "Uno", "Uno bis");
    let antes = f.punta(&bare);
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let out = dejar_confirmado(&f, &a, Some("BETO"), &c);
    assert_eq!(
        out,
        "reasignar rechazada id=TASK-001 motivo=version-cambiada"
    );
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(f.punta(&bare), antes);

    let out = dejar_confirmado(&f, &a, Some("nadie"), &c);
    assert_eq!(out, "reasignar rechazada id=TASK-001 motivo=fuera-de-lista");
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(f.punta(&bare), antes);

    let out = dejar_confirmado(&f, &a, Some("BETO"), &c);
    assert!(out.starts_with("reasignar ok id=TASK-001 commit="), "{out}");
    assert_eq!(valor(&out, "asignado"), Some("beto"), "{out}");
    assert_eq!(
        r.cuantas("confirmar reasignar TASK-001 "),
        1,
        "{:?}",
        r.lineas()
    );
    assert_eq!(r.lineas().len(), 3, "{:?}", r.lineas());
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(
        md.contains("Uno bis") && md.contains("\nasignado_a: {id: 1002, login: \"beto\"}\n"),
        "{md}"
    );
    let fila = md.lines().last().unwrap_or_default();
    assert!(
        fila.contains(" | reasignar | manual | persona | "),
        "{fila}"
    );
}

/// Criterio 2 de TASK-291 (R3): si la tarea cambia mientras la persona
/// confirma, `reasignar` y `liberar` salen `version-cambiada` al escribir y
/// nada se escribe (la tarea sigue de ana, con el cambio de quien la edito);
/// `liberar` de la tarea en curso, confirmado sin cambios, la suelta con la
/// fila de la persona.
#[test]
fn t291_liberar_y_reasignar_con_la_tarea_cambiada_durante_el_gesto_no_escriben() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("liberar-291-durante");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    trabajar(&f, &a, "TASK-001", "feature/task-001-uno", None);
    let del_resolver = Registro::default();
    let resolver = resolver(&del_resolver, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    for (orden, destino, de, a_) in [
        ("reasignar", Some("beto"), "Uno", "Uno bis"),
        ("liberar", None, "Uno bis", "Uno tris"),
    ] {
        let r = Registro::default();
        let mut confirmador = Fijo::nuevo(concedida(), &r);
        confirmador.durante = Box::new(|| editar(&f, &a, "TASK-001", de, a_));
        let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
        let c = tc2::presencia::Confirmacion {
            confirmador: &confirmador,
            fuente: &fuente,
            resolver: &resolver,
            carpeta_usuario: Some(&usuario),
        };
        let out = dejar_confirmado(&f, &a, destino, &c);
        assert_eq!(
            out,
            format!("{orden} rechazada id=TASK-001 motivo=version-cambiada")
        );
        assert_eq!(r.cuantas(&format!("confirmar {orden} TASK-001 ")), 1);
        let md = f.publicado(&bare, "TASK-001/tarea.md");
        assert!(
            md.contains(a_) && md.contains("login: \"ana\"}"),
            "{orden}: {md}"
        );
    }

    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let out = dejar_confirmado(&f, &a, None, &c);
    assert!(out.starts_with("liberar ok id=TASK-001 commit="), "{out}");
    assert_eq!(
        r.cuantas("confirmar liberar TASK-001 "),
        1,
        "{:?}",
        r.lineas()
    );
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(md.contains("\nasignado_a: null\n"), "{md}");
    let fila = md.lines().last().unwrap_or_default();
    assert!(fila.contains(" | liberar | manual | persona | "), "{fila}");
}
