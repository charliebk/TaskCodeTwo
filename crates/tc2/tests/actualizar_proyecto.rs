//! `tc2 actualizar --simular` (F9-1, TASK-063a) con el binario real sobre un
//! repo de la 0.16 pequeno: el plan como dato, sin tocar nada.
//!
//! Las copias de ToolsaWeb y OpenDockTrading se prueban a mano (TASK-171:
//! son datos de prueba, no viven en el repo); este test es lo que corre en CI.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use comun::{Fixture, correr, escribir};
use serde_json::Value;

/// Un `tarea.md` de la 0.16 con `cuerpo` detras del frontmatter.
fn tarea_016(id: &str, cuerpo: &str) -> String {
    format!(
        "---\nid: {id}\ntitulo: \"Uno\"\ntipo: feature\nsprint: 1\netiquetas: []\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: planificada\nplan_aprobado: false\nrama: feature/x\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: []\n---\n## Objetivo\n\nUno.\n{cuerpo}"
    )
}

/// Repo de la 0.16: una planificada, una en curso, dos archivadas (con y sin
/// `## Descartada`) y la config plana.
fn repo(f: &Fixture) -> PathBuf {
    let repo = f.repo_sin_remoto("repo-016");
    escribir(
        &repo,
        "tareas/00-planificadas/TASK-001/tarea.md",
        &tarea_016("TASK-001", ""),
    );
    escribir(
        &repo,
        "tareas/02-en-curso/TASK-002/tarea.md",
        &tarea_016("TASK-002", ""),
    );
    escribir(
        &repo,
        "tareas/05-archivadas/TASK-003/tarea.md",
        &tarea_016(
            "TASK-003",
            "\n## Descartada (2026-11-02)\n\nLa cubre la TASK-001.\nSin mas.\n\nOtro parrafo.\n",
        ),
    );
    escribir(
        &repo,
        "tareas/05-archivadas/TASK-004/tarea.md",
        &tarea_016("TASK-004", ""),
    );
    // MEN-1 de la ronda 1: los otros estados a medias, una tarea ilegible y
    // el mismo ID en dos carpetas (MEN-3).
    escribir(
        &repo,
        "tareas/01-en-diseno/TASK-005/tarea.md",
        &tarea_016("TASK-005", ""),
    );
    escribir(
        &repo,
        "tareas/03-en-revision/TASK-006/tarea.md",
        &tarea_016("TASK-006", ""),
    );
    escribir(
        &repo,
        "tareas/00-planificadas/TASK-007/tarea.md",
        "no es una tarea\n",
    );
    // MEN-6 de la ronda 2: repetida e ilegible, un solo `aviso`.
    escribir(&repo, "tareas/04-terminadas/TASK-007/tarea.md", "tampoco\n");
    escribir(
        &repo,
        "tareas/04-terminadas/TASK-001/tarea.md",
        &tarea_016("TASK-001", ""),
    );
    // `formato` de la 0.16 no da una segunda accion (MEN-2 de la ronda 1).
    escribir(
        &repo,
        ".taskcode/config.yml",
        "# comentario: con dos puntos\nmodo_flujo: automatico\ncomando_verificacion: cargo test\ntimeout_verificacion: 60\nformato: 1\n",
    );
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "tareas"]);
    repo
}

/// Todos los ficheros de `dir` (con `.git`) y su contenido.
fn instantanea(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut m = BTreeMap::new();
    let mut pila = vec![dir.to_path_buf()];
    while let Some(d) = pila.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                pila.push(p);
            } else {
                m.insert(p.clone(), std::fs::read(&p).unwrap());
            }
        }
    }
    m
}

/// C1 y C2 de TASK-063a: el plan lista cada tarea `de -> a`, las archivadas
/// a `descartada` con el motivo de `## Descartada` (o «a pedir»), la config
/// antes y despues y las precondiciones; no cambia ni un byte (con `.git`)
/// y dos llamadas dan el mismo plan.
#[test]
fn simular_lista_el_plan_sin_tocar_nada() {
    let f = Fixture::nueva("actualizar-simular");
    let repo = repo(&f);
    // Mismo contenido y otra fecha: un `git status` con cerrojos opcionales
    // refrescaria el indice (lo escribiria); `--simular` no debe.
    let fichero = std::fs::File::options()
        .write(true)
        .open(repo.join("tareas/00-planificadas/TASK-001/tarea.md"))
        .unwrap();
    fichero
        .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(120))
        .unwrap();
    drop(fichero);
    let antes = instantanea(&repo);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert_eq!(instantanea(&repo), antes, "--simular ha escrito");
    let (_, otra, _) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(otra, out);
    for esperado in [
        "accion ruta=tareas/00-planificadas/TASK-001 clase=tarea dueno=taskcode-0.16 decision=mover a=TASK-001 estado=planificada claves-retiradas=2\n",
        "accion ruta=tareas/02-en-curso/TASK-002 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=tarea-a-medias estado=en-curso\n",
        "decision=descartar a=TASK-003 estado=descartada claves-retiradas=2 motivo=La%20cubre%20la%20TASK-001.%20Sin%20mas.\n",
        "decision=descartar a=TASK-004 estado=descartada claves-retiradas=2 motivo=a-pedir\n",
        "accion ruta=.taskcode/config.yml#modo_flujo clase=config dueno=taskcode-0.16 decision=conservar\n",
        "accion ruta=.taskcode/config.yml#comando_verificacion clase=config dueno=taskcode-0.16 decision=renombrar a=verificacion.comando\n",
        "accion ruta=.taskcode/config.yml#timeout_verificacion clase=config dueno=taskcode-0.16 decision=renombrar a=perfiles.completa.timeout\n",
        "accion ruta=tareas/01-en-diseno/TASK-005 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=tarea-a-medias estado=en-diseno\n",
        "accion ruta=tareas/03-en-revision/TASK-006 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=tarea-a-medias estado=en-revision\n",
        "decision=mover a=TASK-007 estado=planificada claves-retiradas=0 aviso=ilegible\n",
        "accion ruta=tareas/04-terminadas/TASK-001 clase=tarea dueno=taskcode-0.16 decision=mover a=TASK-001 estado=terminada claves-retiradas=2 aviso=id-repetido\n",
        "accion ruta=.taskcode/config.yml#formato clase=config dueno=taskcode-0.16 decision=anadir valor=2\n",
        "accion ruta=taskcodetwo/tareas clase=rama-de-estado dueno=taskcode-0.16 decision=crear\n",
        "clase=marcador dueno=taskcode-0.16 decision=ausente\n",
        "decision=mover a=TASK-007 estado=terminada claves-retiradas=0 aviso=ilegible,id-repetido\n",
        "actualizar ok simulado=si tareas=9 descartadas=2 claves-retiradas=14 precondiciones=3 plan=",
    ] {
        assert!(out.contains(esperado), "falta {esperado:?} en\n{out}");
    }
    assert_eq!(out.matches("config.yml#formato").count(), 1, "{out}");
    assert!(!out.contains("ruta=tareas/00-planificadas/TASK-001 clase=tarea dueno=taskcode-0.16 decision=mover a=TASK-001 estado=planificada claves-retiradas=2 aviso"), "{out}");
    assert!(!out.contains("arbol-sucio"), "{out}");

    // Arbol sucio: precondicion; el plan cambia de hash y sigue sin escribir.
    escribir(&repo, "nuevo.txt", "x");
    let antes = instantanea(&repo);
    let (c, sucio, _) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0));
    assert_eq!(instantanea(&repo), antes);
    assert!(
        sucio.contains("clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=arbol-sucio ficheros=1\n"),
        "{sucio}"
    );
    let plan = |s: &str| s.rsplit("plan=").next().map(str::trim).map(str::to_owned);
    assert_ne!(plan(&sucio), plan(&out));
}

/// C3 de TASK-063a: `--json` da una linea JSON por accion y la final.
#[test]
fn simular_en_json() {
    let f = Fixture::nueva("actualizar-simular-json");
    let repo = repo(&f);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular", "--json"]);
    assert_eq!(c, Some(0), "{out}{err}");
    let lineas: Vec<Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lineas[0]["accion"]["clase"], "tarea");
    let fin = lineas.last().unwrap();
    assert_eq!(fin["claves"]["tareas"], "9");
    assert_eq!(fin["claves"]["simulado"], "si");

    // MEN-1 de la ronda 1: una migracion a medias deja el marcador.
    escribir(&repo, ".git/taskcodetwo/actualizar/previo.json", "{}");
    let (_, out, _) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert!(
        out.contains("clase=marcador dueno=taskcode-0.16 decision=presente\n"),
        "{out}"
    );
}

/// C2 de TASK-063a: con `formato: 2` no hay nada que migrar; sin
/// `--simular`, uso (aplicar es de F9-2); `--cli` sigue en la
/// autoactualizacion (C4).
#[test]
fn ya_migrado_uso_y_cli() {
    let f = Fixture::nueva("actualizar-simular-formato-2");
    let repo = repo(&f);
    escribir(&repo, ".taskcode/config.yml", "---\nformato: 2\n");
    f.crudo(&repo, &["commit", "-q", "-am", "formato 2"]);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.starts_with("actualizar sin-cambios simulado=si formato=2 plan="),
        "{out}"
    );
    assert_eq!(out.lines().count(), 1, "{out}");

    // IMP-1 de la ronda 1: una config de la 2.0 que no vale, o de un formato
    // mas nuevo, no se planifica como de la 0.16: se rechaza.
    for (config, motivo) in [
        ("---\nformato: 3\n", "formato-nuevo"),
        (
            "---\nformato: 2\nclave_que_no_existe: 1\n",
            "config-invalida",
        ),
        ("---\nformato: [\n", "yaml"),
    ] {
        escribir(&repo, ".taskcode/config.yml", config);
        f.crudo(&repo, &["commit", "-q", "-am", motivo]);
        let (c, out, _) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
        assert_eq!(
            (c, out.as_str()),
            (
                Some(3),
                format!("actualizar rechazada motivo={motivo}\n").as_str()
            ),
            "{config}"
        );
    }

    let (c, out, _) = correr(&repo, f.entorno(), &["actualizar"]);
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "actualizar uso motivo=sin-simular\n")
    );
    let (c, out, _) = correr(&repo, f.entorno(), &["actualizar", "--simular", "de-mas"]);
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "actualizar uso motivo=argumentos\n")
    );
    let (_, out, _) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--cli", "--version", "x"],
    );
    assert!(out.contains("motivo=version-invalida"), "{out}");
}
