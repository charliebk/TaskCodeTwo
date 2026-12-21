//! F11-2 (TASK-130): `tc2 panel --json`, los datos del panel en el contrato v1
//! del ADR F11-1. Repos reales en una carpeta temporal ([`Fixture`]).
//!
//! La paridad con el panel de Topoplanet (criterio 2) se ejecuta sobre una
//! copia congelada que no vive en este repo; ver [`paridad_con_topoplanet`].

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use comun::tareas::{BASE, CABECERA, tarea_con, terminada};
use comun::{Fixture, correr, escribir, instantanea};
use serde_json::Value;
use tc2::tarea::{Asignado, Cuerpo, Tarea};

const ROADMAP: &str =
    "# Roadmap\n\n<!-- manual:inicio -->\n### H2 — Antes\n### H1 — Despues\n<!-- manual:fin -->\n";

/// Un commit de la rama de estado de prueba: ficheros y mensaje.
type Commit<'a> = (&'a [(String, String)], &'a str);

/// Crea la rama de estado local de `repo` (sin remoto) con `commits`, cada
/// uno con el autor «Intruso <intruso@example.org>» (distinto de quien lo
/// cierra: el panel no puede sacar de ahi ni el login ni el correo), y vuelve
/// a `develop`.
fn rama_de_estado(f: &Fixture, repo: &Path, commits: &[Commit<'_>]) {
    f.crudo(repo, &["checkout", "-q", "--orphan", "taskcodetwo/tareas"]);
    f.crudo(repo, &["rm", "-rf", "-q", "--ignore-unmatch", "."]);
    for (ficheros, mensaje) in commits {
        for (ruta, texto) in *ficheros {
            escribir(repo, ruta, texto);
        }
        f.crudo(repo, &["add", "-A"]);
        f.crudo(
            repo,
            &[
                "-c",
                "user.name=Intruso",
                "-c",
                "user.email=intruso@example.org",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                mensaje,
            ],
        );
    }
    f.crudo(repo, &["checkout", "-q", "-f", "develop"]);
}

fn persona(id: u64, login: &str) -> Asignado {
    Asignado::persona(id, login).unwrap()
}

/// Una terminada con filas de solo dia en `## Transiciones` (sin minutos).
fn terminada_de_solo_dia(id: &str, sprint: u32) -> (String, String) {
    let mut t = Tarea::nueva(id, &format!("Hecha {id}"), "2026-10-01");
    "terminada".clone_into(&mut t.estado);
    t.sprint = sprint;
    let cuerpo = format!(
        "## Objetivo\n\nHecha.\n\n{CABECERA}| 2026-10-02 | start | manual | persona | 0.1 |\n| 2026-10-04 | finish | manual | persona | 0.1 |\n"
    );
    (format!("{id}/tarea.md"), t.escribir(&Cuerpo::leer(&cuerpo)))
}

/// Las tareas del escenario: ver [`escenario`].
fn tareas_del_escenario() -> Vec<(String, String)> {
    let (r1, t1) = terminada("TASK-001", 0, 30, "- [x] hecho", |t| {
        t.sprint = 1;
        t.asignado_a = Some(persona(1001, "ana"));
        t.tokens_implementacion = Some(1234);
    });
    vec![
        (r1, t1),
        (
            "TASK-002/tarea.md".to_owned(),
            tarea_con(
                "TASK-002",
                2,
                "planificada",
                &["TASK-001", "TASK-003"],
                |_| {},
            ),
        ),
        (
            "TASK-003/tarea.md".to_owned(),
            tarea_con("TASK-003", 1, "en-curso", &[], |_| {}),
        ),
        terminada_de_solo_dia("TASK-004", 2),
        (
            "TASK-005/tarea.md".to_owned(),
            tarea_con("TASK-005", 2, "descartada", &[], |_| {}),
        ),
    ]
}

/// Repo sin remoto con la rama de estado del escenario: cinco tareas, el
/// ROADMAP, y dos commits de `finish` con autor git «Intruso» (el primero
/// cierra TASK-004 de beto y TASK-001 de ana en el mismo mensaje; antes, un
/// `finish` de TASK-002, que no esta terminada, y un `review` de beto sobre
/// TASK-001; despues, una `pausa` de beto sobre TASK-001 y un segundo
/// `finish` de TASK-004 por ana).
fn escenario(f: &Fixture) -> PathBuf {
    let repo = f.repo_sin_remoto("escenario");
    let mut ficheros = tareas_del_escenario();
    ficheros.push(("ROADMAP.md".to_owned(), ROADMAP.to_owned()));
    rama_de_estado(
        f,
        &repo,
        &[
            (&ficheros, "estado: new\n\nOperacion: new|todo\n"),
            (
                &[],
                "estado: finish\n\nOperacion: finish|TASK-002|1001|ana|1790845200\n",
            ),
            // Una operacion anterior al cierre, de otra persona (no es finish).
            (
                &[],
                "estado: review\n\nOperacion: review|TASK-001|1002|beto|1790845250\n",
            ),
            (
                &[],
                "estado: finish\n\nOperacion: finish|TASK-004|1002|beto|1790845300\nOperacion: finish|TASK-001|1001|ana|1790845200\n",
            ),
            // Una posterior de otra persona, y un segundo finish de TASK-004.
            (
                &[],
                "estado: otras\n\nOperacion: pausa|TASK-001|1002|beto|1790846000\nOperacion: finish|TASK-004|1001|ana|1790846100\n",
            ),
        ],
    );
    repo
}

/// `tc2 panel --json` en `dir`: la linea de contrato y su objeto `panel`.
fn panel(f: &Fixture, dir: &Path) -> (Value, String) {
    let (c, out, err) = correr(dir, f.entorno(), &["panel", "--json"]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert_eq!(out.lines().count(), 1, "{out}");
    let j: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(j["comando"], "panel");
    (j["panel"].clone(), out)
}

fn tarea_de<'a>(p: &'a Value, id: &str) -> &'a Value {
    p["tareas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == id)
        .unwrap_or_else(|| panic!("sin {id}"))
}

fn ids(p: &Value, estado: impl Fn(&str) -> bool) -> BTreeSet<String> {
    p["tareas"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| estado(t["estado"].as_str().unwrap()))
        .map(|t| t["id"].as_str().unwrap().to_owned())
        .collect()
}

/// Criterio 1: por tarea, id, titulo, hito, estado, asignado, quien la cerro,
/// dependencias, tokens por fase y fechas; lo que falta sale `null` (no 0 ni
/// una fecha inventada) y `falta` dice que dependencias impiden empezar.
#[test]
fn panel_json_da_los_campos_de_cada_tarea() {
    let f = Fixture::nueva("panel-campos");
    let repo = escenario(&f);
    let (p, _) = panel(&f, &repo);
    assert_eq!(p["version"], 1);
    assert_eq!(p["modo"], "lectura");
    assert_eq!(p["proyecto"]["formato"], "2.0");
    assert_eq!(p["proyecto"]["nombre"], "escenario");

    let t1 = tarea_de(&p, "TASK-001");
    assert_eq!(t1["titulo"], "Hecha TASK-001");
    assert_eq!(
        (t1["estado"].as_str(), t1["hito"].as_u64()),
        (Some("terminada"), Some(1))
    );
    assert_eq!(t1["asignado_a"], "@ana");
    assert_eq!(t1["cerrada_por"], "@ana");
    assert_eq!(t1["dependencias"], serde_json::json!([]));
    assert_eq!(t1["tokens"]["implementacion"], 1234);
    assert_eq!(t1["tokens"]["diseno"], Value::Null);
    assert_eq!(t1["fechas"]["alta"], "2026-10-01");
    assert_eq!(t1["fechas"]["inicio"], tc2::fecha::instante(BASE));
    assert_eq!(
        t1["fechas"]["cierre"],
        tc2::fecha::instante(BASE + 30 * 60 + 900)
    );

    // Sin nada de lo que no se sabe: `null`, nunca 0 ni fecha inventada.
    let t2 = tarea_de(&p, "TASK-002");
    assert_eq!(t2["estado"], "planificada");
    assert_eq!(t2["falta"], serde_json::json!(["TASK-003"]));
    assert_eq!(
        t2["dependencias"],
        serde_json::json!(["TASK-001", "TASK-003"])
    );
    for (k, v) in [
        (&t2["asignado_a"], "asignado_a"),
        (&t2["cerrada_por"], "cerrada_por"),
        (&t2["fechas"]["inicio"], "inicio"),
        (&t2["fechas"]["cierre"], "cierre"),
        (&t2["carril"], "carril"),
        (&t2["rama"], "rama"),
    ] {
        assert!(k.is_null(), "{v}: {k}");
    }
    for fase in [
        "diseno",
        "implementacion",
        "revision",
        "verificacion",
        "operaciones_git",
    ] {
        assert!(t2["tokens"][fase].is_null(), "{fase}");
    }

    // Una de solo dia: sin minutos, pero con inicio y cierre.
    let t4 = tarea_de(&p, "TASK-004");
    assert_eq!(t4["fechas"]["inicio"], "2026-10-02");
    assert_eq!(t4["fechas"]["cierre"], "2026-10-04");

    let estados: Vec<(&str, u64)> = p["por_estado"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x["estado"].as_str().unwrap(), x["n"].as_u64().unwrap()))
        .collect();
    assert_eq!(
        estados,
        [
            ("planificada", 1),
            ("en-diseno", 0),
            ("en-curso", 1),
            ("en-revision", 0),
            ("terminada", 2)
        ]
    );
    assert_eq!(p["en_marcha"], serde_json::json!(["TASK-003"]));
    assert_eq!(p["listas"], serde_json::json!([]));
    assert!(p["siguiente"].is_null());
    assert_eq!(p["bloqueadas"][0]["id"], "TASK-002");
    assert_eq!(p["bloqueadas"][0]["falta"], serde_json::json!(["TASK-003"]));

    // Hitos en el orden del ROADMAP (H2 antes que H1), sin contar descartadas.
    let hitos: Vec<(String, u64, u64)> = p["hitos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| {
            (
                h["codigo"].as_str().unwrap().to_owned(),
                h["total"].as_u64().unwrap(),
                h["terminadas"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(hitos, [("H2".to_owned(), 2, 1), ("H1".to_owned(), 2, 1)]);
    assert_eq!(p["hitos"][0]["titulo"], "Antes");

    // La foto de la que salen los datos.
    let rama = f.crudo(&repo, &["rev-parse", "taskcodetwo/tareas"]);
    let develop = f.crudo(&repo, &["rev-parse", "develop"]);
    assert_eq!(p["generado"]["rama_estado"], rama.trim());
    assert_eq!(p["generado"]["develop"], develop.trim());
}

/// Criterio 1: `cerrada_por` es el login de la anotacion `finish`, de todas
/// las lineas del commit (no solo la ultima), y nunca el autor ni el correo
/// del commit; una `finish` de una tarea que no esta terminada no cuenta; solo
/// cuentan las `finish` (no un `review` o una `pausa` de otra persona antes o
/// despues) y con dos del mismo ID vale la mas antigua, la del cierre real.
#[test]
fn cerrada_por_es_el_login_de_la_anotacion_y_no_el_correo() {
    let f = Fixture::nueva("panel-cierre");
    let repo = escenario(&f);
    let (p, out) = panel(&f, &repo);
    // Primera linea del mensaje (la de beto) y ultima (la de ana); el
    // segundo finish de TASK-004 (de ana) no le quita el cierre a beto.
    assert_eq!(tarea_de(&p, "TASK-004")["cerrada_por"], "@beto");
    assert_eq!(tarea_de(&p, "TASK-001")["cerrada_por"], "@ana");
    assert!(tarea_de(&p, "TASK-002")["cerrada_por"].is_null());
    for prohibido in ["example", "Intruso", "intruso", "prueba@"] {
        assert!(!out.contains(prohibido), "{prohibido} en {out}");
    }
}

/// Paridad con el panel de Topoplanet sobre las mismas tareas: su total son
/// las no descartadas, y terminadas y pendientes salen de su `estado:`
/// (`calculos.rs` y `lectura.rs` de `herramientas/panel`: una carpeta fija
/// `tareas/TASK-*/tarea.md` por tarea). Lee `<repo>/tareas/*/tarea.md` del
/// disco y lo compara con `tc2 panel --json` en `repo` (que lee la rama de
/// estado).
fn comprobar_paridad(f: &Fixture, repo: &Path) -> usize {
    let (p, _) = panel(f, repo);
    let mut total = BTreeSet::new();
    let mut terminadas = BTreeSet::new();
    for e in std::fs::read_dir(repo.join("tareas")).unwrap().flatten() {
        let nombre = e.file_name().to_string_lossy().into_owned();
        let md = e.path().join("tarea.md");
        if !nombre.starts_with("TASK-") || !md.is_file() {
            continue;
        }
        let texto = std::fs::read_to_string(&md).unwrap();
        let estado = texto
            .lines()
            .skip(1)
            .take_while(|l| *l != "---")
            .find_map(|l| l.strip_prefix("estado:"))
            .map(|v| v.trim().trim_matches(['"', '\'']).to_owned())
            .unwrap_or_default();
        if estado == "descartada" {
            continue;
        }
        total.insert(nombre.clone());
        if estado == "terminada" {
            terminadas.insert(nombre);
        }
    }
    let pendientes: BTreeSet<String> = total.difference(&terminadas).cloned().collect();
    let nuestras = |c: &dyn Fn(&str) -> bool| ids(&p, |e| e != "descartada" && c(e));
    assert_eq!(nuestras(&|_| true), total, "tareas");
    assert_eq!(nuestras(&|e| e == "terminada"), terminadas, "terminadas");
    assert_eq!(nuestras(&|e| e != "terminada"), pendientes, "pendientes");
    total.len()
}

/// Criterio 2 sobre el escenario sintetico, con una descartada que ni la
/// cuenta Topoplanet ni debe contarla el panel.
#[test]
fn paridad_con_el_recuento_de_topoplanet_en_un_escenario() {
    let f = Fixture::nueva("panel-paridad");
    let repo = escenario(&f);
    for (ruta, texto) in tareas_del_escenario() {
        escribir(&repo, &format!("tareas/{ruta}"), &texto);
    }
    assert_eq!(comprobar_paridad(&f, &repo), 4);
}

/// Criterio 2 sobre Topoplanet de verdad. Necesita una copia congelada que no
/// esta en este repo (7 MB), de modo que va `#[ignore]` y se ejecuta con
/// `TC2_COPIA_TOPOPLANET=<carpeta>`:
///
/// ```text
/// git clone --no-hardlinks <Topoplanet> <copia>
/// git -C <copia> worktree add tareas origin/taskcodetwo/tareas
/// TC2_COPIA_TOPOPLANET=<copia> cargo test -p tc2 --test panel -- --ignored paridad_con_topoplanet
/// ```
///
/// El clon deja el arbol limpio en un sha (Topoplanet solo se lee) y el
/// worktree `tareas/` es lo que lee su panel; tc2 lee la misma punta de la
/// rama de estado.
#[test]
#[ignore = "necesita la copia congelada de Topoplanet (TC2_COPIA_TOPOPLANET)"]
fn paridad_con_topoplanet() {
    let Some(copia) = std::env::var_os("TC2_COPIA_TOPOPLANET").map(PathBuf::from) else {
        panic!("falta TC2_COPIA_TOPOPLANET: ver la documentacion de este test");
    };
    let f = Fixture::nueva("panel-topoplanet");
    let n = comprobar_paridad(&f, &copia);
    assert!(n > 100, "{n} tareas: no parece Topoplanet");
}

/// Criterio 3: el mismo juego de tareas en carpetas de la 0.16 y en la rama
/// de estado de la 2.0 da las mismas tareas, con `proyecto.formato` distinto;
/// el 0.16 toma el orden de los hitos de `tareas/ROADMAP.md` y no sabe quien
/// cerro (`null`).
#[test]
fn lee_carpetas_de_la_016_y_la_rama_de_la_20() {
    let f = Fixture::nueva("panel-formatos");
    let nueva = escenario(&f);
    let (p20, _) = panel(&f, &nueva);

    let vieja = f.repo_sin_remoto("vieja");
    for (ruta, texto) in tareas_del_escenario() {
        let (id, resto) = ruta.split_once('/').unwrap();
        let carpeta = match texto
            .lines()
            .find_map(|l| l.strip_prefix("estado: "))
            .map(|e| e.trim_matches('"'))
        {
            Some("terminada") => "04-terminadas",
            Some("en-curso") => "02-en-curso",
            Some("descartada") => "05-archivadas",
            _ => "00-planificadas",
        };
        escribir(&vieja, &format!("tareas/{carpeta}/{id}/{resto}"), &texto);
    }
    escribir(&vieja, "tareas/ROADMAP.md", ROADMAP);
    f.crudo(&vieja, &["add", "-A"]);
    f.crudo(&vieja, &["commit", "-q", "-m", "tareas"]);
    let (p016, _) = panel(&f, &vieja);

    assert_eq!(p016["proyecto"]["formato"], "0.16");
    assert_eq!(p20["proyecto"]["formato"], "2.0");
    // Misma gente: la descartada de 05-archivadas no se lee en la 0.16.
    let basicas = |p: &Value| -> Vec<(String, String, Value)> {
        p["tareas"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t["estado"] != "descartada")
            .map(|t| {
                (
                    t["id"].as_str().unwrap().to_owned(),
                    t["estado"].as_str().unwrap().to_owned(),
                    t["dependencias"].clone(),
                )
            })
            .collect()
    };
    assert_eq!(basicas(&p016), basicas(&p20));
    assert_eq!(basicas(&p016).len(), 4);
    // El orden de hitos sale de `tareas/ROADMAP.md`, no del por defecto.
    let codigos = |p: &Value| -> Vec<String> {
        p["hitos"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| h["codigo"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(codigos(&p016), ["H2", "H1"]);
    assert_eq!(p016["hitos"][0]["titulo"], "Antes");
    // En la 0.16 no se lee quien cerro, y la foto es la de `develop`.
    assert!(tarea_de(&p016, "TASK-001")["cerrada_por"].is_null());
    assert!(p016["generado"]["rama_estado"].is_null());
    assert_eq!(
        p016["generado"]["develop"],
        f.crudo(&vieja, &["rev-parse", "develop"]).trim()
    );
}

/// Criterio 3: con rama de estado y restos `tareas/0N-*` en `develop`, se lee
/// solo la rama (sin mezclar) y se avisa.
#[test]
fn rama_de_estado_con_restos_de_la_016_avisa_y_no_mezcla() {
    let f = Fixture::nueva("panel-mixto");
    let repo = f.repo_sin_remoto("mixto");
    escribir(
        &repo,
        "tareas/04-terminadas/TASK-009/tarea.md",
        &tarea_con("TASK-009", 1, "terminada", &[], |_| {}),
    );
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "restos"]);
    let ficheros = tareas_del_escenario();
    rama_de_estado(
        &f,
        &repo,
        &[(&ficheros, "estado: new\n\nOperacion: new|todo\n")],
    );
    let (p, _) = panel(&f, &repo);
    assert_eq!(p["proyecto"]["formato"], "2.0");
    assert!(
        p["tareas"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["id"] != "TASK-009")
    );
    let avisos: Vec<&str> = p["avisos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["codigo"].as_str().unwrap())
        .collect();
    assert!(avisos.contains(&"restos_016"), "{avisos:?}");
    // Sin restos, sin aviso.
    let f2 = Fixture::nueva("panel-sin-restos");
    let (p, _) = panel(&f2, &escenario(&f2));
    assert!(
        p["avisos"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| a["codigo"] != "restos_016")
    );
}

/// El panel solo lee: ni el arbol de trabajo ni `.git` cambian.
#[test]
fn panel_no_escribe_nada() {
    let f = Fixture::nueva("panel-solo-lectura");
    let repo = escenario(&f);
    let antes = instantanea(&repo, &[]);
    for _ in 0..2 {
        panel(&f, &repo);
    }
    let despues = instantanea(&repo, &[]);
    assert_eq!(antes, despues);
}

/// Sin `--json` (la pagina llega con F11-4) y con argumentos de mas, `uso`.
#[test]
fn panel_sin_json_o_con_argumentos_es_uso() {
    let f = Fixture::nueva("panel-uso");
    let repo = escenario(&f);
    for (args, motivo) in [
        (vec!["panel"], "solo-json"),
        (vec!["panel", "--json", "x"], "argumentos-de-mas"),
    ] {
        let (c, out, err) = correr(&repo, f.entorno(), &args);
        assert_eq!(c, Some(2), "{out}{err}");
        assert!(
            out.contains(&format!("motivo={motivo}")) || out.contains(motivo),
            "{out}"
        );
        assert!(err.contains("panel --json"), "{err}");
    }
}

/// `generado.develop` cae a `HEAD` cuando no hay `develop` (ADR: «develop (o
/// `HEAD`)»), como en la 0.16.
#[test]
fn generado_develop_cae_a_head_sin_develop() {
    let f = Fixture::nueva("panel-sin-develop");
    let repo = escenario(&f);
    f.crudo(&repo, &["branch", "-m", "develop", "main"]);
    let (p, _) = panel(&f, &repo);
    let head = f.crudo(&repo, &["rev-parse", "HEAD"]);
    assert_eq!(p["generado"]["develop"], head.trim());
    assert!(p["generado"]["rama_estado"].is_string());
}
