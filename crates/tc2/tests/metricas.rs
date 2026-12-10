//! F8-1 parte a (TASK-058a): `tc2 metricas`. Paridad con `taskctl metricas`
//! sobre un corpus sintetico de la 0.16 (el fixture lo genera
//! `fixtures/metricas/generar-paridad.py` con el `taskctl` del PATH;
//! `python -I -B generar-paridad.py --comprobar` dice si sigue igual byte a
//! byte; aqui no hace falta ni Python ni taskctl) y la orden con el binario
//! real sobre un repo de la 0.16 sin rama de estado.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::{Fixture, con_pares, correr, escribir};
use serde_json::Value;
use tc2::metricas::{FASES_TOKENS, Fila, GrupoVersion, con_hallazgos, fila, por_version};
use tc2::tarea;

const FIXTURE: &str = include_str!("fixtures/metricas/paridad-taskctl-metricas.json");

/// Las filas del corpus del fixture, por la API publica (sin E/S).
fn filas_del_fixture(v: &Value) -> Vec<Fila> {
    v["tareas"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(id, t)| {
            let doc =
                tarea::leer(t["tarea"].as_str().unwrap()).unwrap_or_else(|e| panic!("{id}: {e}"));
            let informes: Vec<&str> = t["revision"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_str().unwrap())
                .collect();
            let f = fila("corpus", &doc, &informes);
            let textos: Vec<Option<String>> = informes
                .iter()
                .map(|_| {
                    Some("# Informe de revision\n\nVeredicto: cambios solicitados\n".to_owned())
                })
                .collect();
            con_hallazgos(f, &doc, &informes, &textos)
        })
        .collect()
}

fn hallazgos_json(v: &Value) -> [u32; 4] {
    let o = v.as_object().unwrap();
    [
        o["CRITICO"].as_u64().unwrap() as u32,
        o["IMPORTANTE"].as_u64().unwrap() as u32,
        o["MENOR"].as_u64().unwrap() as u32,
        o["desconocida"].as_u64().unwrap() as u32,
    ]
}

/// Lo que dijo taskctl de una duracion: minutos, o `dia` (taskctl la dio en
/// dias enteros) o `null`; las dos ultimas son «sin dato» aqui.
fn minutos(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn opcion_u64(v: &Value) -> Option<u64> {
    v.as_u64()
}

/// Criterio 1 (paridad exacta): por tarea, diseno, curso, revision,
/// rondas y tokens como la tabla de `taskctl metricas --tokens` (y el total
/// es su suma); por version, el orden, n, las revisadas, las rondas medias y
/// los tokens (suma, con dato y media) como `porVersion` de `taskctl
/// metricas --json --por-version`, con el grupo sin version aparte.
#[test]
fn paridad_con_taskctl_metricas() {
    let v: Value = serde_json::from_str(FIXTURE).unwrap();
    let filas = filas_del_fixture(&v);
    let esperadas = v["filas"].as_object().unwrap();
    assert_eq!(filas.len(), esperadas.len());
    for f in &filas {
        let e = &esperadas[&f.id];
        let mias = [f.diseno_min, f.curso_min, f.revision_min];
        for (k, mia) in ["diseno", "curso", "revision"].iter().zip(mias) {
            assert_eq!(mia, minutos(&e[k]), "{} {k}", f.id);
        }
        if let [Some(a), Some(b), Some(c)] = mias {
            assert_eq!(f.total_min, Some(a + b + c), "{} total", f.id);
        }
        assert_eq!(
            f.rondas.map(u64::from),
            opcion_u64(&e["rondas"]),
            "{} rondas",
            f.id
        );
        // La 0.16 solo tenia 3 fases; F8-2 anade verificacion y
        // operaciones_git (sin dato en la muestra).
        let mut tok: Vec<Option<u64>> = e["tokens"]
            .as_array()
            .unwrap()
            .iter()
            .map(opcion_u64)
            .collect();
        while tok.len() < FASES_TOKENS.len() {
            tok.push(None);
        }
        assert_eq!(f.tokens.to_vec(), tok, "{} tokens", f.id);
    }
    // La tarea de filas de solo dia: taskctl da dias; aqui, sin dato.
    let dias = filas.iter().find(|f| f.id == "TASK-007").unwrap();
    assert_eq!(esperadas["TASK-007"]["diseno"], "dia");
    assert_eq!(dias.total_min, None);

    let pv = &v["por_version"];
    let grupos = por_version(&filas);
    let mut ts: Vec<&Value> = pv["versiones"].as_array().unwrap().iter().collect();
    if pv["sinVersion"]["n"].as_u64().unwrap() > 0 {
        ts.push(&pv["sinVersion"]);
    }
    let nombres = |g: &[GrupoVersion]| -> Vec<Option<String>> {
        g.iter().map(|x| x.version.clone()).collect()
    };
    let suyas: Vec<Option<String>> = ts
        .iter()
        .map(|g| g["version"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(nombres(&grupos), suyas);
    let terminadas: usize = grupos.iter().map(|g| g.n).sum();
    assert_eq!(terminadas as u64, pv["terminadas"].as_u64().unwrap());
    for (g, t) in grupos.iter().zip(&ts) {
        let nombre = format!("{:?}", g.version);
        assert_eq!(g.n as u64, t["n"].as_u64().unwrap(), "{nombre} n");
        assert_eq!(
            g.con_revision as u64,
            t["conRevision"].as_u64().unwrap(),
            "{nombre} con revision"
        );
        assert_eq!(g.rondas_media, t["rondasMedia"].as_f64(), "{nombre} rondas");
        // El fixture de la 0.16 solo trae las 3 fases originales.
        for (i, k) in FASES_TOKENS.iter().enumerate().take(3) {
            let c = &t["tokens"][k];
            assert_eq!(
                g.tokens[i].suma,
                c["suma"].as_u64().unwrap(),
                "{nombre} {k} suma"
            );
            assert_eq!(
                g.tokens[i].con_dato as u64,
                c["conDato"].as_u64().unwrap(),
                "{nombre} {k} con dato"
            );
            assert_eq!(g.tokens[i].media, c["media"].as_f64(), "{nombre} {k} media");
        }
        for (i, k) in FASES_TOKENS.iter().enumerate().skip(3) {
            assert_eq!(g.tokens[i].con_dato, 0, "{nombre} {k} sin dato en 0.16");
        }
        assert_eq!(
            g.aprobadas_primera as u64,
            t["aprobadasPrimera"].as_u64().unwrap(),
            "{nombre} aprobadas primera"
        );
        assert_eq!(
            g.pct_aprobada_primera,
            t["pctAprobadaPrimera"].as_f64(),
            "{nombre} pct primera"
        );
        assert_eq!(
            g.con_hallazgos as u64,
            t["conHallazgos"].as_u64().unwrap(),
            "{nombre} con hallazgos"
        );
        assert_eq!(
            g.sin_tabla_hallazgos as u64,
            t["sinTablaHallazgos"].as_u64().unwrap(),
            "{nombre} sin tabla"
        );
        assert_eq!(
            g.hallazgos_por_severidad,
            hallazgos_json(&t["hallazgosPorSeveridad"]),
            "{nombre} severidad"
        );
    }
    // El corpus cubre lo que importa: la reabierta va con su ultimo finish
    // (0.16.1 tiene 3 y 0.14.0, 2) y hay grupo sin version.
    let de = |v: &str| {
        grupos
            .iter()
            .find(|g| g.version.as_deref() == Some(v))
            .unwrap()
            .n
    };
    assert_eq!((de("0.14.0"), de("0.16.1")), (2, 3));
    assert!(grupos.last().unwrap().version.is_none());
}

/// Un repo de la 0.16 sin rama de estado: una tarea terminada con informes
/// de dos rondas en `develop`.
fn repo_016(f: &Fixture) -> std::path::PathBuf {
    let repo = f.repo_sin_remoto("repo-016");
    let v: Value = serde_json::from_str(FIXTURE).unwrap();
    let t = v["tareas"]["TASK-001"]["tarea"].as_str().unwrap();
    escribir(&repo, "tareas/04-terminadas/TASK-001/tarea.md", t);
    escribir(
        &repo,
        "tareas/04-terminadas/TASK-001/revision/informe-revision-2-x.md",
        "# Informe\n",
    );
    escribir(&repo, "tareas/05-archivadas/TASK-002/tarea.md", t);
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "tareas"]);
    repo
}

/// El proyecto es la raiz del repo: desde una subcarpeta se rotula con el
/// nombre del repo, y el mismo repo pasado dos veces (por su raiz y por una
/// subcarpeta) se lee una sola vez.
#[test]
fn proyecto_por_la_raiz_y_repos_repetidos() {
    let f = Fixture::nueva("metricas-raiz");
    let repo = repo_016(&f);
    let sub = repo.join("tareas");
    let (c, out, err) = correr(&sub, f.entorno(), &["metricas", "--json"]);
    assert_eq!(c, Some(0), "{out}{err}");
    let j: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(j["claves"]["proyectos"], serde_json::json!(["repo-016"]));
    let (c, out, _) = correr(
        &f.raiz,
        f.entorno(),
        &[
            "metricas",
            "--json",
            "--por-version",
            "--repo",
            repo.to_str().unwrap(),
            "--repo",
            sub.to_str().unwrap(),
            "--repo",
            repo.to_str().unwrap(),
        ],
    );
    assert_eq!(c, Some(0), "{out}");
    let j: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(j["claves"]["proyectos"], serde_json::json!(["repo-016"]));
    assert_eq!(j["claves"]["tareas"], "1");
    assert_eq!(j["por_version"].as_array().map(Vec::len), Some(1));
    assert_eq!(j["por_version"][0]["grupos"][0]["n"], 1);
}

/// IMP-1 de la ronda 2 de TASK-058a: `--hasta` llega al filtro de la orden.
/// TASK-001 cierra el 2026-10-01: con `--hasta` ese mismo dia entra, con el
/// dia anterior no.
#[test]
fn orden_metricas_filtra_por_hasta() {
    let f = Fixture::nueva("metricas-hasta");
    let repo = repo_016(&f);
    let tareas_con = |hasta: &str| {
        let (c, out, err) = correr(
            &repo,
            f.entorno(),
            &["metricas", "--json", "--hasta", hasta],
        );
        assert_eq!(c, Some(0), "{out}{err}");
        let j: Value = serde_json::from_str(&out).unwrap();
        j["claves"]["tareas"].as_str().map(str::to_owned)
    };
    assert_eq!(tareas_con("2026-10-01").as_deref(), Some("1"));
    assert_eq!(tareas_con("2026-09-30").as_deref(), Some("0"));
}

/// Criterio 2: sobre un repo de la 0.16 sin rama de estado, `--json` da una
/// linea con la fila de la tarea (rondas 2: el prefijo `tareas/0N-x/` se
/// quita para leer `revision/`), sin las archivadas; con `--por-version`,
/// sus grupos; un argumento de mas es `uso` (2) con el uso en los dos
/// idiomas; un `--repo` que no existe, `rechazada`.
#[test]
fn orden_metricas_uso_y_json() {
    let f = Fixture::nueva("metricas");
    let repo = repo_016(&f);
    let (c, out, err) = correr(&repo, f.entorno(), &["metricas", "--json"]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert_eq!(out.lines().count(), 1, "{out}");
    let j: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(j["comando"], "metricas");
    assert_eq!(j["claves"]["proyectos"][0], "repo-016");
    assert_eq!(j["claves"]["tareas"], "1");
    let fila = &j["filas"][0];
    assert_eq!(
        (fila["id"].as_str(), fila["rondas"].as_u64()),
        (Some("TASK-001"), Some(2))
    );
    assert_eq!(fila["version_cierre"], "0.14.0");
    assert_eq!(fila["total_min"], 165.0);

    let (c, out, _) = correr(
        &f.raiz,
        f.entorno(),
        &[
            "metricas",
            "--por-version",
            "--repo",
            repo.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(c, Some(0), "{out}");
    let j: Value = serde_json::from_str(&out).unwrap();
    let g = &j["por_version"][0]["grupos"][0];
    assert_eq!(
        (g["version"].as_str(), g["n"].as_u64()),
        (Some("0.14.0"), Some(1))
    );
    assert_eq!(g["mediana_total_min"], 165.0);

    let (c, out, _) = correr(&repo, f.entorno(), &["metricas", "--por-version"]);
    assert_eq!(c, Some(0));
    assert!(
        out.starts_with("metricas ok proyectos=repo-016 tareas=1 terminadas=1"),
        "{out}"
    );
    assert!(
        out.contains("| repo-016 | 0.14.0 | 1 | 165 (n=1) | 1 | 0% (0) | 2 |"),
        "{out}"
    );
    // Criterio 2 TASK-058c: nota fija; sin credencial la tabla local sigue.
    assert!(
        out.contains(".estado/verificar-selectiva.txt") && out.contains("no se reproduce"),
        "{out}"
    );
    assert!(!out.contains("minutos=15"), "{out}");

    let (c, out, _) = correr(&repo, f.entorno(), &["metricas", "--json"]);
    assert_eq!(c, Some(0), "{out}");
    let j: Value = serde_json::from_str(&out).unwrap();
    let nota = j["ci"]["nota_task_403"].as_str().unwrap_or("");
    assert!(
        nota.contains(".estado/verificar-selectiva.txt") && nota.contains("no lleva duracion"),
        "{nota}"
    );
    assert!(j["filas"].as_array().is_some_and(|a| !a.is_empty()));
    assert!(j["ci"]["por_tarea"].is_array());
    assert!(j["ci"].get("15").is_none() && j["ci"].get("44").is_none());

    let (c, out, err) = correr(&repo, f.entorno(), &["metricas", "sobra"]);
    assert_eq!(c, Some(2));
    assert_eq!(out.trim_end(), "metricas uso motivo=argumento-desconocido");
    assert!(err.starts_with("uso: metricas"), "{err}");
    let en = con_pares(f.entorno(), &[(tc2::i18n::VARIABLE, "en")]);
    let (c, _, err) = correr(&repo, en, &["metricas", "sobra"]);
    assert_eq!(c, Some(2));
    assert!(err.starts_with("usage: metricas"), "{err}");

    let (c, out, _) = correr(&repo, f.entorno(), &["metricas", "--repo", "no-existe"]);
    assert_eq!(c, Some(3), "{out}");
    assert!(out.contains("motivo=repo-inexistente"), "{out}");
}

/// TASK-089b, criterios 1 y 3: `--acierto` sobre el repo de la 0.16 da la
/// linea con `peor=` y `escapados=`, las tablas y la nota de que el modelo
/// es el anotado; con `--json`, el hermano `acierto`; con `--por-version` o
/// `--informe`, `uso` (2).
#[test]
fn orden_metricas_acierto() {
    let f = Fixture::nueva("metricas-acierto");
    let repo = repo_016(&f);
    let (c, out, err) = correr(&repo, f.entorno(), &["metricas", "--acierto"]);
    assert_eq!(c, Some(0), "{out}{err}");
    // Una sola tarea: ningun grupo llega a 3, nadie es culpable.
    assert!(
        out.starts_with("metricas ok proyectos=repo-016 tareas=1 terminadas=1 ilegibles=0 peor=sin-datos-suficientes escapados=0"),
        "{out}"
    );
    assert!(
        out.contains("| dimension | rol | estrato | peor | veredicto |"),
        "{out}"
    );
    assert!(out.contains("el usado (## Modelos"), "{out}");

    let (c, out, _) = correr(&repo, f.entorno(), &["metricas", "--acierto", "--json"]);
    assert_eq!(c, Some(0), "{out}");
    let j: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        j["claves"]["peor"],
        serde_json::json!(["sin-datos-suficientes"])
    );
    assert!(j["acierto"]["conjuntos"].is_array(), "{out}");
    assert_eq!(j["acierto"]["escapados"]["total"], 0);
    assert!(
        j["acierto"]["nota"]
            .as_str()
            .is_some_and(|n| n.contains("el usado (## Modelos")),
        "{out}"
    );
    assert!(j["ci"].is_object(), "{out}");

    for (extra, motivo) in [
        (&["--por-version"][..], "acierto-y-por-version"),
        (&["--informe", "0.14.0"][..], "acierto-e-informe"),
    ] {
        let mut args = vec!["metricas", "--acierto", "--json"];
        args.extend_from_slice(extra);
        let (c, out, _) = correr(&repo, f.entorno(), &args);
        assert_eq!(c, Some(2), "{out}");
        let j: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(j["claves"]["motivo"], motivo, "{out}");
    }
}
