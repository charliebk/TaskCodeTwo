//! F3-7 (TASK-034): `tc2 descartar`, `tc2 pausa` y `tc2 reanudar` con el
//! binario real, como los lanza el agente (sin terminal: quien los lanza
//! sale de la cache de identidad).
//!
//! Como en `tests/toma.rs`: `origin` apunta a `ssh://git@github.com/o/r.git`
//! y el transporte ssh se sustituye con `GIT_SSH_COMMAND`, que sirve el
//! remoto bare de la fixture; sin red, un «ssh» que responde «Connection
//! refused» (una ruta inexistente daria `denegada`, no `sinred`).

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::Path;

use comun::{
    Fixture, escribir, lanzar,
    remoto::{CONFIG_FORMATO_2, Preparar, con_fila, editar, worktree},
    salida, valor,
};
use tc2::estado::{self};

const RAMA_ESTADO: &str = estado::RAMA;

/// `tc2 <args>` en `dir` con el remoto: (codigo, la unica linea de stdout).
/// Un exito no escribe en stderr; un fallo, una linea.
fn tc2(f: &Fixture, dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    salida(&lanzar(dir, f.entorno_ssh(), args))
}

/// Las claves de una linea de contrato, en orden (sin comando ni
/// resultado).
fn claves(linea: &str) -> Vec<&str> {
    linea
        .split(' ')
        .skip(2)
        .filter_map(|kv| kv.split_once('=').map(|(k, _)| k))
        .collect()
}

/// C1: desde planificada, en diseno, en curso y en revision sale 0
/// `descartar ok`; el `tarea.md` publicado cambia solo en estado, motivo,
/// actualizado y una fila `descartar` (asignado y rama se conservan).
#[test]
fn c1_descarta_desde_cada_estado_y_el_resto_byte_a_byte() {
    let f = Fixture::nueva("ciclo-c1");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"], &["Tres"], &["Cuatro"]],
        ..Default::default()
    });
    editar(
        &f,
        &a,
        "TASK-002",
        "estado: \"planificada\"",
        "estado: \"en-diseno\"",
    );
    for id in ["TASK-003", "TASK-004"] {
        let (c, out) = tc2(&f, &a, &["start", id]);
        assert_eq!(c, Some(0), "{out}");
    }
    editar(
        &f,
        &a,
        "TASK-004",
        "estado: \"en-curso\"",
        "estado: \"en-revision\"",
    );
    for (id, de) in [
        ("TASK-001", "planificada"),
        ("TASK-002", "en-diseno"),
        ("TASK-003", "en-curso"),
        ("TASK-004", "en-revision"),
    ] {
        let antes = f.publicado(&bare, &format!("{id}/tarea.md"));
        let (c, out) = tc2(&f, &a, &["descartar", id, "ya no hace falta: «x» | y"]);
        assert_eq!(c, Some(0), "{out}");
        assert!(
            out.starts_with(&format!("descartar ok id={id} commit=")),
            "{out}"
        );
        let despues = f.publicado(&bare, &format!("{id}/tarea.md"));
        let esperado = con_fila(
            &antes.replacen(
                &format!("estado: \"{de}\"\nmotivo: null"),
                "estado: \"descartada\"\nmotivo: \"ya no hace falta: «x» | y\"",
                1,
            ),
            &despues,
            "descartar",
            "agente",
        );
        assert_eq!(despues, esperado, "{id}");
    }
    // Asignado y rama siguen (D7) en las que se habian empezado.
    let md = f.publicado(&bare, "TASK-003/tarea.md");
    assert!(
        md.contains("\nasignado_a: {id: 1001, login: \"ana\"}\n"),
        "{md}"
    );
    assert!(md.contains("\nrama: \"feature/task-003-tres\"\n"), "{md}");
}

/// C2: sin motivo, vacio, solo espacios o con caracteres de control es uso
/// (2) y la punta del estado no cambia (ni nada del clon).
#[test]
fn c2_motivo_que_no_vale_es_uso_sin_tocar_nada() {
    let f = Fixture::nueva("ciclo-c2");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let antes = f.huella(&bare, &a);
    for (args, motivo) in [
        (vec!["descartar", "TASK-001"], "sin-motivo"),
        (vec!["descartar", "TASK-001", ""], "motivo-invalido"),
        (vec!["descartar", "TASK-001", "   "], "motivo-invalido"),
        (vec!["descartar", "TASK-001", "uno\ndos"], "motivo-invalido"),
        (vec!["descartar", "TASK-001", "a\u{7}b"], "motivo-invalido"),
    ] {
        let (c, out) = tc2(&f, &a, &args);
        assert_eq!(c, Some(2), "{out}");
        assert_eq!(out, format!("descartar uso motivo={motivo}"));
        assert_eq!(f.huella(&bare, &a), antes, "{args:?}");
    }
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("estado: \"planificada\"")
    );
}

/// C3: el `ROADMAP.md` del mismo commit lista la descartada con su motivo
/// en Descartadas, fuera de hitos y listas, y `next` no la ofrece.
#[test]
fn c3_roadmap_del_mismo_commit_y_next_sin_ella() {
    let f = Fixture::nueva("ciclo-c3");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"]],
        ..Default::default()
    });
    let (_, out) = tc2(&f, &a, &["next"]);
    assert_eq!(valor(&out, "listas"), Some("TASK-001,TASK-002"), "{out}");
    let (c, out) = tc2(&f, &a, &["descartar", "TASK-002", "ya no hace falta"]);
    assert_eq!(c, Some(0), "{out}");
    let cambiados = f.crudo(&bare, &["show", "--name-only", "--format=", RAMA_ESTADO]);
    let mut cambiados: Vec<&str> = cambiados.lines().collect();
    cambiados.sort_unstable();
    assert_eq!(cambiados, ["ROADMAP.md", "TASK-002/tarea.md"]);
    let roadmap = f.publicado(&bare, "ROADMAP.md");
    let descartadas = roadmap.split("\n## Descartadas\n").nth(1).unwrap();
    assert!(
        descartadas.contains("- TASK-002 — Dos (H")
            && descartadas.contains(") — motivo: ya no hace falta\n"),
        "{roadmap}"
    );
    let antes = roadmap.split("\n## Descartadas\n").next().unwrap();
    assert!(!antes.contains("TASK-002"), "{roadmap}");
    let (c, out) = tc2(&f, &a, &["next"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "listas"), Some("TASK-001"), "{out}");
    assert!(!out.contains("TASK-002"), "{out}");
}

/// C4: tras descartar la de numero mas alto, `new` y un `import` siguen la
/// numeracion sin reutilizar su ID; la carpeta sigue en la rama de estado.
#[test]
fn c4_el_id_de_la_descartada_no_se_reutiliza() {
    let f = Fixture::nueva("ciclo-c4");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["descartar", "TASK-002", "duplicada"]);
    assert_eq!(c, Some(0), "{out}");
    let (c, out) = tc2(&f, &a, &["new", "Tres"]);
    assert_eq!((c, valor(&out, "id")), (Some(0), Some("TASK-003")), "{out}");
    let lote = f.raiz.join("lote.md");
    std::fs::write(
        &lote,
        "---\nlote: ciclo\nsprint: 1\n---\n# Plan\n\n### H1 Cuarta tarea\n> Objetivo\n- Criterio\n",
    )
    .unwrap();
    let (c, out) = tc2(&f, &a, &["import", lote.to_str().unwrap()]);
    assert_eq!(c, Some(0), "{out}");
    let carpetas = f.crudo(&bare, &["ls-tree", "--name-only", RAMA_ESTADO]);
    let carpetas: Vec<&str> = carpetas
        .lines()
        .filter(|l| l.starts_with("TASK-"))
        .collect();
    assert_eq!(carpetas, ["TASK-001", "TASK-002", "TASK-003", "TASK-004"]);
    assert!(
        f.publicado(&bare, "TASK-002/tarea.md")
            .contains("estado: \"descartada\"")
    );
    // La del import es la TASK-004 (lleva su lote).
    let md = f.publicado(&bare, "TASK-004/tarea.md");
    assert!(md.contains("\nlote: \"ciclo/"), "{md}");
}

/// C5: con el worktree limpio y la rama publicada, `worktree=quitado` y la
/// rama sigue en local y en el remoto; con cambios sin guardar, `ok` con
/// `worktree=conservado` y la carpeta intacta; lanzado desde dentro del
/// worktree, tambien se conserva.
#[test]
fn c5_worktree_quitado_o_conservado_y_la_rama_sigue() {
    let f = Fixture::nueva("ciclo-c5");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"], &["Tres"]],
        ..Default::default()
    });
    for id in ["TASK-001", "TASK-002", "TASK-003"] {
        let (c, out) = tc2(&f, &a, &["start", id]);
        assert_eq!(c, Some(0), "{out}");
    }
    let rama = "feature/task-001-uno";
    f.git_ssh(&worktree(&a, "TASK-001"), &["push", "-q", "origin", rama]);
    let (c, out) = tc2(&f, &a, &["descartar", "TASK-001", "no"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "worktree"), Some("quitado"), "{out}");
    assert!(!worktree(&a, "TASK-001").exists());
    f.crudo(
        &a,
        &["rev-parse", "--verify", &format!("refs/heads/{rama}")],
    );
    f.crudo(
        &bare,
        &["rev-parse", "--verify", &format!("refs/heads/{rama}")],
    );
    // Con cambios sin guardar: se conserva y se dice.
    let wt2 = worktree(&a, "TASK-002");
    escribir(&wt2, "a-medias.txt", "sin guardar\n");
    let (c, out) = tc2(&f, &a, &["descartar", "TASK-002", "no"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("descartar ok id=TASK-002 "), "{out}");
    assert_eq!(valor(&out, "worktree"), Some("conservado"), "{out}");
    assert_eq!(
        valor(&out, "worktree-motivo"),
        Some("cambios-sin-guardar"),
        "{out}"
    );
    assert_eq!(
        std::fs::read_to_string(wt2.join("a-medias.txt")).unwrap(),
        "sin guardar\n"
    );
    assert!(
        f.publicado(&bare, "TASK-002/tarea.md")
            .contains("estado: \"descartada\"")
    );
    // Desde dentro del worktree de la tarea (publicado y limpio): se
    // conserva, no se quita la carpeta en la que se esta.
    let wt3 = worktree(&a, "TASK-003");
    f.git_ssh(&wt3, &["push", "-q", "origin", "feature/task-003-tres"]);
    let (c, out) = tc2(&f, &wt3, &["descartar", "TASK-003", "no"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "worktree"), Some("conservado"), "{out}");
    assert_eq!(valor(&out, "worktree-motivo"), Some("en-uso"), "{out}");
    assert!(wt3.join("README.md").is_file());
    // Repetir desde el principal termina de quitarlo (sin-cambios).
    let (c, out) = tc2(&f, &a, &["descartar", "TASK-003", "no"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(
        out.starts_with("descartar sin-cambios id=TASK-003 "),
        "{out}"
    );
    assert_eq!(valor(&out, "worktree"), Some("quitado"), "{out}");
}

/// C5 (ronda 1, hallazgo 1 de calidad): la rama de la tarea la publica otro
/// clon y este no la ha visto; el `fetch` previo de `descartar` la trae, el
/// worktree limpio cuenta como publicado y se quita.
#[test]
fn c5_rama_publicada_desde_otro_clon_quita_el_worktree() {
    let f = Fixture::nueva("ciclo-c5-otro-clon");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let rama = "feature/task-001-uno";
    // La persona sigue la tarea en otro clon y publica la rama desde alli.
    let b = f.clon_github(&bare, "b");
    f.git_ssh(&b, &["switch", "-q", "-c", rama, "origin/develop"]);
    escribir(&b, "seguido.txt", "desde el otro clon\n");
    f.git_ssh(&b, &["add", "seguido.txt"]);
    f.git_ssh(&b, &["commit", "-q", "-m", "seguido"]);
    f.git_ssh(&b, &["push", "-q", "origin", rama]);
    // El primero no la ha visto.
    let remota = format!("refs/remotes/origin/{rama}");
    assert!(f.git_ssh(&a, &["for-each-ref", &remota]).trim().is_empty());
    let (c, out) = tc2(&f, &a, &["descartar", "TASK-001", "no"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("descartar ok id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "worktree"), Some("quitado"), "{out}");
    assert_eq!(valor(&out, "worktree-motivo"), None, "{out}");
    assert!(!worktree(&a, "TASK-001").exists());
    f.crudo(
        &a,
        &["rev-parse", "--verify", &format!("refs/heads/{rama}")],
    );
}

/// C5 (ronda 1, hallazgo 2 de calidad): descartar justo tras `start`, con la
/// rama sin publicar, publica el descarte y conserva el worktree
/// (`sin-publicar`); con HEAD suelto en el worktree, `sin-rama`. La carpeta,
/// intacta en los dos.
#[test]
fn c5_sin_publicar_o_con_head_suelto_conserva_el_worktree() {
    let f = Fixture::nueva("ciclo-c5-sin-publicar");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"]],
        ..Default::default()
    });
    for id in ["TASK-001", "TASK-002"] {
        let (c, out) = tc2(&f, &a, &["start", id]);
        assert_eq!(c, Some(0), "{out}");
    }
    let wt2 = worktree(&a, "TASK-002");
    f.git_ssh(&wt2, &["checkout", "-q", "--detach"]);
    for (id, motivo) in [("TASK-001", "sin-publicar"), ("TASK-002", "sin-rama")] {
        let wt = worktree(&a, id);
        let antes = std::fs::read_to_string(wt.join("README.md")).unwrap();
        let (c, out) = tc2(&f, &a, &["descartar", id, "no"]);
        assert_eq!(c, Some(0), "{out}");
        assert!(out.starts_with(&format!("descartar ok id={id} ")), "{out}");
        assert_eq!(valor(&out, "worktree"), Some("conservado"), "{out}");
        assert_eq!(valor(&out, "worktree-motivo"), Some(motivo), "{out}");
        assert_eq!(
            std::fs::read_to_string(wt.join("README.md")).unwrap(),
            antes
        );
        assert!(
            f.publicado(&bare, &format!("{id}/tarea.md"))
                .contains("estado: \"descartada\"")
        );
    }
}

/// Ronda 1, hallazgo 1 de rust (heredado): lanzadas desde una subcarpeta del
/// clon o de un worktree, las ordenes leen la lista de personas de la base
/// igual que desde la raiz.
#[test]
fn desde_una_subcarpeta_del_clon_o_del_worktree() {
    let f = Fixture::nueva("ciclo-subcarpeta");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"]],
        ..Default::default()
    });
    let sub = a.join("docs").join("dentro");
    std::fs::create_dir_all(&sub).unwrap();
    let (c, out) = tc2(&f, &sub, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("pausa ok id=TASK-001 "), "{out}");
    let (c, out) = tc2(&f, &sub, &["start", "TASK-002"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("start ok id=TASK-002 "), "{out}");
    assert!(worktree(&a, "TASK-002").join("README.md").is_file());
    let sub_wt = worktree(&a, "TASK-002").join("dentro");
    std::fs::create_dir_all(&sub_wt).unwrap();
    let (c, out) = tc2(&f, &sub_wt, &["pausa", "TASK-002"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("pausa ok id=TASK-002 "), "{out}");
    let (c, out) = tc2(&f, &sub, &["descartar", "TASK-001", "no"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("descartar ok id=TASK-001 "), "{out}");
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("estado: \"descartada\"")
    );
}

/// C6: la tarea de otra persona da 3 `motivo=de-otra-persona asignado=` sin
/// publicar nada (en las tres ordenes); sin asignado o propia, `ok`.
#[test]
fn c6_de_otra_persona_se_rechaza_sin_asignado_o_propia_no() {
    let f = Fixture::nueva("ciclo-c6");
    let (bare, a, [b]) = f.equipo(
        &Preparar {
            altas: &[&["Uno"], &["Dos"], &["Tres"]],
            ..Default::default()
        },
        [(1002, "beto")],
    );
    let (c, out) = tc2(&f, &b, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    f.git_ssh(&a, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &a);
    for args in [
        vec!["descartar", "TASK-001", "no"],
        vec!["pausa", "TASK-001"],
        vec!["reanudar", "TASK-001"],
    ] {
        let (c, out) = tc2(&f, &a, &args);
        assert_eq!(c, Some(3), "{out}");
        assert!(
            out.starts_with(&format!("{} rechazada id=TASK-001 ", args[0])),
            "{out}"
        );
        assert_eq!(valor(&out, "motivo"), Some("de-otra-persona"), "{out}");
        assert_eq!(valor(&out, "asignado"), Some("beto"), "{out}");
        assert_eq!(f.huella(&bare, &a), antes, "{args:?}");
    }
    // Sin asignado: cualquiera.
    for args in [
        vec!["pausa", "TASK-002"],
        vec!["reanudar", "TASK-002"],
        vec!["descartar", "TASK-002", "no"],
    ] {
        let (c, out) = tc2(&f, &a, &args);
        assert_eq!(c, Some(0), "{out}");
        assert!(
            out.starts_with(&format!("{} ok id=TASK-002 ", args[0])),
            "{out}"
        );
    }
    // Propia.
    let (c, out) = tc2(&f, &a, &["start", "TASK-003"]);
    assert_eq!(c, Some(0), "{out}");
    for args in [
        vec!["pausa", "TASK-003"],
        vec!["reanudar", "TASK-003"],
        vec!["descartar", "TASK-003", "no"],
    ] {
        let (c, out) = tc2(&f, &a, &args);
        assert_eq!(c, Some(0), "{out}");
        assert!(
            out.starts_with(&format!("{} ok id=TASK-003 ", args[0])),
            "{out}"
        );
    }
}

/// C7: descartar una descartada es `sin-cambios` sin commit y con el motivo
/// de entonces; una terminada, 3 `terminada`; pausar o reanudar una
/// terminada o descartada, 3.
#[test]
fn c7_descartada_terminada_y_sus_rechazos() {
    let f = Fixture::nueva("ciclo-c7");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["descartar", "TASK-001", "el primero"]);
    assert_eq!(c, Some(0), "{out}");
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &a, &["descartar", "TASK-001", "otro distinto"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(
        out.starts_with("descartar sin-cambios id=TASK-001"),
        "{out}"
    );
    assert_eq!(f.punta(&bare), p);
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("\nmotivo: \"el primero\"\n")
    );
    editar(
        &f,
        &a,
        "TASK-002",
        "estado: \"planificada\"",
        "estado: \"terminada\"",
    );
    let antes = f.huella(&bare, &a);
    for (args, motivo) in [
        (vec!["descartar", "TASK-002", "no"], "terminada"),
        (vec!["pausa", "TASK-002"], "terminada"),
        (vec!["reanudar", "TASK-002"], "terminada"),
        (vec!["pausa", "TASK-001"], "descartada"),
        (vec!["reanudar", "TASK-001"], "descartada"),
    ] {
        let (c, out) = tc2(&f, &a, &args);
        assert_eq!((c, valor(&out, "motivo")), (Some(3), Some(motivo)), "{out}");
        assert_eq!(f.huella(&bare, &a), antes, "{args:?}");
    }
}

/// C8: sin red `descartar` da 4 `sinred pendiente=no` sin commit ni ref
/// pendiente; `pausa` de una tarea propia da `sinred pendiente=si` y la
/// siguiente transaccion con red la publica.
#[test]
fn c8_sin_red_descartar_falla_y_la_pausa_queda_pendiente() {
    let f = Fixture::nueva("ciclo-c8");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let antes = f.huella(&bare, &a);
    let o = lanzar(&a, f.entorno_sin_red(), &["descartar", "TASK-001", "no"]);
    let (c, out) = salida(&o);
    assert_eq!(c, Some(4), "{out}");
    assert!(out.starts_with("descartar sinred id=TASK-001"), "{out}");
    assert_eq!(valor(&out, "pendiente"), Some("no"), "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    let pendientes = || f.crudo(&a, &["for-each-ref", estado::REFS_PENDIENTES]);
    assert!(pendientes().trim().is_empty());
    // La pausa queda pendiente.
    let p = f.punta(&bare);
    let o = lanzar(&a, f.entorno_sin_red(), &["pausa", "TASK-001"]);
    let (c, out) = salida(&o);
    assert_eq!(c, Some(4), "{out}");
    assert!(out.starts_with("pausa sinred id=TASK-001"), "{out}");
    assert_eq!(valor(&out, "pendiente"), Some("si"), "{out}");
    assert_eq!(pendientes().lines().count(), 1);
    assert_eq!(f.punta(&bare), p);
    // La siguiente transaccion con red la publica.
    let (c, out) = tc2(&f, &a, &["new", "Otra"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "pendientes"), Some("1"), "{out}");
    assert!(pendientes().trim().is_empty());
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    let fila = md.lines().last().unwrap();
    assert!(
        fila.ends_with(&format!(" | pausa | manual | agente | {} |", tc2::VERSION)),
        "{md}"
    );
    assert!(md.contains("estado: \"en-curso\""), "{md}");
    assert!(
        f.publicado(&bare, "ROADMAP.md")
            .contains("TASK-001 (en curso · en pausa)"),
        "el ROADMAP no ve la pausa publicada"
    );
}

/// C9: `pausa` anade la fila sin cambiar estado, asignado, rama ni
/// worktree; una planificada en pausa sale de `next`, el ROADMAP la marca y
/// `start` la rechaza `motivo=pausada`; repetir da `sin-cambios`.
#[test]
fn c9_pausa_sin_cambiar_estado_fuera_de_next_y_start_la_rechaza() {
    let f = Fixture::nueva("ciclo-c9");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-002"]);
    assert_eq!(c, Some(0), "{out}");
    let antes = f.publicado(&bare, "TASK-001/tarea.md");
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    // La linea completa, como la fija la adenda de TASK-034 en F1-4.
    assert!(out.starts_with("pausa ok id=TASK-001 commit="), "{out}");
    assert_eq!(
        claves(&out),
        ["id", "commit", "intentos", "tareas"],
        "{out}"
    );
    assert_eq!(valor(&out, "intentos"), Some("1"), "{out}");
    assert_eq!(valor(&out, "tareas"), Some("sin-montar"), "{out}");
    let despues = f.publicado(&bare, "TASK-001/tarea.md");
    assert_eq!(despues, con_fila(&antes, &despues, "pausa", "agente"));
    let (_, out) = tc2(&f, &a, &["next"]);
    assert_eq!(valor(&out, "listas").unwrap_or_default(), "", "{out}");
    let roadmap = f.publicado(&bare, "ROADMAP.md");
    assert!(
        roadmap.contains("| TASK-001 | Uno | — | en pausa |"),
        "{roadmap}"
    );
    assert!(
        roadmap.contains("- **Listas para empezar:** ninguna\n"),
        "{roadmap}"
    );
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(
        (c, valor(&out, "motivo")),
        (Some(3), Some("pausada")),
        "{out}"
    );
    assert_eq!(valor(&out, "arreglo"), Some("tc2%20reanudar"), "{out}");
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("pausa sin-cambios id=TASK-001"), "{out}");
    assert_eq!(f.punta(&bare), p);
    // Una en curso: estado, asignado, rama y worktree, igual; con worktree,
    // la pausa deja ademas su `## Retomada` con la punta de la rama
    // (TASK-172a).
    let antes = f.publicado(&bare, "TASK-002/tarea.md");
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-002"]);
    assert_eq!(c, Some(0), "{out}");
    let despues = f.publicado(&bare, "TASK-002/tarea.md");
    let punta = f.crudo(&worktree(&a, "TASK-002"), &["rev-parse", "HEAD"]);
    let retomada = format!("## Retomada\n\n- commit: {}\n\n", punta.trim());
    assert!(despues.contains(&retomada), "{despues}");
    // F8-2: la pausa con worktree anota bytes de contrato en
    // `tokens_operaciones_git`; el resto del fichero no cambia.
    let ops = despues
        .lines()
        .find_map(|l| l.strip_prefix("tokens_operaciones_git: "))
        .and_then(|v| v.parse::<u64>().ok());
    assert!(ops.is_some_and(|n| n > 0), "{despues}");
    let sin_ops = despues
        .lines()
        .filter(|l| !l.starts_with("tokens_operaciones_git:"))
        .collect::<Vec<_>>()
        .join("\n")
        + if despues.ends_with('\n') { "\n" } else { "" };
    assert_eq!(
        sin_ops.replacen(&retomada, "", 1),
        con_fila(&antes, &despues, "pausa", "agente")
    );
    assert!(worktree(&a, "TASK-002").join("README.md").is_file());
    let roadmap = f.publicado(&bare, "ROADMAP.md");
    assert!(
        roadmap.contains("TASK-002 (en curso · en pausa)"),
        "{roadmap}"
    );
}

/// C10: `reanudar` anade la fila y la tarea vuelve a `next`; reanudar una
/// que no esta en pausa da `sin-cambios`.
#[test]
fn c10_reanudar_la_devuelve_a_next() {
    let f = Fixture::nueva("ciclo-c10");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &a, &["reanudar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("reanudar sin-cambios id=TASK-001"), "{out}");
    assert_eq!(f.punta(&bare), p);
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let antes = f.publicado(&bare, "TASK-001/tarea.md");
    let (c, out) = tc2(&f, &a, &["reanudar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("reanudar ok id=TASK-001 commit="), "{out}");
    // TASK-172a: levantada la pausa, dice la fase en la que sigue.
    assert_eq!(
        claves(&out),
        ["id", "commit", "intentos", "tareas", "fase"],
        "{out}"
    );
    assert_eq!(valor(&out, "fase"), Some("planificada"), "{out}");
    let despues = f.publicado(&bare, "TASK-001/tarea.md");
    assert_eq!(despues, con_fila(&antes, &despues, "reanudar", "agente"));
    let (_, out) = tc2(&f, &a, &["next"]);
    assert_eq!(valor(&out, "listas"), Some("TASK-001"), "{out}");
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
}

/// C11: un ID mal formado es uso (2) como `start`, y `--json` da el mismo
/// contenido en una linea (tambien en un rechazo).
#[test]
fn c11_uso_y_json_en_una_linea() {
    let f = Fixture::nueva("ciclo-c11");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let antes = f.huella(&bare, &a);
    for (args, linea) in [
        (
            vec!["descartar", "TASK-1", "m"],
            "descartar uso motivo=id-invalido",
        ),
        (vec!["pausa"], "pausa uso motivo=sin-id"),
        (
            vec!["reanudar", "TASK-001", "x"],
            "reanudar uso motivo=argumentos-de-mas",
        ),
    ] {
        let (c, out) = tc2(&f, &a, &args);
        assert_eq!((c, out.as_str()), (Some(2), linea));
    }
    assert_eq!(f.huella(&bare, &a), antes);
    let (c, out) = tc2(&f, &a, &["pausa", "--json", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["comando"], "pausa");
    assert_eq!(v["resultado"], "ok");
    assert_eq!(v["claves"]["id"], "TASK-001");
    let (c, out) = tc2(&f, &a, &["descartar", "--json", "TASK-001", "por json"]);
    assert_eq!(c, Some(0), "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["comando"], "descartar");
    assert_eq!(v["claves"]["id"], "TASK-001");
    assert_eq!(v["claves"]["worktree"], "ninguno");
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("\nmotivo: \"por json\"\n")
    );
    let (c, out) = tc2(&f, &a, &["reanudar", "--json", "TASK-050"]);
    assert_eq!(c, Some(3), "{out}");
    assert!(out.contains("\"motivo\":\"no-existe\""), "{out}");
}

/// Rama de la TASK-001 «Uno» en los tests de TASK-172a.
const RAMA_UNO: &str = "feature/task-001-uno";

/// La punta (SHA completo) de `rama` en `dir`, o vacia si no existe.
fn punta_de(f: &Fixture, dir: &Path, rama: &str) -> String {
    f.refs(dir, &[&format!("refs/heads/{rama}")])
        .split(' ')
        .nth(1)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// TASK-172a C1, C3 y C5: con un fichero seguido cambiado, uno nuevo sin
/// seguir y uno ignorado, `pausa --nota` deja un commit de trabajo con los
/// dos primeros (no el ignorado), lo publica en origin, el worktree queda
/// limpio y `## Retomada` lleva el SHA y la nota; la status line dice
/// «pausada». Otra copia de la misma persona reanuda: recupera rama y
/// worktree con el trabajo y la linea dice fase y nota.
#[test]
fn c12_pausa_guarda_y_publica_el_trabajo_y_otra_copia_lo_recupera() {
    let f = Fixture::nueva("ciclo-c12");
    // Formato 2: sin config la status line de C5 quedaria vacia (TASK-217b).
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_FORMATO_2),
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let wt = worktree(&a, "TASK-001");
    escribir(&wt, "README.md", "cambiado a medias\n");
    escribir(&wt, "nuevo/dato.txt", "sin seguir\n");
    escribir(&wt, ".gitignore", "local.log\n");
    escribir(&wt, "local.log", "solo aqui\n");
    let nota = "seguir por el test de C3";
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001", "--nota", nota]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("pausa ok id=TASK-001 commit="), "{out}");
    assert_eq!(valor(&out, "trabajo"), Some("guardado"), "{out}");
    assert_eq!(valor(&out, "push"), Some("ok"), "{out}");
    // Worktree limpio (el ignorado sigue, fuera del commit).
    assert_eq!(f.crudo(&wt, &["status", "--porcelain"]), "");
    assert!(wt.join("local.log").is_file());
    let sha = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    assert_eq!(
        valor(&out, "trabajo-commit"),
        Some(&sha[..12]),
        "{out} {sha}"
    );
    // Publicado en origin, con lo seguido y lo nuevo, sin el ignorado.
    assert_eq!(punta_de(&f, &bare, RAMA_UNO), sha);
    let arbol = f.crudo(&bare, &["ls-tree", "-r", "--name-only", &sha]);
    let arbol: Vec<&str> = arbol.lines().collect();
    assert!(
        arbol.contains(&"nuevo/dato.txt") && arbol.contains(&".gitignore"),
        "{arbol:?}"
    );
    assert!(!arbol.contains(&"local.log"), "{arbol:?}");
    let asunto = f.crudo(&bare, &["log", "-1", "--format=%s", &sha]);
    assert_eq!(
        asunto.trim(),
        "wip(TASK-001): trabajo guardado por tc2 pausa"
    );
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(
        md.contains(&format!(
            "\n## Retomada\n\n- commit: {sha}\n- nota: {nota}\n\n## Transiciones\n"
        )),
        "{md}"
    );
    // C5: la status line, desde el worktree.
    let linea = tc2::progreso::orden_estado("", Some(&wt), tc2::fecha::ahora());
    assert!(
        linea.starts_with("TASK-001 · pausada en implementacion"),
        "{linea}"
    );
    // Otra copia, la misma persona.
    let b = f.clon_de(&bare, "b", 1001, "ana");
    let (c, out) = tc2(&f, &b, &["reanudar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("reanudar ok id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "fase"), Some("en-curso"), "{out}");
    assert_eq!(
        valor(&out, "nota"),
        Some("seguir%20por%20el%20test%20de%20C3"),
        "{out}"
    );
    assert_eq!(valor(&out, "worktree"), Some("recuperado"), "{out}");
    let wt_b = worktree(&b, "TASK-001");
    assert_eq!(
        std::fs::read_to_string(wt_b.join("nuevo").join("dato.txt")).unwrap(),
        "sin seguir\n"
    );
    assert_eq!(
        std::fs::read_to_string(wt_b.join("README.md")).unwrap(),
        "cambiado a medias\n"
    );
    assert_eq!(punta_de(&f, &b, RAMA_UNO), sha);
}

/// TASK-172a C2: un fichero con nombre de secreto, uno de mas de
/// `TAMANO_MAX`, un merge a medias o HEAD suelto hacen fallar la pausa con
/// 3 sin commit, sin push y sin fila (nada cambia en origin ni en el clon);
/// una nota con `|` es uso. Un `.env` ignorado no la para: no se guarda.
#[test]
fn c13_secretos_grandes_y_estado_roto_fallan_cerrado() {
    let f = Fixture::nueva("ciclo-c13");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let wt = worktree(&a, "TASK-001");
    escribir(&wt, "trabajo.txt", "a medias\n");
    let sin_pausa = |f: &Fixture| {
        assert!(
            !f.publicado(&bare, "TASK-001/tarea.md")
                .contains("| pausa |"),
            "hay fila de pausa"
        );
    };
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001", "--nota", "a | b"]);
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "pausa uso motivo=nota-invalida")
    );
    // Secreto.
    escribir(&wt, "conf/.env", "TOKEN=secreto\n");
    let antes = f.huella(&bare, &a);
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert!(out.starts_with("pausa rechazada id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("secreto"), "{out}");
    assert_eq!(valor(&out, "ficheros"), Some("conf/.env"), "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    sin_pausa(&f);
    std::fs::remove_file(wt.join("conf").join(".env")).unwrap();
    // Demasiado grande.
    let grande = vec![b'x'; usize::try_from(tc2::git::TAMANO_MAX).unwrap() + 1];
    std::fs::write(wt.join("volcado.bin"), grande).unwrap();
    let antes = f.huella(&bare, &a);
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("demasiado-grande"), "{out}");
    assert_eq!(valor(&out, "ficheros"), Some("volcado.bin"), "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    sin_pausa(&f);
    std::fs::remove_file(wt.join("volcado.bin")).unwrap();
    // Merge a medias (MERGE_HEAD, como lo deja un conflicto).
    let dir_git = f.crudo(&wt, &["rev-parse", "--absolute-git-dir"]);
    let merge_head = Path::new(dir_git.trim()).join("MERGE_HEAD");
    let punta = f.crudo(&wt, &["rev-parse", "HEAD"]);
    std::fs::write(&merge_head, &punta).unwrap();
    let antes = f.huella(&bare, &a);
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("estado-roto"), "{out}");
    assert_eq!(valor(&out, "a-medias"), Some("merge"), "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    sin_pausa(&f);
    std::fs::remove_file(&merge_head).unwrap();
    // HEAD suelto.
    f.crudo(&wt, &["checkout", "-q", "--detach"]);
    let antes = f.huella(&bare, &a);
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("sin-rama"), "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    sin_pausa(&f);
    f.crudo(&wt, &["checkout", "-q", RAMA_UNO]);
    // Un `.env` ignorado no la para y no sale de aqui.
    escribir(&wt, ".gitignore", ".env\n");
    escribir(&wt, ".env", "TOKEN=secreto\n");
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "trabajo"), Some("guardado"), "{out}");
    let sha = punta_de(&f, &bare, RAMA_UNO);
    let arbol = f.crudo(&bare, &["ls-tree", "-r", "--name-only", &sha]);
    assert!(arbol.lines().any(|l| l == "trabajo.txt"), "{arbol}");
    assert!(!arbol.lines().any(|l| l == ".env"), "{arbol}");
}

/// TASK-172a C3: si origin no tiene el commit de trabajo que dice la pausa
/// (publicada la fila, la rama no), `reanudar` en otra copia falla con 3
/// `commit-no-publicado` sin escribir nada ni crear el worktree.
#[test]
fn c14_reanudar_falla_cerrado_sin_el_commit_en_origin() {
    let f = Fixture::nueva("ciclo-c14");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    escribir(&worktree(&a, "TASK-001"), "trabajo.txt", "a medias\n");
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    // La rama desaparece de origin; la pausa publicada sigue.
    f.crudo(
        &bare,
        &["update-ref", "-d", &format!("refs/heads/{RAMA_UNO}")],
    );
    let b = f.clon_de(&bare, "b", 1001, "ana");
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &b, &["reanudar", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert!(out.starts_with("reanudar rechazada id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("commit-no-publicado"), "{out}");
    assert_eq!(f.punta(&bare), p);
    assert!(!worktree(&b, "TASK-001").exists());
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .lines()
            .last()
            .unwrap()
            .contains("| pausa |")
    );
}

/// TASK-172a C4: sin red la pausa guarda el commit en local (worktree
/// limpio), queda pendiente y dice `push=pendiente`; repetir `tc2 pausa`
/// con red publica la rama y la fila con su commit. Lo mismo con
/// `tc2 reanudar` en vez de repetir la pausa.
#[test]
fn c15_sin_red_guarda_en_local_y_publica_la_siguiente_pausa_o_reanudar() {
    let f = Fixture::nueva("ciclo-c15");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"]],
        ..Default::default()
    });
    for (id, repite) in [("TASK-001", "pausa"), ("TASK-002", "reanudar")] {
        let (c, out) = tc2(&f, &a, &["start", id]);
        assert_eq!(c, Some(0), "{out}");
        let wt = worktree(&a, id);
        escribir(&wt, "trabajo.txt", "a medias\n");
        let o = lanzar(&a, f.entorno_sin_red(), &["pausa", id]);
        let (c, out) = salida(&o);
        assert_eq!(c, Some(4), "{out}");
        assert!(out.starts_with(&format!("pausa sinred id={id} ")), "{out}");
        assert_eq!(valor(&out, "pendiente"), Some("si"), "{out}");
        assert_eq!(valor(&out, "trabajo"), Some("guardado"), "{out}");
        assert_eq!(valor(&out, "push"), Some("pendiente"), "{out}");
        assert_eq!(f.crudo(&wt, &["status", "--porcelain"]), "");
        let sha = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
        let rama = f
            .crudo(&wt, &["branch", "--show-current"])
            .trim()
            .to_owned();
        assert_eq!(punta_de(&f, &bare, &rama), "", "{id}");
        // Con red, la siguiente pausa (o reanudar) publica rama y fila.
        let (c, out) = tc2(&f, &a, &[repite, id]);
        assert_eq!(c, Some(0), "{out}");
        assert_eq!(valor(&out, "push"), Some("ok"), "{out}");
        assert_eq!(punta_de(&f, &bare, &rama), sha, "{id}");
        let md = f.publicado(&bare, &format!("{id}/tarea.md"));
        assert!(
            md.contains(&format!("\n## Retomada\n\n- commit: {sha}\n\n")),
            "{md}"
        );
        assert!(md.contains("| pausa |"), "{md}");
    }
}

/// TASK-001 empezada en `a`, con `trabajo.txt` a medias en su worktree.
fn empezada_con_trabajo(nombre: &str) -> (Fixture, std::path::PathBuf, std::path::PathBuf) {
    let f = Fixture::nueva(nombre);
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    escribir(&worktree(&a, "TASK-001"), "trabajo.txt", "a medias\n");
    (f, bare, a)
}

/// TASK-172a, IMP-2 de la ronda 1: con la rama divergida en origin, el push
/// se rechaza; `pausa` no sale `ok`: 3 `rechazada` con `push=rechazada
/// publicado=no` y el diagnostico de que el trabajo queda solo en este clon
/// (y el de `tc2 push`: lanza actualizar-rama). El commit queda en local y
/// la fila se escribe con su SHA. `reanudar` reintenta el push y dice lo
/// mismo.
#[test]
fn c16_push_rechazado_no_sale_ok_y_dice_que_no_esta_publicado() {
    let (f, bare, a) = empezada_con_trabajo("ciclo-c16");
    // Otra copia publica la rama con otra historia.
    let b = f.clon_github(&bare, "b");
    f.git_ssh(&b, &["switch", "-q", "-c", RAMA_UNO, "origin/develop"]);
    escribir(&b, "otro.txt", "otra historia\n");
    f.git_ssh(&b, &["add", "otro.txt"]);
    f.git_ssh(&b, &["commit", "-q", "-m", "otra historia"]);
    f.git_ssh(&b, &["push", "-q", "origin", RAMA_UNO]);
    let ajena = punta_de(&f, &bare, RAMA_UNO);
    let wt = worktree(&a, "TASK-001");
    for orden in ["pausa", "reanudar"] {
        let o = lanzar(&a, f.entorno_ssh(), &[orden, "TASK-001"]);
        let (c, out) = salida(&o);
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(c, Some(3), "{out} {err}");
        assert!(
            out.starts_with(&format!("{orden} rechazada id=TASK-001 ")),
            "{out}"
        );
        assert_eq!(valor(&out, "push"), Some("rechazada"), "{out}");
        assert_eq!(valor(&out, "publicado"), Some("no"), "{out}");
        assert_eq!(valor(&out, "push-motivo"), Some("no-fast-forward"), "{out}");
        assert!(
            err.contains("solo en este clon") && err.contains("actualizar-rama"),
            "{err}"
        );
        assert_eq!(punta_de(&f, &bare, RAMA_UNO), ajena, "{orden}");
    }
    let sha = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    assert_ne!(sha, ajena);
    assert_eq!(f.crudo(&wt, &["status", "--porcelain"]), "");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(md.contains(&format!("- commit: {sha}\n")), "{md}");
}

/// TASK-172a, IMP-3 (M6) de la ronda 1: un renombrado con `git mv` y un
/// borrado en el worktree; tras la pausa la punta publicada tiene el nuevo
/// y no el viejo ni el borrado, y el worktree queda limpio.
#[test]
fn c17_renombrado_y_borrado_se_publican_enteros() {
    let (f, bare, a) = empezada_con_trabajo("ciclo-c17");
    let wt = worktree(&a, "TASK-001");
    escribir(&wt, "viejo.txt", "se renombra\n");
    escribir(&wt, "borrar.txt", "se borra\n");
    for orden in ["pausa", "reanudar"] {
        let (c, out) = tc2(&f, &a, &[orden, "TASK-001"]);
        assert_eq!(c, Some(0), "{out}");
    }
    f.crudo(&wt, &["mv", "viejo.txt", "nuevo.txt"]);
    std::fs::remove_file(wt.join("borrar.txt")).unwrap();
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "trabajo"), Some("guardado"), "{out}");
    assert_eq!(f.crudo(&wt, &["status", "--porcelain"]), "");
    let sha = punta_de(&f, &bare, RAMA_UNO);
    let arbol = f.crudo(&bare, &["ls-tree", "-r", "--name-only", &sha]);
    let arbol: Vec<&str> = arbol.lines().collect();
    assert!(arbol.contains(&"nuevo.txt"), "{arbol:?}");
    assert!(
        !arbol.contains(&"viejo.txt") && !arbol.contains(&"borrar.txt"),
        "{arbol:?}"
    );
}

/// TASK-172a, IMP-3 (M8) de la ronda 1: otra copia con la rama local de la
/// tarea sin el commit de la pausa (que si esta en origin) no reanuda: 3
/// `rama-local-atrasada` sin escribir nada ni crear el worktree.
#[test]
fn c18_reanudar_con_la_rama_local_atrasada_falla_cerrado() {
    let (f, bare, a) = empezada_con_trabajo("ciclo-c18");
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let b = f.clon_de(&bare, "b", 1001, "ana");
    f.crudo(&b, &["branch", RAMA_UNO, "origin/develop"]);
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &b, &["reanudar", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert!(out.starts_with("reanudar rechazada id=TASK-001 "), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("rama-local-atrasada"), "{out}");
    assert_eq!(f.punta(&bare), p);
    assert!(!worktree(&b, "TASK-001").exists());
}

/// TASK-172a, IMP-3 (M15) de la ronda 1: pausar una tarea en revision con
/// trabajo nuevo avisa de que la revision queda desfasada y de que commit
/// se reviso (la punta de antes del commit de trabajo).
#[test]
fn c19_pausar_en_revision_avisa_del_commit_revisado() {
    let (f, _bare, a) = empezada_con_trabajo("ciclo-c19");
    editar(
        &f,
        &a,
        "TASK-001",
        "estado: \"en-curso\"",
        "estado: \"en-revision\"",
    );
    let wt = worktree(&a, "TASK-001");
    let revisado = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "trabajo"), Some("guardado"), "{out}");
    assert_eq!(valor(&out, "revision"), Some("desfasada"), "{out}");
    assert_eq!(valor(&out, "revisado"), Some(&revisado[..12]), "{out}");
}

/// TASK-172a, IMP-3 (M16) de la ronda 1: pausar la tarea de otra persona con
/// trabajo en el worktree de este clon da 3 `de-otra-persona` sin commit de
/// trabajo ni push (nada cambia en origin, el clon ni el worktree).
#[test]
fn c20_pausar_la_de_otra_persona_no_guarda_ni_publica() {
    let (f, bare, a) = empezada_con_trabajo("ciclo-c20");
    editar(
        &f,
        &a,
        "TASK-001",
        "asignado_a: {id: 1001, login: \"ana\"}",
        "asignado_a: {id: 1002, login: \"beto\"}",
    );
    let antes = f.huella(&bare, &a);
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("de-otra-persona"), "{out}");
    assert_eq!(valor(&out, "asignado"), Some("beto"), "{out}");
    assert_eq!(f.huella(&bare, &a), antes);
    assert_eq!(punta_de(&f, &bare, RAMA_UNO), "");
}

/// TASK-172a, MEN-1 de la ronda 1: un `## Retomada` con un commit que no es
/// SHA (editado a mano, `develop`) hace fallar `reanudar` con 3
/// `retomada-ilegible` sin escribir nada.
#[test]
fn c21_reanudar_con_retomada_ilegible_falla_cerrado() {
    let (f, bare, a) = empezada_con_trabajo("ciclo-c21");
    let (c, out) = tc2(&f, &a, &["pausa", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let sha = punta_de(&f, &bare, RAMA_UNO);
    editar(
        &f,
        &a,
        "TASK-001",
        &format!("- commit: {sha}\n"),
        "- commit: develop\n",
    );
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &a, &["reanudar", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("retomada-ilegible"), "{out}");
    assert_eq!(f.punta(&bare), p);
}

/// Una linea de asistente sintetica de una transcripcion de Claude Code.
fn linea_transcripcion(id: &str, ts: &str, rama: &str, cwd: &Path, uso: [u64; 4]) -> String {
    let [e, cw, cr, s] = uso;
    let id = if id.is_empty() {
        String::new()
    } else {
        format!("\"id\":\"{id}\",")
    };
    let cwd = cwd.to_string_lossy().replace('\\', "/");
    format!(
        "{{\"type\":\"assistant\",\"timestamp\":\"{ts}\",\"gitBranch\":\"{rama}\",\"cwd\":\"{cwd}\",\"message\":{{{id}\"usage\":{{\"input_tokens\":{e},\"cache_creation_input_tokens\":{cw},\"cache_read_input_tokens\":{cr},\"output_tokens\":{s}}}}}}}\n"
    )
}

/// Las filas de `## Coste` de un `tarea.md` (las que siguen a su cabecera).
fn filas_de_coste(md: &str) -> Vec<String> {
    md.split("\n## Coste\n")
        .nth(1)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.starts_with("| 2"))
        .map(str::to_owned)
        .collect()
}

/// TASK-172b C1 y C2: `pausa --sesion <id>` con una transcripcion sintetica
/// (en el `CLAUDE_CONFIG_DIR` de la fixture) registra en `## Coste` una
/// fila `sesion:<id>` de 11 columnas con lo de la ventana de la tarea (no
/// lo de antes del `start`, de otra rama ni de otro repo) y suma
/// `tokens_implementacion` en el mismo `tarea.md`; `reanudar` dice
/// `coste=`. Pausar otra vez con la misma transcripcion no anade nada; con
/// mas (ya en pausa), solo la diferencia como `sesion:dif:<id>`. Sin
/// transcripcion de esa sesion, la pausa se hace y dice `coste-no-medido`.
#[test]
fn c22_pausa_registra_el_coste_de_la_sesion_y_reanudar_lo_dice() {
    let f = Fixture::nueva("ciclo-c22");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    // El `start` en un instante fijo del pasado: la ventana va de ahi a la
    // pausa.
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    let fila = md.lines().find(|l| l.contains(" | start | ")).unwrap();
    let fecha = fila.split('|').nth(1).unwrap().trim().to_owned();
    editar(
        &f,
        &a,
        "TASK-001",
        &format!("| {fecha} | start |"),
        "| 2026-01-01T00:00:00Z | start |",
    );
    let wt = worktree(&a, "TASK-001");
    let sesion = "c22-sesion-sintetica";
    let claude = f.raiz.join("claude");
    let proyecto = claude.join("projects").join("proyecto");
    std::fs::create_dir_all(&proyecto).unwrap();
    let transcripcion = proyecto.join(format!("{sesion}.jsonl"));
    let en = "2026-01-01T00:10:00.000Z";
    let mut t = String::new();
    t += &linea_transcripcion("m1", en, RAMA_UNO, &wt, [1, 1, 1, 1]);
    t += &linea_transcripcion("m1", en, RAMA_UNO, &wt, [10, 200, 3000, 40]);
    t += &linea_transcripcion("", en, RAMA_UNO, &a, [1, 0, 0, 0]);
    t += &linea_transcripcion("m2", "2025-12-31T23:59:59Z", RAMA_UNO, &wt, [9000, 0, 0, 0]);
    t += &linea_transcripcion("m3", en, "otra-rama", &wt, [9000, 0, 0, 0]);
    t += &linea_transcripcion(
        "m4",
        en,
        RAMA_UNO,
        &f.raiz.join("otro-repo"),
        [9000, 0, 0, 0],
    );
    std::fs::write(&transcripcion, &t).unwrap();
    let con_claude = || {
        let mut e = f.entorno_ssh();
        e.push(("CLAUDE_CONFIG_DIR".into(), claude.clone().into_os_string()));
        e
    };
    let pausa = |args: &[&str]| salida(&lanzar(&a, con_claude(), args));

    let (c, out) = pausa(&["pausa", "TASK-001", "--sesion", sesion]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "coste-sumado"), Some("3251"), "{out}");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(md.contains("\ntokens_implementacion: 3251\n"), "{md}");
    assert!(
        md.contains("\n## Coste\n\n| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n|---|---|---|---|---|---|---|---|---|---|---|\n"),
        "{md}"
    );
    let filas = filas_de_coste(&md);
    assert_eq!(filas.len(), 1, "{md}");
    assert!(
        filas[0].ends_with(&format!(
            " | implementacion | sesion:{sesion} | 11 | 200 | 3000 | 40 | - | 3251 | - | - |"
        )),
        "{md}"
    );
    assert_eq!(filas[0].split('|').count(), 13, "{md}");

    let md = f.publicado(&bare, "TASK-001/tarea.md");
    let ops = md
        .lines()
        .find_map(|l| l.strip_prefix("tokens_operaciones_git: "))
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    // F8-2: `coste=` es tokens_total (5 fases); incluye operaciones_git.
    let (c, out) = tc2(&f, &a, &["reanudar", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(
        valor(&out, "coste"),
        Some((3251u64 + ops).to_string()).as_deref(),
        "{out}"
    );

    // Otra pausa con la misma transcripcion: nada nuevo.
    let (c, out) = pausa(&["pausa", "TASK-001", "--sesion", sesion]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "coste-sumado"), Some("0"), "{out}");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert_eq!(filas_de_coste(&md).len(), 1, "{md}");
    assert!(md.contains("\ntokens_implementacion: 3251\n"), "{md}");

    // Ya en pausa, la transcripcion crecio: solo la diferencia.
    t += &linea_transcripcion("m5", en, RAMA_UNO, &wt, [0, 0, 100, 5]);
    std::fs::write(&transcripcion, &t).unwrap();
    let (c, out) = pausa(&["pausa", "--sesion", sesion, "TASK-001"]);
    assert_eq!(c, Some(2), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("id-invalido"), "{out}");
    let (c, out) = pausa(&["pausa", "TASK-001", "--sesion", sesion]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "coste-sumado"), Some("105"), "{out}");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(md.contains("\ntokens_implementacion: 3356\n"), "{md}");
    let filas = filas_de_coste(&md);
    assert_eq!(filas.len(), 2, "{md}");
    assert!(
        filas[1].ends_with(&format!(
            " | implementacion | sesion:dif:{sesion} | 0 | 0 | 100 | 5 | - | 105 | - | - |"
        )),
        "{md}"
    );

    // Otra sesion sin transcripcion: la pausa sigue, sin cifra.
    let p = f.punta(&bare);
    let (c, out) = pausa(&["pausa", "TASK-001", "--sesion", "no-existe"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "coste-no-medido"), Some("sin-fuente"), "{out}");
    assert_eq!(valor(&out, "coste-sumado"), None, "{out}");
    assert_eq!(f.punta(&bare), p);
    let (c, out) = pausa(&["pausa", "TASK-001", "--sesion"]);
    assert_eq!((c, out.as_str()), (Some(2), "pausa uso motivo=sin-sesion"));
}

/// T3 de TASK-294 (criterio 1): con el remoto bare y un `CLAUDE_CONFIG_DIR`
/// sintetico, lanzada como agente, `rellenar-coste --simular` cuenta la
/// tarea terminada sin coste y su subagente sin publicar nada; la orden la
/// rellena en un commit (fila `agente:` con la fecha del `finish`, sin fila
/// de transicion nueva) y repetirla no encuentra candidatas. Una opcion
/// desconocida es `uso`.
#[test]
fn t294_rellenar_coste_simula_rellena_y_no_repite() {
    let f = Fixture::nueva("ciclo-t294");
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"]],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["start", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    // Terminada, con un `finish` dentro de una hora (el subagente arranca
    // ahora, entre el `start` y el cierre).
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    let fila = md.lines().find(|l| l.contains(" | start | ")).unwrap();
    let cierre = tc2::fecha::instante(tc2::fecha::ahora() + 3600);
    editar(
        &f,
        &a,
        "TASK-001",
        fila,
        &format!("{fila}\n| {cierre} | finish | manual | persona | 0.1 |"),
    );
    editar(
        &f,
        &a,
        "TASK-001",
        "estado: \"en-curso\"",
        "estado: \"terminada\"",
    );
    let claude = f.raiz.join("claude");
    comun::terminar::subagente(&claude, "t1", "Revisar la TASK-001", &a, [4, 3, 2, 1]);
    comun::terminar::subagente(&claude, "t2", "Revisar la TASK-002", &a, [400, 0, 0, 0]);
    let con_claude = |args: &[&str]| {
        let mut e = f.entorno_ssh();
        e.push(("CLAUDE_CONFIG_DIR".into(), claude.clone().into_os_string()));
        salida(&lanzar(&a, e, args))
    };

    let (c, out) = con_claude(&["rellenar-coste", "--otra"]);
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "rellenar-coste uso motivo=argumentos-de-mas")
    );

    let antes = f.punta(&bare);
    let (c, out) = con_claude(&["rellenar-coste", "--simular"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(
        out.starts_with("rellenar-coste ok candidatas=1 simulado=si con-agentes=1 agentes=1"),
        "{out}"
    );
    assert_eq!(f.punta(&bare), antes);

    let md_antes = f.publicado(&bare, "TASK-001/tarea.md");
    let (c, out) = con_claude(&["rellenar-coste"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("rellenar-coste ok candidatas=1 "), "{out}");
    assert_eq!(valor(&out, "rellenadas"), Some("1"), "{out}");
    assert_eq!(valor(&out, "agentes"), Some("1"), "{out}");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(md.contains("\ntokens_implementacion: 10\n"), "{md}");
    assert!(
        md.contains(&format!(
            "| {cierre} | implementacion | agente:t1 | 4 | 3 | 2 | 1 | - | 10 | - | - |\n"
        )),
        "{md}"
    );
    assert!(!md.contains("agente:t2"), "{md}");
    assert!(md.contains("| agente:t1 | claude-opus-5-5 |\n"), "{md}");
    let transiciones = |t: &str| {
        let s = t.split("\n## Transiciones\n").nth(1).unwrap_or_default();
        s.split("\n## ").next().unwrap_or_default().to_owned()
    };
    assert_eq!(transiciones(&md), transiciones(&md_antes));

    let despues = f.punta(&bare);
    let (c, out) = con_claude(&["rellenar-coste"]);
    assert_eq!(
        (c, out.as_str()),
        (Some(0), "rellenar-coste sin-cambios candidatas=0")
    );
    assert_eq!(f.punta(&bare), despues);
}
