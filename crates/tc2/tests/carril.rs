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
