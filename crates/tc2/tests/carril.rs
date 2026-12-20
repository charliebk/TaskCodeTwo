//! TASK-180a: `tc2 carril` lanzado como binario sobre un repo git real, con
//! las rutas por la entrada estandar (como lo llama el workflow
//! `carril.yml`).
//!
//! - C1: el carril efectivo sale de las rutas (el minimo con la politica de
//!   la base) y de la tarea; una politica de la base que no vale falla
//!   cerrado y el check sale en rojo.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::io::Write;
use std::path::Path;
use std::process::Stdio;

use comun::Fixture;

/// Lanza `tc2 carril --json <args>` en `dir` con `entrada` por stdin; da
/// (codigo, JSON).
fn carril(
    f: &Fixture,
    dir: &Path,
    args: &[&str],
    entrada: &str,
) -> (Option<i32>, serde_json::Value) {
    let mut c = comun::orden_tc2()
        .args(["carril", "--json", "--rutas", "-"])
        .args(args)
        .current_dir(dir)
        .envs(f.entorno())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("no se pudo lanzar tc2: {e}"));
    c.stdin
        .take()
        .unwrap()
        .write_all(entrada.as_bytes())
        .unwrap();
    let o = c.wait_with_output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    let v = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"));
    (o.status.code(), v)
}

/// (carril, minimo, declarado) de un JSON de `carril ok`.
fn tres(v: &serde_json::Value) -> (&str, &str, &str) {
    let c = &v["claves"];
    (
        c["carril"].as_str().unwrap(),
        c["minimo"].as_str().unwrap(),
        c["declarado"].as_str().unwrap(),
    )
}

/// C1: sin configuracion en la base rige el suelo: codigo da fix (con la
/// ruta que lo da), `.github/` da riesgo alto y, con la tarea de `tc2 new`
/// (una feature), docs sube a funcionalidad y `.taskcode/` la pasa a riesgo
/// alto (el mayor de los dos); sin nada, funcionalidad. Una tarea que no
/// existe solo avisa.
#[test]
fn carril_por_rutas_y_por_tarea() {
    let f = Fixture::nueva("carril-c1");
    let (_bare, clon) = f.remoto_y_clon();

    let (codigo, v) = carril(&f, &clon, &["--nul"], "docs/x.md\0crates/a.rs\0");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(v["comando"], "carril");
    assert_eq!(tres(&v), ("fix", "fix", "ninguno"), "{v}");
    assert_eq!(v["claves"]["ruta"], "crates/a.rs", "{v}");

    let (_, v) = carril(&f, &clon, &[], ".github/workflows/ci.yml\ndocs/x.md\n");
    assert_eq!(tres(&v), ("riesgo-alto", "riesgo-alto", "ninguno"), "{v}");

    let (c, out, err) = comun::correr(&clon, f.entorno_ssh(), &["new", "Una"]);
    assert_eq!(c, Some(0), "{out} {err}");
    let (codigo, v) = carril(&f, &clon, &["--tarea", "TASK-001"], "docs/x.md\n");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(
        tres(&v),
        ("funcionalidad", "errata", "funcionalidad"),
        "{v}"
    );
    // ... y las rutas suben por encima de la tarea: el mayor de los dos.
    let (_, v) = carril(&f, &clon, &["--tarea", "TASK-001"], ".taskcode/x.yml\n");
    assert_eq!(
        tres(&v),
        ("riesgo-alto", "riesgo-alto", "funcionalidad"),
        "{v}"
    );
    // Sin rutas ni tarea: funcionalidad.
    let (_, v) = carril(&f, &clon, &[], "");
    assert_eq!(tres(&v), ("funcionalidad", "ninguno", "ninguno"), "{v}");

    let (codigo, v) = carril(&f, &clon, &["--tarea", "TASK-009"], "docs/x.md\n");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(tres(&v), ("errata", "errata", "ninguno"), "{v}");
    let avisos = v["claves"]["avisos"].to_string();
    assert!(avisos.contains("tarea-no-leida:"), "{v}");
}

/// C1: una configuracion de la base que no vale falla cerrado (rechazada,
/// codigo 3, a nombre de `carril`), aunque el arbol de trabajo tenga otra;
/// una ruta con `..` tampoco da carril.
#[test]
fn politica_de_la_base_invalida_falla_cerrado() {
    let f = Fixture::nueva("carril-cerrado");
    let (_bare, clon) = f.remoto_y_clon();
    let (codigo, v) = carril(&f, &clon, &[], "../fuera.rs\n");
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(
        (&v["resultado"], &v["claves"]["motivo"]),
        (&"rechazada".into(), &"ruta-invalida".into()),
        "{v}"
    );

    f.subir_a_develop(
        &clon,
        &[(
            ".taskcode/config.yml",
            "---\nrutas_carril: {errata: ['docs/**']}\n",
        )],
        "config que no vale",
    );
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let (codigo, v) = carril(&f, &clon, &[], "crates/a.rs\n");
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(
        (&v["comando"], &v["resultado"]),
        (&"carril".into(), &"rechazada".into()),
        "{v}"
    );
    assert!(v["claves"].get("carril").is_none(), "{v}");
}

/// Usos de `tc2 carril` (MEN-1 de la ronda 1): sin `--rutas`, un id de tarea
/// que no vale, un argumento desconocido o repetido dan `uso` con su motivo.
#[test]
fn usos_de_carril() {
    let f = Fixture::nueva("carril-usos");
    let (_bare, clon) = f.remoto_y_clon();
    for (args, motivo) in [
        (&["carril"][..], "sin-rutas"),
        (
            &["carril", "--rutas", "-", "--tarea", "tarea-1"],
            "id-invalido",
        ),
        (
            &["carril", "--rutas", "-", "--otra"],
            "argumento-desconocido",
        ),
        (
            &["carril", "--rutas", "-", "--rutas", "-"],
            "argumento-desconocido",
        ),
    ] {
        let (codigo, out, err) = comun::correr(&clon, f.entorno(), args);
        assert_eq!(codigo, Some(2), "{args:?}: {out} {err}");
        assert!(
            out.starts_with(&format!("carril uso motivo={motivo}")),
            "{args:?}: {out}"
        );
    }
}

/// Nota 1 de la ronda 2: las partes de un troceo comparten la rama del
/// padre, asi que el id que sale de la rama (`TASK-007`) ya no existe. El
/// carril declarado es el mayor de sus partes, y no hay aviso. Sin padre ni
/// partes, el aviso sigue.
#[test]
fn tarea_troceada_toma_el_carril_de_sus_partes() {
    let f = Fixture::nueva("carril-troceo");
    let (_bare, clon) = f.remoto_y_clon();
    let (c, out, err) = comun::correr(&clon, f.entorno_ssh(), &["new", "Una"]);
    assert_eq!(c, Some(0), "{out} {err}");
    // TASK-001 pasa a ser TASK-007a y TASK-007b en la rama de estado.
    let wt = f.raiz.join("estado");
    let wt_s = wt.to_str().unwrap();
    f.crudo(
        &clon,
        &["worktree", "add", "-q", wt_s, "taskcodetwo/tareas"],
    );
    let ficheros = f.ficheros_estado(&clon);
    let de_la_tarea: Vec<&str> = ficheros
        .lines()
        .filter(|l| l.starts_with("TASK-001/"))
        .collect();
    assert!(!de_la_tarea.is_empty(), "{ficheros}");
    // La parte a es un fix y la b una feature: el mayor es funcionalidad.
    for (parte, tipo) in [("TASK-007a", "fix"), ("TASK-007b", "feature")] {
        for rel in &de_la_tarea {
            let texto = std::fs::read_to_string(wt.join(rel)).unwrap();
            assert!(texto.contains("\ntipo: \"feature\"\n"), "{texto}");
            let nuevo = wt.join(rel.replace("TASK-001", parte));
            std::fs::create_dir_all(nuevo.parent().unwrap()).unwrap();
            let texto = texto
                .replace("TASK-001", parte)
                .replace("\ntipo: \"feature\"\n", &format!("\ntipo: \"{tipo}\"\n"));
            std::fs::write(nuevo, texto).unwrap();
        }
    }
    f.crudo(&wt, &["rm", "-rq", "TASK-001"]);
    f.crudo(&wt, &["add", "-A"]);
    f.crudo(&wt, &["commit", "-qm", "troceo"]);
    f.crudo(&wt, &["push", "-q", "origin", "taskcodetwo/tareas"]);

    let (codigo, v) = carril(&f, &clon, &["--tarea", "TASK-007"], "docs/x.md\n");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(
        tres(&v),
        ("funcionalidad", "errata", "funcionalidad"),
        "{v}"
    );
    assert_eq!(v["claves"]["avisos"], serde_json::json!([]), "{v}");
    let (_, v) = carril(&f, &clon, &["--tarea", "TASK-008"], "docs/x.md\n");
    assert_eq!(tres(&v), ("errata", "errata", "ninguno"), "{v}");
}

/// TASK-233 C2 (lint): el regex que saca la tarea del nombre de la rama en
/// `carril.yml` y `revision-ia.yml` cubre todos los tipos de tarea salvo
/// `release` (sin ello la CI pasa en silencio con menos datos).
#[test]
fn los_workflows_casan_la_rama_de_todos_los_tipos() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut esperados: Vec<&str> = tc2::tarea::TIPOS
        .iter()
        .copied()
        .filter(|t| *t != "release")
        .collect();
    esperados.sort_unstable();
    for (fichero, minimo) in [("carril.yml", 1), ("revision-ia.yml", 2)] {
        let texto = std::fs::read_to_string(raiz.join(".github/workflows").join(fichero)).unwrap();
        let mut vistos = 0;
        for l in texto.lines().filter(|l| l.contains("sed -nE 's#^(")) {
            let grupo = l.split("sed -nE 's#^(").nth(1).unwrap();
            let grupo = grupo.split(")/task-").next().unwrap();
            let mut tipos: Vec<&str> = grupo.split('|').collect();
            tipos.sort_unstable();
            assert_eq!(tipos, esperados, "{fichero}: {l}");
            vistos += 1;
        }
        assert!(vistos >= minimo, "{fichero}: {vistos} regex de rama");
    }
}
