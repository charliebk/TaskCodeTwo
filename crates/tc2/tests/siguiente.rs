//! F3-3: `tc2 next` con el binario real sobre un clon con remoto bare (C3 y
//! C4 de TASK-030). La rama de estado se publica desde un repo aparte, sin
//! pasar por `tc2`.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::{Path, PathBuf};

use comun::tareas::{juego_de_next, tarea};
use comun::{Fixture, escribir};
use tc2::estado;

const RAMA: &str = estado::RAMA;

/// `tc2 next <args>` en `dir` con el idioma `idioma`: (codigo, stdout,
/// stderr).
fn next(f: &Fixture, dir: &Path, idioma: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let mut v = vec!["next"];
    v.extend_from_slice(args);
    let e = comun::con_pares(f.entorno(), &[(tc2::i18n::VARIABLE, idioma)]);
    comun::correr(dir, e, &v)
}

/// Clon con la rama de estado ya traida, publicada con el juego de tareas
/// de `next` ([`juego_de_next`]); devuelve (bare, clon, commit).
fn con_estado(f: &Fixture) -> (PathBuf, PathBuf, String) {
    let (bare, clon) = f.remoto_y_clon();
    let commit = f.publicar_estado(&bare, &juego_de_next());
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    (bare, clon, commit)
}

/// La linea de `next` sin las claves de frescura de F3-5b.
fn esperada(commit: &str) -> String {
    format!(
        "next ok listas=TASK-006,TASK-002 en-marcha=TASK-003 commit={} ilegibles=TASK-005 depende-de-descartada=TASK-008>TASK-007",
        &commit[..12]
    )
}

/// Comprueba que `out` es `esperada(commit)` con `remoto=<remoto>
/// sincronizado=<hora o nunca>` detras (F3-5b).
fn con_frescura(out: &str, commit: &str, remoto: &str) {
    let resto = out
        .strip_prefix(&esperada(commit))
        .unwrap_or_else(|| panic!("{out}"));
    let hora = resto
        .strip_prefix(&format!(" remoto={remoto} sincronizado="))
        .and_then(|h| h.strip_suffix('\n'))
        .unwrap_or_else(|| panic!("{out}"));
    assert!(
        hora == "nunca" || (hora.len() == 20 && hora.ends_with('Z')),
        "{out}"
    );
}

/// C3 y C4: la linea en es y en (mismo stdout salvo la hora, codigo 0, sin
/// stderr), con el ilegible en `ilegibles=`; no escribe nada (el `fetch` de
/// F3-5b no mueve ninguna ref: no hay nada nuevo).
#[test]
fn next_en_es_y_en() {
    let f = Fixture::nueva("next-es-en");
    let (bare, clon, commit) = con_estado(&f);
    let antes = f.huella(&bare, &clon);
    for idioma in ["es", "en"] {
        let (c, out, err) = next(&f, &clon, idioma, &[]);
        assert_eq!((c, err.as_str()), (Some(0), ""), "{out}");
        con_frescura(&out, &commit, "consultado");
    }
    assert_eq!(antes, f.huella(&bare, &clon), "next escribio algo");
    // Contrato de F1-4 (claves en minusculas con guiones, commit de 12).
    let i = tc2::siguiente::siguiente_en(&f.git(), &clon);
    comun::contrato(&i);
    con_frescura(&format!("{}\n", i.linea()), &commit, "consultado");
}

/// C3: `--json` valido con las mismas claves y las listas en array.
#[test]
fn next_json_valido() {
    let f = Fixture::nueva("next-json");
    let (_bare, clon, commit) = con_estado(&f);
    let (c, out, err) = next(&f, &clon, "es", &["--json"]);
    assert_eq!((c, err.as_str()), (Some(0), ""));
    assert_eq!(out.lines().count(), 1);
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON valido");
    assert_eq!(v["comando"], "next");
    assert_eq!(v["resultado"], "ok");
    let k = &v["claves"];
    assert_eq!(k["listas"], serde_json::json!(["TASK-006", "TASK-002"]));
    assert_eq!(k["en-marcha"], serde_json::json!(["TASK-003"]));
    assert_eq!(k["commit"], &commit[..12]);
    assert_eq!(k["ilegibles"], serde_json::json!(["TASK-005"]));
}

/// C3: sin red funciona sobre la copia del clon, y `commit=` dice que foto
/// uso; lo publicado despues no se ve. Sin red de verdad (F3-5b): `origin`
/// por ssh con un «ssh» que no llega al host (una ruta inexistente seria
/// `denegado`, no sin red); sale `remoto=sin-red` con el aviso en stderr.
#[test]
fn next_sin_red_usa_la_copia_del_clon() {
    let f = Fixture::nueva("next-sinred");
    let (bare, clon, commit) = con_estado(&f);
    // Otro commit en el remoto que este clon no ha traido.
    let dir = f.raiz.join("estado");
    escribir(
        &dir,
        "TASK-009/tarea.md",
        &tarea("TASK-009", 2, "planificada", &[]),
    );
    f.crudo(&dir, &["add", "-A"]);
    f.crudo(&dir, &["commit", "-q", "-m", "otra"]);
    f.crudo(&dir, &["push", "-q", bare.to_str().unwrap(), RAMA]);
    f.crudo(
        &clon,
        &[
            "remote",
            "set-url",
            "origin",
            "ssh://git@github.com/o/r.git",
        ],
    );
    let (c, out, err) = comun::correr(&clon, f.entorno_sin_red(), &["next"]);
    assert_eq!(c, Some(0), "{out} {err}");
    // TASK-231: el aviso va tras la linea, no a stderr.
    let err = comun::avisos_persona(&out, &err);
    let out = format!("{}\n", out.lines().next().unwrap());
    // El clon trajo la rama con un `git fetch` a mano: la marca no se
    // renovo, asi que es `nunca` (la hora nunca sale mas fresca de lo real).
    con_frescura(&out, &commit, "sin-red");
    assert!(out.ends_with(" sincronizado=nunca\n"), "{out}");
    assert!(err.starts_with("aviso: sin red"), "{err}");
}

/// C3: sin rama de estado, `rechazada` (3) con el diagnostico en es y en.
#[test]
fn next_sin_rama_de_estado_es_rechazada() {
    let f = Fixture::nueva("next-sin-rama");
    let (_bare, clon) = f.remoto_y_clon();
    let (c, out, es) = next(&f, &clon, "es", &[]);
    assert_eq!(
        (c, out.as_str()),
        (Some(3), "next rechazada motivo=sin-rama-de-estado\n")
    );
    let (c, _, en) = next(&f, &clon, "en", &[]);
    assert_eq!(c, Some(3));
    assert_eq!(es, "monta la rama de estado en tareas/ primero\n");
    assert_eq!(en, "mount the state branch in tareas/ first\n");
}

/// Argumentos de mas: `uso` con el diagnostico en es y en.
#[test]
fn next_con_argumentos_de_mas_es_uso() {
    let f = Fixture::nueva("next-uso");
    let (c, out, es) = next(&f, &f.raiz, "es", &["x"]);
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "next uso motivo=argumentos-de-mas\n")
    );
    let (_, _, en) = next(&f, &f.raiz, "en", &["x"]);
    assert_eq!(
        (es.as_str(), en.as_str()),
        (
            "uso: next [--json] [--personas N]\n",
            "usage: next [--json] [--personas N]\n"
        )
    );
}

/// Plan con la seccion `## Zonas` (y su `Duracion estimada`, si se da).
fn plan_con_zonas(zonas: &[&str], minutos: Option<u64>) -> String {
    let duracion = minutos.map_or_else(String::new, |m| format!("Duracion estimada: {m} min\n\n"));
    let lista: String = zonas.iter().map(|z| format!("- `{z}`\n")).collect();
    format!("# Plan\n\n## Enfoque propuesto\n\n{duracion}## Zonas\n\n{lista}")
}

/// TASK-273 C3: `next --personas 2 --json` y `panel --json` (con dos
/// personas en la base) dan el mismo `reparto` sobre la misma foto, y no es
/// trivial: dos cadenas con tareas y un solape por zonas entre ellas.
#[test]
fn reparto_igual_en_next_y_en_el_panel() {
    let f = Fixture::nueva("next-reparto");
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(
        &clon,
        &[(
            ".taskcode/personas.yml",
            "---\npersonas:\n  - {id: 1001, login: \"ana\"}\n  - {id: 1002, login: \"beto\"}\n",
        )],
        "personas",
    );
    let ficheros = vec![
        (
            "TASK-001/tarea.md".to_owned(),
            tarea("TASK-001", 0, "planificada", &[]),
        ),
        (
            "TASK-001/planificacion/plan-final.md".to_owned(),
            plan_con_zonas(&["core/**"], Some(30)),
        ),
        (
            "TASK-002/tarea.md".to_owned(),
            tarea("TASK-002", 0, "planificada", &[]),
        ),
        (
            "TASK-002/planificacion/plan-final.md".to_owned(),
            plan_con_zonas(&["core/a/**"], None),
        ),
        (
            "TASK-003/tarea.md".to_owned(),
            tarea("TASK-003", 0, "planificada", &["TASK-001"]),
        ),
    ];
    f.publicar_estado(&bare, &ficheros);
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let (c, out, err) = next(&f, &clon, "es", &["--personas", "2", "--json"]);
    assert_eq!((c, err.as_str()), (Some(0), ""), "{out}");
    let j: serde_json::Value = serde_json::from_str(&out).expect("JSON valido");
    let (c, out_p, err_p) = comun::correr(&clon, f.entorno(), &["panel", "--json"]);
    assert_eq!(c, Some(0), "{out_p}{err_p}");
    let p: serde_json::Value = serde_json::from_str(&out_p).expect("JSON valido");
    let p = &p["panel"];
    // La misma foto del estado.
    let commit = j["claves"]["commit"].as_str().unwrap();
    assert!(
        p["generado"]["rama_estado"]
            .as_str()
            .is_some_and(|s| s.starts_with(commit)),
        "{p}"
    );
    assert_eq!(j["reparto"], p["reparto"], "{out}\n{out_p}");
    // No trivial: TASK-002 (core/a/**) espera a que acabe TASK-001
    // (core/**) en la otra persona; TASK-003, sin zonas, va al final.
    assert_eq!(
        j["reparto"],
        serde_json::json!({
            "personas": 2,
            "cadenas": [
                {"persona": 1, "tareas": ["TASK-001", "TASK-003"], "minutos": 85},
                {"persona": 2, "tareas": ["TASK-002"], "minutos": 55},
            ],
            "esperas": [],
            "solapes": [{
                "tareas": ["TASK-001", "TASK-002"],
                "personas": [1, 2],
                "zonas": ["core/**", "core/a/**"],
            }],
            "choca_con_todas": ["TASK-003"],
            "total_min": 140,
            "camino_critico_min": 85,
        })
    );
    // El aviso de las tareas sin zonas, en `avisos_persona`.
    assert!(
        j["avisos_persona"].to_string().contains("TASK-003"),
        "{out}"
    );
    // Las claves planas de la linea, del mismo reparto.
    assert_eq!(
        j["claves"]["solapes"],
        serde_json::json!(["TASK-001:TASK-002"])
    );
}
