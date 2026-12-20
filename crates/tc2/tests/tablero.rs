//! F3-5 (TASK-032): `tc2 board` y `tc2 status` sobre clones con remoto bare.
//! C1 (dos clones dan lo mismo byte a byte), C2 (no escriben nada) y C3c
//! (sin plataforma o sin red, `board` sale 0 con el estado entero; `status`
//! no construye adaptador), y la plataforma de produccion contra el mock.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::cell::Cell;
use std::path::{Path, PathBuf};

use comun::adaptadores::{self, issue, issues_en, persona_en};
use comun::http_mock::{Mock, Simulada, serie};
use comun::plataforma::{Doble, Parcial};
use comun::tareas::tarea_con;
use comun::{Fixture, escribir, sin_hora};
use tc2::Salida;
use tc2::contrato::{Informe, Resultado};
use tc2::estado;
use tc2::i18n::Idioma;
use tc2::plataforma::{Paso, Personas, PrAbierto, Rol};
use tc2::tablero::{self, Conectada, Consulta, Entorno};
use tc2::tarea::{Asignado, Cuerpo, Tarea};

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const PERSONAS: &str = "personas:\n  - {id: 7, login: \"ana\", correos: [\"ana@x.com\"]}\n";

/// (codigo, stdout, stderr) de `tc2 <args>` en `dir` con el idioma `idioma`
/// y los pares `env`, sin tokens.
fn tc2(
    f: &Fixture,
    dir: &Path,
    idioma: &str,
    args: &[&str],
    env: &[(&str, &str)],
) -> (Option<i32>, String, String) {
    let e = comun::con_pares(f.entorno(), &[(tc2::i18n::VARIABLE, idioma)]);
    let (c, out, err) = comun::correr(dir, comun::con_pares(e, env), args);
    if c != Some(0) {
        return (c, out, err);
    }
    // TASK-231: un exito no escribe en stderr; el tercer valor son los
    // avisos para la persona, que van en stdout (`avisos_persona` con
    // `--json`, las lineas `aviso:` / `warning:` tras el tablero en texto).
    assert!(err.is_empty(), "stderr en un exito: {err}");
    let avisos = if args.contains(&"--json") {
        comun::avisos_persona(&out, &err)
    } else {
        out.lines()
            .filter(|l| l.starts_with("aviso: ") || l.starts_with("warning: "))
            .map(|l| format!("{l}\n"))
            .collect()
    };
    (c, out, avisos)
}

/// `s` (un JSON de una orden) sin la clave `avisos_persona` (TASK-231).
fn sin_avisos(s: &str) -> String {
    let mut v: serde_json::Value = serde_json::from_str(s).unwrap();
    v.as_object_mut().unwrap().remove(tc2::AVISOS_PERSONA);
    v.to_string()
}

/// [`tarea_con`] en el sprint 1 con su rama y, si se da, asignada a `quien`.
fn tarea(id: &str, estado: &str, rama: Option<&str>, quien: Option<&str>) -> String {
    tarea_con(id, 1, estado, &[], |t| {
        t.rama = rama.map(str::to_owned);
        if let Some(l) = quien {
            t.asignado_a = Asignado::persona(7, l);
        }
    })
}

/// Remoto con personas en `develop` y la rama de estado publicada desde un
/// repo aparte; devuelve (bare, clon, commit de la rama de estado).
fn con_estado(f: &Fixture) -> (PathBuf, PathBuf, String) {
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/personas.yml", PERSONAS)], "personas");
    let ficheros = [
        ("TASK-001", tarea("TASK-001", "terminada", None, None)),
        (
            "TASK-002",
            tarea(
                "TASK-002",
                "en-curso",
                Some("feature/task-002-b"),
                Some("ana"),
            ),
        ),
        (
            "TASK-003",
            tarea(
                "TASK-003",
                "en-revision",
                Some("feature/task-003-c"),
                Some("ana"),
            ),
        ),
        (
            "TASK-004",
            tarea("TASK-004", "en-revision", Some("feature/task-004-d"), None),
        ),
        ("TASK-005", tarea("TASK-005", "planificada", None, None)),
        (
            "TASK-006",
            tarea("TASK-006", "en-diseno", Some("feature/task-006-f"), None),
        ),
    ]
    .map(|(id, md)| (format!("{id}/tarea.md"), md));
    let commit = f.publicar_estado(&bare, &ficheros);
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    (bare, clon, commit)
}

/// Plataforma falsa: solo `prs-abiertos`, con la respuesta dada.
struct Falsa(Paso<Vec<PrAbierto>>);

impl Parcial for Falsa {
    fn prs_abiertos(&self, _: Rol) -> Paso<Vec<PrAbierto>> {
        self.0.clone()
    }
}

fn prs() -> Vec<PrAbierto> {
    vec![
        PrAbierto {
            numero: 12,
            rama: "feature/task-003-c".into(),
            base: "develop".to_owned(),
            sha: SHA.into(),
            borrador: false,
        },
        PrAbierto {
            numero: 14,
            rama: "feature/task-002-b".into(),
            base: "develop".to_owned(),
            sha: SHA.into(),
            borrador: false,
        },
    ]
}

/// C1: dos clones con el mismo `commit=` y la misma respuesta (falsa) de la
/// plataforma dan `board --json` y `status --json` iguales byte a byte salvo
/// la hora de su ultima sincronizacion (F3-5b), aunque uno tenga cache de
/// identidad, `tareas/` montada con cambios sin publicar y otro idioma. El
/// `commit=` es el de `origin/taskcodetwo/tareas` y el mismo que dan `next`
/// y `roadmap`.
#[test]
fn dos_clones_dan_lo_mismo() {
    let f = Fixture::nueva("tablero-c1");
    let (bare, a, commit) = con_estado(&f);
    let b = f.otro_clon(&bare, "b");
    f.crudo(&b, &["fetch", "-q", "origin"]);
    // En A: cache de identidad, tareas/ montada y un tarea.md cambiado sin
    // publicar.
    escribir(
        &a,
        ".git/taskcodetwo/identidad.yml",
        "proveedor: github\nid: 7\nlogin: ana\nguardada: 1800000000\n",
    );
    assert!(estado::montar(&f.git(), &a).resultado.es_exito());
    escribir(
        &a.join("tareas"),
        "TASK-005/tarea.md",
        &tarea("TASK-005", "en-curso", Some("feature/x"), Some("ana")),
    );
    let ga = f.git();
    let gb = f.git();
    let conectar = |_: &Personas| {
        Ok(Conectada {
            plataforma: Box::new(Doble(Falsa(Ok(prs())))),
            rol: Rol::Agente,
        })
    };
    let ea = Entorno {
        dir: &a,
        git: &ga,
        conectar: &conectar,
    };
    let eb = Entorno {
        dir: &b,
        git: &gb,
        conectar: &conectar,
    };
    let board_a = tablero::orden_board(&[], true, Idioma::Es, &ea);
    let board_b = tablero::orden_board(&[], true, Idioma::En, &eb);
    assert_eq!(board_a.codigo, 0);
    // TASK-229: el cambio sin publicar de A sale como `tareas-sin-guardar`
    // (solo en A) y nada mas lo distingue de B.
    let clave = r#","tareas-sin-guardar":"1""#;
    assert!(board_a.stdout.contains(clave) && !board_b.stdout.contains(clave));
    // TASK-231: los avisos para la persona van en `avisos_persona` (en
    // espanol fijo con `--json`) y son de cada clon; no cuentan aqui.
    assert_eq!(
        sin_hora(&sin_avisos(&board_a.stdout).replace(clave, "")),
        sin_hora(&sin_avisos(&board_b.stdout))
    );
    let status_a = tablero::orden_status(&[], true, Idioma::Es, &ea);
    let status_b = tablero::orden_status(&[], true, Idioma::En, &eb);
    assert_eq!(status_a.codigo, 0);
    assert!(status_a.stdout.contains(clave) && !status_b.stdout.contains(clave));
    assert_eq!(
        sin_hora(&sin_avisos(&status_a.stdout).replace(clave, "")),
        sin_hora(&sin_avisos(&status_b.stdout))
    );
    // TASK-231: un exito no escribe en stderr; con `--json` los avisos van
    // en `avisos_persona`, en espanol con cualquier idioma.
    for s in [&board_a, &board_b] {
        assert_eq!(s.stderr, "");
        let v: serde_json::Value = serde_json::from_str(&s.stdout).unwrap();
        assert!(
            v["avisos_persona"][0]
                .as_str()
                .is_some_and(|a| a.starts_with("aviso: en revision sin PR")),
            "{}",
            s.stdout
        );
    }
    // TASK-124 (C4): sin `--json`, el texto en el idioma de la persona; el
    // `texto=` del JSON sigue en espanol con cualquier idioma.
    let texto_en = tablero::orden_board(&[], false, Idioma::En, &eb);
    assert_eq!(texto_en.codigo, 0);
    assert!(
        texto_en.stdout.starts_with("Board · commit ")
            && texto_en.stdout.contains("\nIn review (2)\n")
            && !texto_en.stdout.contains("En revisión"),
        "{}",
        texto_en.stdout
    );
    // En texto, los avisos van tras el tablero y en el idioma de la persona.
    assert!(
        texto_en.stdout.contains("\nwarning: in review without"),
        "{}",
        texto_en.stdout
    );
    assert_eq!(texto_en.stderr, "");
    let vb: serde_json::Value = serde_json::from_str(&board_b.stdout).unwrap();
    let texto_json = vb["claves"]["texto"].as_str().unwrap_or_default();
    assert!(
        texto_json.starts_with("Tablero · commit ") && texto_json.contains("\nEn revisión (2)\n"),
        "{texto_json}"
    );
    let status_en = tablero::orden_status(&[], false, Idioma::En, &eb);
    assert!(
        status_en
            .stdout
            .starts_with("in design: TASK-006 · in progress: TASK-002 @ana · "),
        "{}",
        status_en.stdout
    );
    let v: serde_json::Value = serde_json::from_str(&board_a.stdout).unwrap();
    let k = &v["claves"];
    assert_eq!(k["commit"], &commit[..12]);
    assert_eq!(k["plataforma"], "ok");
    assert_eq!(k["en-curso"], serde_json::json!(["TASK-002"]));
    assert_eq!(
        k["en-revision"],
        serde_json::json!(["TASK-003", "TASK-004"])
    );
    assert_eq!(k["listas"], serde_json::json!(["TASK-005"]));
    assert_eq!(k["prs"], serde_json::json!(["TASK-002#14", "TASK-003#12"]));
    assert_eq!(k["revision-sin-pr"], serde_json::json!(["TASK-004"]));
    assert_eq!(k["pr-sin-revision"], serde_json::json!(["TASK-002"]));
    assert_eq!(
        k["quien"],
        serde_json::json!(["TASK-002:@ana", "TASK-003:@ana"])
    );
    // Con el binario: `board --json --sin-plataforma` y `status --json` iguales
    // en los dos clones y los dos idiomas; `commit=` igual al de next y
    // roadmap.
    for args in [
        vec!["board", "--json", "--sin-plataforma"],
        vec!["status", "--json"],
    ] {
        let (ca, oa, _) = tc2(&f, &a, "es", &args, &[]);
        let (cb, ob, _) = tc2(&f, &b, "en", &args, &[]);
        assert_eq!((ca, cb), (Some(0), Some(0)), "{args:?}: {oa}");
        assert_eq!(
            sin_hora(&sin_avisos(&oa).replace(clave, "")),
            sin_hora(&sin_avisos(&ob)),
            "{args:?}"
        );
        assert!(
            oa.contains(&format!("\"commit\":\"{}\"", &commit[..12])),
            "{oa}"
        );
    }
    for args in [vec!["next", "--json"], vec!["roadmap", "--json"]] {
        let (c, o, _) = tc2(&f, &a, "es", &args, &[]);
        assert_eq!(c, Some(0), "{args:?}: {o}");
        assert!(
            o.contains(&format!("\"commit\":\"{}\"", &commit[..12])),
            "{o}"
        );
    }
}

/// Lo que no puede cambiar: worktrees y status (con ignorados) de cada uno
/// (el clon y `tareas/`), refs, arbol de `develop` y `.git/taskcodetwo/`
/// (rutas y contenido) salvo la marca de sincronizacion, que F3-5b renueva
/// en cada lectura con red (y la comprueba `tests/frescura.rs`).
fn foto(f: &Fixture, clon: &Path) -> String {
    let mut s = f.worktrees_con(clon, &[&["status", "--porcelain", "--ignored"]]);
    s += &f.refs(clon, &[]);
    s += &f.crudo(clon, &["rev-parse", "develop^{tree}"]);
    s += &format!(
        "{:?}
",
        comun::instantanea(
            &clon.join(".git").join("taskcodetwo"),
            &[tc2::huella::FICHERO_SINCRONIZACION]
        )
    );
    s
}

/// C2: tras `board` y `status` (texto y JSON, con y sin plataforma) no cambia
/// nada; `board --escribir` es uso (2) y no existe `docs/BOARD.md`.
#[test]
fn board_y_status_no_escriben_nada() {
    let f = Fixture::nueva("tablero-c2");
    let (_bare, clon, _) = con_estado(&f);
    assert!(estado::montar(&f.git(), &clon).resultado.es_exito());
    escribir(&clon, "ignorado.log", "x\n");
    escribir(&clon, ".gitignore", "*.log\n");
    escribir(&clon.join("tareas"), "TASK-005/notas.txt", "sin publicar\n");
    escribir(&clon, ".git/taskcodetwo/identidad.yml", "x: 1\n");
    let antes = foto(&f, &clon);
    for args in [
        vec!["status"],
        vec!["status", "--json"],
        vec!["board"],
        vec!["board", "--json"],
        vec!["board", "--sin-plataforma"],
        vec!["board", "--json", "--sin-plataforma"],
    ] {
        let (c, out, err) = tc2(&f, &clon, "es", &args, &[]);
        assert_eq!(c, Some(0), "{args:?}: {out} {err}");
        assert_eq!(foto(&f, &clon), antes, "{args:?} cambio algo");
    }
    let (c, out, err) = tc2(&f, &clon, "es", &["board", "--escribir"], &[]);
    assert_eq!(
        (c, out.as_str(), err.as_str()),
        (
            Some(2),
            "board uso motivo=argumentos\n",
            "uso: board [--sin-plataforma] [--json]\n"
        )
    );
    let (c, out, _) = tc2(&f, &clon, "en", &["status", "x"], &[]);
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "status uso motivo=argumentos-de-mas\n")
    );
    assert_eq!(foto(&f, &clon), antes);
    assert!(!clon.join("docs").join("BOARD.md").exists());
    assert!(!clon.join("tareas").join("docs").join("BOARD.md").exists());
    // Sin rama de estado, como `next`.
    let otra = Fixture::nueva("tablero-c2-sin");
    let (_, sin) = otra.remoto_y_clon();
    for orden in ["board", "status"] {
        let (c, out, _) = tc2(&otra, &sin, "es", &[orden], &[]);
        assert_eq!(
            (c, out),
            (
                Some(3),
                format!("{orden} rechazada motivo=sin-rama-de-estado\n")
            )
        );
    }
}

/// TASK-229, criterio 1: con `tareas/` montada y un fichero versionado
/// borrado, `status` y `board` dan `tareas-sin-guardar=1` y avisan por stderr
/// con el arreglo (que restaura el borrado); un borrador nuevo (`??`) no
/// cuenta, y sin cambios no sale la clave ni el aviso.
#[test]
fn tareas_sin_guardar_avisan_en_status_y_board() {
    let f = Fixture::nueva("tablero-229");
    let (_bare, clon, _) = con_estado(&f);
    assert!(estado::montar(&f.git(), &clon).resultado.es_exito());
    escribir(&clon.join("tareas"), "borrador.md", "nuevo\n");
    for args in [
        vec!["status", "--json"],
        vec!["board", "--sin-plataforma", "--json"],
    ] {
        let (c, out, err) = tc2(&f, &clon, "es", &args, &[]);
        assert_eq!(c, Some(0), "{args:?}: {out} {err}");
        assert!(!out.contains("tareas-sin-guardar"), "{args:?}: {out}");
        assert!(!err.contains("sin guardar"), "{args:?}: {err}");
    }
    std::fs::remove_file(clon.join("tareas/TASK-005/tarea.md")).unwrap();
    let editado = clon.join("tareas/TASK-002/tarea.md");
    let texto = std::fs::read_to_string(&editado).unwrap();
    std::fs::write(&editado, format!("{texto}\nedicion a mano\n")).unwrap();
    for args in [
        vec!["status", "--json"],
        vec!["board", "--sin-plataforma", "--json"],
    ] {
        let (c, out, err) = tc2(&f, &clon, "es", &args, &[]);
        assert_eq!(c, Some(0), "{args:?}: {out} {err}");
        assert!(
            out.contains(r#""tareas-sin-guardar":"2""#),
            "{args:?}: {out}"
        );
        let aviso = err
            .lines()
            .find(|l| l.contains("tiene cambios sin guardar (1 borrados, 1 modificados)"))
            .unwrap_or_else(|| panic!("{args:?}: {err}"));
        // El arreglo es lo que sigue a «...para revisar): ».
        let arreglo = aviso.split("revisar): ").nth(1).unwrap_or_default();
        assert!(
            arreglo.contains("restore --worktree -- ") && arreglo.contains("TASK-005/tarea.md"),
            "{arreglo}"
        );
        assert!(
            !arreglo.contains("TASK-002"),
            "nombra lo modificado: {arreglo}"
        );
        for malo in ["commit", "add", "clean", "reset", "checkout", "rm"] {
            assert!(
                !arreglo.split_whitespace().any(|t| t == malo),
                "{malo} en {arreglo}"
            );
        }
    }
}

/// H3 de la ronda 1 de TASK-229: si git falla en `tareas/` (su `.git`
/// apunta a un gitdir que no existe), `status` y `board` siguen saliendo
/// con 0 y sin la clave: es una lectura auxiliar, el `no-comprobado` es de
/// `doctor`.
#[test]
fn un_fallo_de_git_en_tareas_no_rompe_status_ni_board() {
    let f = Fixture::nueva("tablero-229-roto");
    let (_bare, clon, _) = con_estado(&f);
    assert!(estado::montar(&f.git(), &clon).resultado.es_exito());
    std::fs::write(clon.join("tareas/.git"), "gitdir: ../no-existe\n").unwrap();
    for args in [
        vec!["status", "--json"],
        vec!["board", "--sin-plataforma", "--json"],
    ] {
        let (c, out, err) = tc2(&f, &clon, "es", &args, &[]);
        assert_eq!(c, Some(0), "{args:?}: {out} {err}");
        assert!(!out.contains("tareas-sin-guardar"), "{args:?}: {out}");
        assert!(!err.contains("sin guardar"), "{args:?}: {err}");
    }
}

/// C3c: `status` no llama nunca a `conectar` (no construye adaptador);
/// `board` si, una vez, salvo con `--sin-plataforma`. Con la plataforma
/// fallando, `board` sale 0 con el estado entero, `plataforma=` y sin
/// pendientes.
#[test]
fn status_no_construye_adaptador_y_board_aguanta_los_fallos() {
    let f = Fixture::nueva("tablero-c3c");
    let (_bare, clon, _) = con_estado(&f);
    let g = f.git();
    let llamadas = Cell::new(0);
    let respuesta: Cell<Option<Result<Paso<Vec<PrAbierto>>, Consulta>>> = Cell::new(None);
    let conectar = |_: &Personas| {
        llamadas.set(llamadas.get() + 1);
        match respuesta.take().expect("respuesta preparada") {
            Ok(r) => Ok(Conectada {
                plataforma: Box::new(Doble(Falsa(r))),
                rol: Rol::Agente,
            }),
            Err(c) => Err(c),
        }
    };
    let e = Entorno {
        dir: &clon,
        git: &g,
        conectar: &conectar,
    };
    for json in [false, true] {
        let s = tablero::orden_status(&[], json, Idioma::Es, &e);
        assert_eq!((s.codigo, s.stderr.as_str()), (0, ""));
    }
    let s = tablero::orden_status(&[], false, Idioma::Es, &e);
    assert_eq!(
        s.stdout.split(" · commit ").next(),
        Some(
            "en diseño: TASK-006 · en curso: TASK-002 @ana · en revisión: TASK-003 @ana, TASK-004 · listas para empezar: TASK-005"
        )
    );
    assert_eq!(llamadas.get(), 0, "status construyo un adaptador");
    let s = tablero::orden_board(&["--sin-plataforma".into()], true, Idioma::Es, &e);
    assert_eq!(s.codigo, 0);
    assert_eq!(llamadas.get(), 0, "--sin-plataforma construyo un adaptador");
    let estado_entero = "\"en-diseno\":[\"TASK-006\"],\"en-curso\":[\"TASK-002\"],\"en-revision\":[\"TASK-003\",\"TASK-004\"],\"listas\":[\"TASK-005\"]";
    for (r, nombre) in [
        (Err(Consulta::NoConfigurada), "no-configurada"),
        (Err(Consulta::ApiOtroHost), "api-otro-host"),
        (Err(Consulta::SinCredenciales), "sin-credenciales"),
        (
            Ok(Err(Informe::nuevo("prs-abiertos", Resultado::Sinred))),
            "sin-red",
        ),
        (
            Ok(Err(Informe::nuevo("prs-abiertos", Resultado::Error)
                .con("motivo", "demasiadas-paginas"))),
            "error",
        ),
    ] {
        let antes = llamadas.get();
        respuesta.set(Some(r));
        let s = tablero::orden_board(&[], true, Idioma::Es, &e);
        assert_eq!(llamadas.get(), antes + 1);
        assert_eq!(s.codigo, 0, "{nombre}: {}", s.stdout);
        assert!(
            s.stdout.contains(&format!("\"plataforma\":\"{nombre}\"")),
            "{}",
            s.stdout
        );
        assert!(s.stdout.contains(estado_entero), "{nombre}: {}", s.stdout);
        for clave in ["\"prs\"", "revision-sin-pr", "pr-sin-revision"] {
            assert!(!s.stdout.contains(clave), "{nombre}: {}", s.stdout);
        }
        // TASK-231: un solo aviso, en `avisos_persona`; stderr vacio.
        assert_eq!(s.stderr, "", "{nombre}");
        let v: serde_json::Value = serde_json::from_str(&s.stdout).unwrap();
        assert_eq!(
            v[tc2::AVISOS_PERSONA].as_array().map(Vec::len),
            Some(1),
            "{nombre}: {}",
            s.stdout
        );
    }
}

/// La plataforma de produccion de `board` (deteccion por `origin` y la
/// clave `plataforma` de la base, token de agente) contra el mock; y sin
/// red (nadie escucha), `plataforma=sin-red` con codigo 0. Sin token,
/// `sin-credenciales` sin llamar. `status` no llama nunca.
#[test]
fn board_con_la_plataforma_de_produccion() {
    let _serie = serie();
    let f = Fixture::nueva("tablero-e2e");
    let (_, clon, _) = con_estado(&f);
    let m = Mock::nuevo();
    let pr = |n: u64, rama: &str, draft: bool| {
        format!(
            r#"{{"number":{n},"draft":{draft},"head":{{"ref":"{rama}","sha":"{SHA}","repo":{{"id":1}}}},"base":{{"ref":"develop","sha":"{SHA}","repo":{{"id":1}}}}}}"#
        )
    };
    m.responder(
        "GET",
        "/repos/o/r/pulls",
        Simulada::json(
            200,
            &format!(
                "[{},{}]",
                pr(12, "feature/task-003-c", false),
                pr(15, "feature/task-004-d", true)
            ),
        ),
    );
    let config = |api: &str| {
        let texto =
            format!("---\nformato: 2\nplataforma:\n  proveedor: \"github\"\n  api: \"{api}\"\n");
        f.subir_a_develop(&clon, &[(".taskcode/config.yml", &texto)], "config");
        f.crudo(&clon, &["fetch", "-q", "origin"]);
    };
    config(&m.base());
    let url = f.crudo(&clon, &["remote", "get-url", "origin"]);
    f.crudo(
        &clon,
        &[
            "remote",
            "set-url",
            "origin",
            "ssh://git@git.ejemplo.test/o/r.git",
        ],
    );
    // `origin` va por ssh a un host inventado (para detectar la plataforma):
    // el «ssh» sirve el remoto bare, como en `tests/toma.rs`, para que el
    // `fetch` de F3-5b no salga sin red.
    let ssh = f.entorno_ssh();
    let mut con_ssh: Vec<(&str, &str)> = ssh
        .iter()
        .map(|(k, v)| {
            (
                k.to_str().expect("variable en UTF-8"),
                v.to_str().expect("valor en UTF-8"),
            )
        })
        .collect();
    // El mock escucha en 127.0.0.1 y `origin` es un host inventado: la
    // maquina lo declara en su lista local (TASK-191). Sin ella, N2:
    // `plataforma=api-otro-host`, el aviso nombra `TC2_API_HOSTS` y el
    // mock no recibe nada.
    let (c, out, err) = tc2(
        &f,
        &clon,
        "es",
        &["board", "--json"],
        &[
            con_ssh.clone(),
            vec![("TC2_TOKEN_AGENTE", "token-de-prueba")],
        ]
        .concat(),
    );
    assert_eq!(c, Some(0), "{out}");
    assert!(out.contains("\"plataforma\":\"api-otro-host\""), "{out}");
    assert!(err.contains("TC2_API_HOSTS"), "{err}");
    assert!(
        m.recibidas().is_empty(),
        "N2: el token salio hacia otro host"
    );
    con_ssh.push(("TC2_API_HOSTS", "127.0.0.1"));
    let mut token = vec![("TC2_TOKEN_AGENTE", "token-de-prueba")];
    token.extend_from_slice(&con_ssh);
    // H5 de la revision 1 de TASK-079: una vez (1 de 4, con la maquina
    // cargada) salio `plataforma` distinto de `ok` aqui sin que se viera cual.
    // No se reprodujo (18 pasadas del binario, 6 a la vez). Si vuelve, el
    // mensaje dice el valor, el paso, lo que tardo (una parada del antivirus
    // de TASK-115 da `sin-red` pasados los 10 s de conexion), el aviso de
    // stderr y lo que recibio el mock.
    let t0 = std::time::Instant::now();
    let (c, out, err) = tc2(&f, &clon, "es", &["board", "--json"], &token);
    let tardo = t0.elapsed();
    assert_eq!(c, Some(0), "{out} {err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let k = &v["claves"];
    assert_eq!(
        k["plataforma"],
        "ok",
        "paso 1 (board --json con token) tardo {tardo:?}; stderr: {err}; recibidas: {}; stdout: {out}",
        m.recibidas().len()
    );
    assert_eq!(k["prs"], serde_json::json!(["TASK-003#12", "TASK-004#15"]));
    assert_eq!(k["borradores"], serde_json::json!(["TASK-004"]));
    assert_eq!(k["revision-sin-pr"], serde_json::json!(["TASK-004"]));
    let recibidas = m.recibidas();
    assert_eq!(recibidas.len(), 1);
    assert_eq!(
        recibidas[0].linea,
        "GET /repos/o/r/pulls?state=open&per_page=100"
    );
    assert_eq!(
        recibidas[0].autorizacion.as_deref(),
        Some("Bearer token-de-prueba")
    );
    // Texto: la columna de PR y los avisos en stderr con codigo 0.
    let (c, out, err) = tc2(&f, &clon, "es", &["board"], &token);
    assert_eq!(c, Some(0));
    assert!(
        out.contains("  TASK-004  Titulo de TASK-004  —     #15 (borrador)\n"),
        "{out}"
    );
    assert_eq!(err, "aviso: en revision sin PR abierto listo: TASK-004\n");
    // `status` no llama; sin token, `sin-credenciales` sin llamar.
    let (c, _, _) = tc2(&f, &clon, "es", &["status"], &token);
    assert_eq!(c, Some(0));
    let (c, out, err) = tc2(&f, &clon, "en", &["board", "--json"], &con_ssh);
    assert_eq!(c, Some(0));
    assert!(out.contains("\"plataforma\":\"sin-credenciales\""), "{out}");
    // Con `--json` los avisos van en espanol con cualquier idioma (TASK-231).
    assert!(err.starts_with("aviso: no se consultaron los PR"), "{err}");
    // Las dos de `board` con token (JSON y texto); ninguna mas.
    assert_eq!(m.recibidas().len(), 2, "status o sin token llamaron");
    // Sin red: nadie escucha en el puerto 1.
    f.crudo(&clon, &["remote", "set-url", "origin", url.trim()]);
    config("http://127.0.0.1:1");
    f.crudo(
        &clon,
        &[
            "remote",
            "set-url",
            "origin",
            "ssh://git@git.ejemplo.test/o/r.git",
        ],
    );
    let (c, out, err) = tc2(&f, &clon, "es", &["board", "--json"], &token);
    assert_eq!(c, Some(0), "{out} {err}");
    assert!(out.contains("\"plataforma\":\"sin-red\""), "{out}");
    assert!(
        out.contains("\"en-revision\":[\"TASK-003\",\"TASK-004\"]"),
        "{out}"
    );
    assert!(
        err.starts_with("aviso: no se consultaron los PR: sin red"),
        "{err}"
    );
}

/// TASK-081 C9 y C10: con filas de transicion de 2020, la tarea en curso
/// cuenta en `inactivas=1` y `board` marca su fila; la en revision con un
/// commit reciente en `origin/<rama>` no, aunque su ultima fila sea igual
/// de antigua. En un clon con el worktree de una tarea que ahora lleva otra
/// persona, `status` y `board` avisan `ya-no-tuyas=` con quien la lleva,
/// codigo 0; sin cache de identidad, no.
#[test]
fn c9_c10_inactivas_y_ya_no_tuyas() {
    let f = Fixture::nueva("tablero-f3-10");
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/personas.yml", PERSONAS)], "personas");
    let vieja = "## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n| 2020-01-01T00:00:00Z | start | manual | persona | 0.1 |\n";
    let md = |id: &str, estado: &str, rama: &str, quien: Option<Asignado>| {
        let mut t = Tarea::nueva(id, &format!("Titulo de {id}"), "2026-01-01");
        t.estado = estado.to_owned();
        t.rama = Some(rama.to_owned());
        t.asignado_a = quien;
        t.escribir(&Cuerpo::leer(vieja))
    };
    let ficheros = [
        (
            "TASK-002/tarea.md",
            md(
                "TASK-002",
                "en-curso",
                "feature/task-002-b",
                Asignado::persona(8, "beto"),
            ),
        ),
        (
            "TASK-003/tarea.md",
            md(
                "TASK-003",
                "en-revision",
                "feature/task-003-c",
                Asignado::persona(7, "ana"),
            ),
        ),
        // Terminada, de beto y con worktree: no es de las abiertas, no se
        // avisa (MEN-1 de TASK-162, TASK-166).
        (
            "TASK-004/tarea.md",
            md(
                "TASK-004",
                "terminada",
                "feature/task-004-d",
                Asignado::persona(8, "beto"),
            ),
        ),
    ];
    f.publicar_estado(&bare, &ficheros);
    // La rama de TASK-003 con un commit de ahora; la de TASK-002 no esta.
    f.crudo(
        &clon,
        &[
            "push",
            "-q",
            "origin",
            "develop:refs/heads/feature/task-003-c",
        ],
    );
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let (c, out, err) = tc2(&f, &clon, "es", &["status", "--json"], &[]);
    assert_eq!((c, err.as_str()), (Some(0), ""), "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["claves"]["inactivas"], "1", "{out}");
    assert!(v["claves"].get("ya-no-tuyas").is_none(), "{out}");
    let (_, texto, _) = tc2(&f, &clon, "es", &["status"], &[]);
    assert!(texto.trim_end().ends_with(" · sin actividad 1"), "{texto}");
    let (c, texto, _) = tc2(&f, &clon, "es", &["board", "--sin-plataforma"], &[]);
    assert_eq!(c, Some(0));
    let fila = |id: &str| {
        texto
            .lines()
            .find(|l| l.starts_with(&format!("  {id}  ")))
            .unwrap_or_default()
            .to_owned()
    };
    assert!(
        fila("TASK-002").contains("· sin actividad hace ") && fila("TASK-002").ends_with(" días"),
        "{texto}"
    );
    assert!(!fila("TASK-003").contains("sin actividad"), "{texto}");
    // C10: ana tiene el worktree de TASK-002, que ahora lleva beto.
    f.crudo(
        &clon,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feature/task-002-b",
            ".taskcodetwo/worktrees/TASK-002",
        ],
    );
    f.crudo(
        &clon,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feature/task-004-d",
            ".taskcodetwo/worktrees/TASK-004",
        ],
    );
    let (c, out, err) = tc2(&f, &clon, "es", &["status", "--json"], &[]);
    assert_eq!(
        (c, err.as_str()),
        (Some(0), ""),
        "sin cache no se avisa: {out}"
    );
    comun::remoto::identificar(&clon, 7, "ana");
    for args in [
        vec!["status", "--json"],
        vec!["board", "--json", "--sin-plataforma"],
    ] {
        let (c, out, err) = tc2(&f, &clon, "es", &args, &[]);
        assert_eq!(c, Some(0), "{args:?}: {out}");
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(
            v["claves"]["ya-no-tuyas"],
            serde_json::json!(["TASK-002"]),
            "{out}"
        );
        assert_eq!(
            err,
            "aviso: TASK-002 ya no es tuya: la lleva @beto; tu worktree sigue en .taskcodetwo/worktrees/TASK-002 y la rama no se ha tocado\n",
            "{args:?}"
        );
    }
    let (_, _, en) = tc2(&f, &clon, "en", &["status"], &[]);
    assert!(
        en.starts_with("warning: TASK-002 is no longer yours: @beto has it"),
        "{en}"
    );
}

/// F8-4 (TASK-061c): la plataforma de `tc2 espejo` contra el mock: la
/// persona 7 de `PERSONAS`, los PR de [`prs`], los `issues` dados y las dos
/// escrituras (crear da el 41).
fn mock_espejo(issues: &[serde_json::Value]) -> Mock {
    let m = Mock::nuevo();
    persona_en(&m, 7);
    let pr = |p: &PrAbierto| {
        format!(
            r#"{{"number":{},"draft":false,"head":{{"ref":"{}","sha":"{SHA}","repo":{{"id":1}}}},"base":{{"ref":"develop","sha":"{SHA}","repo":{{"id":1}}}}}}"#,
            p.numero, p.rama
        )
    };
    let lista: Vec<String> = prs().iter().map(pr).collect();
    m.responder(
        "GET",
        "/repos/o/r/pulls",
        Simulada::json(200, &format!("[{}]", lista.join(","))),
    );
    issues_en(&m, issues);
    m.responder(
        "POST",
        "/repos/o/r/issues",
        Simulada::json(201, "{\"number\":41}"),
    );
    m.responder("PATCH", "/repos/o/r/issues/41", Simulada::json(200, "{}"));
    m
}

/// `tc2 espejo --json` en `clon` con el adaptador GitHub real sobre `m`,
/// con el rol `rol`, en espanol.
fn espejo_en(f: &Fixture, clon: &Path, m: &Mock, rol: Rol) -> Salida {
    espejo_idioma(f, clon, m, rol, Idioma::Es)
}

/// [`espejo_en`] en `idioma`.
fn espejo_idioma(f: &Fixture, clon: &Path, m: &Mock, rol: Rol, idioma: Idioma) -> Salida {
    let g = f.git();
    let base = m.base();
    let conectar = move |p: &Personas| {
        Ok(Conectada {
            plataforma: Box::new(adaptadores::github(&base, "tok", &[rol], p.clone())),
            rol,
        })
    };
    let e = Entorno {
        dir: clon,
        git: &g,
        conectar: &conectar,
    };
    tc2::espejo::orden(&[], true, idioma, &e)
}

/// Las lineas `METODO ruta` de las escrituras recibidas.
fn escrituras(m: &Mock) -> Vec<String> {
    m.recibidas()
        .into_iter()
        .map(|r| r.linea)
        .filter(|l| !l.starts_with("GET "))
        .collect()
}

/// El `body` de la escritura recibida `linea`.
fn cuerpo_escrito(m: &Mock, linea: &str) -> String {
    let r = m
        .recibidas()
        .into_iter()
        .find(|r| r.linea == linea)
        .unwrap_or_else(|| panic!("sin {linea}"));
    let v: serde_json::Value = serde_json::from_str(&r.cuerpo).unwrap();
    v["body"].as_str().unwrap().to_owned()
}

/// La linea de contrato de una salida `--json`, con las claves en orden
/// alfabetico (el de `serde_json`).
fn linea_json(s: &Salida) -> String {
    let v: serde_json::Value = serde_json::from_str(&s.stdout).unwrap();
    let mut l = format!(
        "{} {}",
        v["comando"].as_str().unwrap(),
        v["resultado"].as_str().unwrap()
    );
    for (k, x) in v["claves"].as_object().unwrap() {
        l += &format!(" {k}={}", x.as_str().unwrap_or_default());
    }
    l
}

/// TASK-191 (ronda 2 de revision): con la API en otro host, `espejo` no
/// manda a configurar la clave `plataforma` (ya esta), sino a declarar el
/// host en `TC2_API_HOSTS`; y no habla con nadie.
#[test]
fn espejo_con_la_api_en_otro_host_nombra_tc2_api_hosts() {
    let _serie = serie();
    let f = Fixture::nueva("espejo-api-otro-host");
    let (_, clon, _) = con_estado(&f);
    let g = f.git();
    let conectar = |_: &Personas| Err(Consulta::ApiOtroHost);
    let e = Entorno {
        dir: &clon,
        git: &g,
        conectar: &conectar,
    };
    let s = tc2::espejo::orden(&[], true, Idioma::Es, &e);
    assert_ne!(s.codigo, 0, "{}", s.stdout);
    assert_eq!(
        linea_json(&s),
        "espejo rechazada causa=api-otro-host motivo=plataforma"
    );
    assert!(s.stderr.contains("TC2_API_HOSTS"), "{}", s.stderr);
    assert!(!s.stderr.contains("configura la clave"), "{}", s.stderr);
}

/// F8-4, C1a de TASK-061c: con la persona, `espejo ok issue=41 commit=<12>`
/// y un unico crear, con el titulo, la marca y cada ID de `board --json`
/// sobre el mismo clon.
#[test]
fn c1a_crea_el_issue_con_el_tablero() {
    let _serie = serie();
    let f = Fixture::nueva("espejo-c1a");
    let (_, clon, commit) = con_estado(&f);
    let m = mock_espejo(&[]);
    let s = espejo_en(&f, &clon, &m, Rol::Persona);
    assert_eq!(s.codigo, 0, "{} {}", s.stdout, s.stderr);
    assert_eq!(
        linea_json(&s),
        format!("espejo ok commit={} issue=41", &commit[..12])
    );
    assert_eq!(escrituras(&m), ["POST /repos/o/r/issues"]);
    let r = m
        .recibidas()
        .into_iter()
        .find(|r| r.linea.starts_with("POST"))
        .unwrap();
    let post: serde_json::Value = serde_json::from_str(&r.cuerpo).unwrap();
    assert_eq!(post["title"], "Tablero de TaskCode");
    let cuerpo = post["body"].as_str().unwrap();
    assert!(
        cuerpo.starts_with(tc2::plataforma::MARCA_ESPEJO),
        "{cuerpo}"
    );
    let g = f.git();
    let conectar = |_: &Personas| {
        Ok(Conectada {
            plataforma: Box::new(Doble(Falsa(Ok(prs())))),
            rol: Rol::Agente,
        })
    };
    let e = Entorno {
        dir: &clon,
        git: &g,
        conectar: &conectar,
    };
    let board = tablero::orden_board(&[], true, Idioma::Es, &e);
    let v: serde_json::Value = serde_json::from_str(&board.stdout).unwrap();
    let mut ids = 0;
    for grupo in ["en-diseno", "en-curso", "en-revision", "listas"] {
        for id in v["claves"][grupo].as_array().unwrap() {
            let id = id.as_str().unwrap();
            assert!(cuerpo.contains(id), "{grupo} {id}: {cuerpo}");
            ids += 1;
        }
    }
    assert_eq!(ids, 5, "las cinco abiertas de con_estado");
    // Los PR se cruzan como en `board`.
    assert!(cuerpo.contains("#14") && cuerpo.contains("#12"), "{cuerpo}");
}

/// F8-4, C1b de TASK-061c: repetir sin cambios no escribe (`sin-cambios`);
/// tras un cambio de estado en el remoto, `actualizado=si` con el commit
/// nuevo y un `PATCH` del mismo issue, sin crear otro.
#[test]
fn c1b_cambio_de_estado_actualiza_el_mismo() {
    let _serie = serie();
    let f = Fixture::nueva("espejo-c1b");
    let (bare, clon, commit) = con_estado(&f);
    let m = mock_espejo(&[]);
    assert_eq!(espejo_en(&f, &clon, &m, Rol::Persona).codigo, 0);
    let v1 = cuerpo_escrito(&m, "POST /repos/o/r/issues");

    let m = mock_espejo(&[issue(41, 7, &v1, false)]);
    let s = espejo_en(&f, &clon, &m, Rol::Persona);
    assert_eq!(
        linea_json(&s),
        format!("espejo sin-cambios commit={} issue=41", &commit[..12])
    );
    assert!(escrituras(&m).is_empty(), "{:?}", escrituras(&m));

    let nuevo = f.publicar_estado(
        &bare,
        &[(
            "TASK-005/tarea.md",
            tarea(
                "TASK-005",
                "en-curso",
                Some("feature/task-005-e"),
                Some("ana"),
            ),
        )],
    );
    assert_ne!(nuevo, commit);
    let m = mock_espejo(&[issue(41, 7, &v1, false)]);
    let s = espejo_en(&f, &clon, &m, Rol::Persona);
    assert_eq!(
        linea_json(&s),
        format!("espejo ok actualizado=si commit={} issue=41", &nuevo[..12])
    );
    assert_eq!(escrituras(&m), ["PATCH /repos/o/r/issues/41"]);
    let v2 = cuerpo_escrito(&m, "PATCH /repos/o/r/issues/41");
    assert!(
        v2.contains(&nuevo[..12]) && !v2.contains(&commit[..12]),
        "{v2}"
    );
}

/// F8-4, C2a de TASK-061c: `espejo` no cambia la rama de estado (en el
/// remoto ni en el clon) ni `tareas/`; sin la persona se niega sin llamar a
/// la plataforma.
#[test]
fn c2a_no_escribe_en_la_rama_de_estado() {
    let _serie = serie();
    let f = Fixture::nueva("espejo-c2a");
    let (bare, clon, _) = con_estado(&f);
    assert!(estado::montar(&f.git(), &clon).resultado.es_exito());
    escribir(&clon.join("tareas"), "TASK-005/notas.txt", "sin publicar\n");
    let (antes, punta) = (foto(&f, &clon), f.punta(&bare));
    let m = mock_espejo(&[]);
    assert_eq!(espejo_en(&f, &clon, &m, Rol::Persona).codigo, 0);
    assert_eq!(escrituras(&m).len(), 1);
    assert_eq!(foto(&f, &clon), antes);
    assert_eq!(f.punta(&bare), punta);

    let m = mock_espejo(&[]);
    let s = espejo_en(&f, &clon, &m, Rol::Agente);
    assert_eq!(
        (s.codigo, linea_json(&s)),
        (3, "espejo rechazada motivo=identidad".to_owned())
    );
    assert!(m.recibidas().is_empty(), "sin llamadas");
    assert!(s.stderr.contains("TC2_TOKEN_PERSONA"), "{}", s.stderr);

    // D2 del plan: si no se pueden leer los PR, falla sin escribir.
    let roto = Mock::nuevo();
    persona_en(&roto, 7);
    roto.responder("GET", "/repos/o/r/pulls", Simulada::json(403, "{}"));
    // El resto, servido: si no escribe es por los PR.
    issues_en(&roto, &[]);
    roto.responder(
        "POST",
        "/repos/o/r/issues",
        Simulada::json(201, "{\"number\":41}"),
    );
    let s = espejo_en(&f, &clon, &roto, Rol::Persona);
    assert_ne!(s.codigo, 0, "{}", s.stdout);
    assert!(linea_json(&s).starts_with("espejo "), "{}", s.stdout);
    assert!(escrituras(&roto).is_empty(), "{:?}", escrituras(&roto));
    assert_eq!(foto(&f, &clon), antes);
}

/// F8-4, C2b de TASK-061c: un espejo editado en la web se sobrescribe con
/// el tablero, y lo editado no sale en la salida ni llega al estado.
#[test]
fn c2b_edicion_en_la_plataforma_se_sobrescribe() {
    let _serie = serie();
    let f = Fixture::nueva("espejo-c2b");
    let (bare, clon, _) = con_estado(&f);
    assert!(estado::montar(&f.git(), &clon).resultado.es_exito());
    let editado = format!("{}\nEDITADO A MANO", tc2::plataforma::MARCA_ESPEJO);
    let (antes, punta) = (foto(&f, &clon), f.punta(&bare));
    // D1 del plan: en el idioma de quien la lanza.
    let m = mock_espejo(&[issue(41, 7, &editado, false)]);
    let s = espejo_idioma(&f, &clon, &m, Rol::Persona, Idioma::En);
    assert!(
        linea_json(&s).starts_with("espejo ok actualizado=si "),
        "{}",
        s.stdout
    );
    assert_eq!(escrituras(&m), ["PATCH /repos/o/r/issues/41"]);
    let escrito = cuerpo_escrito(&m, "PATCH /repos/o/r/issues/41");
    assert!(
        !escrito.contains("EDITADO")
            && escrito.contains("TASK-002")
            && escrito.contains(
                "
Board · commit "
            ),
        "{escrito}"
    );
    assert!(!format!("{}{}", s.stdout, s.stderr).contains("EDITADO"));
    assert_eq!(foto(&f, &clon), antes);
    // La rama de estado del remoto, la misma: lo editado no llega.
    assert_eq!(f.punta(&bare), punta);
}

/// F8-4, ronda 1 de TASK-061c: `espejo` se niega sin escribir y sin hablar
/// con la plataforma si no pudo traer la rama de estado (decision de la
/// persona: no pisar con un tablero viejo), con el aviso de frescura en
/// stderr; con argumentos de mas (por el binario: el despacho de `lib.rs`
/// llega a `espejo`) y sin plataforma reconocida, tambien.
#[test]
fn espejo_se_niega_sin_escribir() {
    let _serie = serie();
    let f = Fixture::nueva("espejo-niega");
    let (bare, clon, _) = con_estado(&f);
    // El remoto va por delante y `origin` no responde.
    f.publicar_estado(
        &bare,
        &[(
            "TASK-005/tarea.md",
            tarea(
                "TASK-005",
                "en-curso",
                Some("feature/task-005-e"),
                Some("ana"),
            ),
        )],
    );
    let url = f.crudo(&clon, &["remote", "get-url", "origin"]);
    let nada = f.raiz.join("no-existe.git");
    f.crudo(
        &clon,
        &["remote", "set-url", "origin", nada.to_str().unwrap()],
    );
    let m = mock_espejo(&[issue(41, 7, "otro", false)]);
    let s = espejo_en(&f, &clon, &m, Rol::Persona);
    assert_eq!(s.codigo, 3, "{} {}", s.stdout, s.stderr);
    let linea = linea_json(&s);
    assert!(
        linea.starts_with("espejo rechazada motivo=sin-frescura remoto=")
            && linea.contains(" sincronizado="),
        "{linea}"
    );
    assert!(m.recibidas().is_empty(), "{:?}", escrituras(&m));
    assert!(
        s.stderr.contains("no escribe sin traer") && s.stderr.contains("aviso: origin"),
        "{}",
        s.stderr
    );
    f.crudo(&clon, &["remote", "set-url", "origin", url.trim()]);

    let (c, out, err) = tc2(&f, &clon, "es", &["espejo", "x"], &[]);
    assert_eq!(
        (c, out.as_str(), err.as_str()),
        (
            Some(2),
            "espejo uso motivo=argumentos\n",
            "uso: espejo [--json]\n"
        )
    );

    let g = f.git();
    let conectar = |_: &Personas| Err(Consulta::NoConfigurada);
    let e = Entorno {
        dir: &clon,
        git: &g,
        conectar: &conectar,
    };
    let s = tc2::espejo::orden(&[], true, Idioma::Es, &e);
    assert_eq!(
        (s.codigo, linea_json(&s)),
        (3, "espejo rechazada motivo=plataforma".to_owned())
    );
    assert!(s.stderr.contains("clave plataforma"), "{}", s.stderr);
}
