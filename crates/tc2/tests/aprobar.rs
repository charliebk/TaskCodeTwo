//! F4-2 (TASK-037): `tc2 approve` contra un remoto bare de verdad.
//!
//! El rechazo del agente se prueba con el binario (sin terminal, quien lo
//! lanza sale de la cache de identidad). La aprobacion de la persona, que el
//! binario solo da con terminal y un token real, se prueba con la biblioteca
//! (`plan::aprobar_en` con `Quien::Persona`, como `tests/liberar.rs`) y una
//! firma SSH real con una clave desechable sin frase (`gpg.format=ssh` y
//! `user.signingkey` por `GIT_CONFIG_COUNT`, sin tocar la configuracion del
//! usuario).
//!
//! Como en `tests/plan.rs`: `origin` apunta a `ssh://git@github.com/o/r.git`
//! y el transporte ssh se sustituye con `GIT_SSH_COMMAND`.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::ffi::OsString;
use std::path::Path;

use comun::{
    Fixture, correr,
    remoto::{
        CONFIG_AUTOMATICO, FUNC, Preparar, como_persona, con_firma, cuenta, guardar_plan,
        plan_redactado, planificada, preparar_hito, verificar_firma,
    },
    valor,
};
use tc2::estado;
use tc2::plan::{aprobar_en, aprobar_hito_en};

const RAMA_ESTADO: &str = estado::RAMA;
const PLAN: &str = "TASK-001/planificacion/plan-final.md";

/// `tc2 <args>` con el entorno dado: (codigo, la unica linea de stdout, stderr).
fn tc2_con(
    dir: &Path,
    entorno: Vec<(OsString, OsString)>,
    args: &[&str],
) -> (Option<i32>, String, String) {
    let (c, out, err) = correr(dir, entorno, args);
    // TASK-231: en un exito los avisos van tras la linea, no a stderr.
    if c == Some(0) {
        assert!(err.is_empty(), "stderr en un exito: {err}");
    } else {
        assert_eq!(out.lines().count(), 1, "{out}");
    }
    let linea = out.lines().next().unwrap_or_default();
    (c, linea.to_owned(), err)
}

fn tc2(f: &Fixture, dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let (c, out, _) = tc2_con(dir, f.entorno_ssh(), args);
    (c, out)
}

/// Criterio 1 (E2E): el agente (sin terminal) no aprueba: `approve
/// rechazada motivo=identidad rol=persona` y el remoto intacto, tambien con
/// `--decidido-por automatico` (que ni existe: `uso`).
#[test]
fn c1_el_agente_no_aprueba_y_el_remoto_queda_intacto() {
    let f = Fixture::nueva("approve-c1");
    let (bare, a) = planificada(&f);
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let antes = f.huella(&bare, &a);
    let (c, out, err) = tc2_con(&a, f.entorno_ssh(), &["approve", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(
        out,
        "approve rechazada id=TASK-001 motivo=identidad rol=persona"
    );
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.contains("RR-04"), "{err}");
    let (c, out) = tc2(
        &f,
        &a,
        &["approve", "TASK-001", "--decidido-por", "automatico"],
    );
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "approve uso motivo=decidido-por")
    );
    // MEN-3 de la revision: un fichero de cambios que no existe es `uso`.
    let (c, out) = tc2(
        &f,
        &a,
        &["approve", "TASK-001", "--pedir-cambios", "nofichero"],
    );
    assert_eq!((c, out.as_str()), (Some(2), "approve uso motivo=no-se-lee"));
    assert_eq!(f.huella(&bare, &a), antes);
    assert!(
        f.crudo(
            &bare,
            &["show", &format!("{RAMA_ESTADO}:TASK-001/tarea.md")]
        )
        .contains("\nplan_aprobado: false\n")
    );
}

/// Criterio 3 (E2E, firma SSH real): la persona aprueba; el commit verifica
/// con `allowed_signers`, su `Plan-Blob` es el blob de `plan-final.md` de
/// ese commit, la tarea queda con `plan_aprobado: true` y la fila
/// `approve | automatico | persona`. Repetir no firma otra vez
/// (`sin-cambios`). Con `commit.gpgSign=true`, `plan guardar` sigue sin
/// firmar: solo `approve` firma.
#[test]
fn c3_la_persona_aprueba_con_su_firma_y_el_plan_blob() {
    let f = Fixture::nueva("approve-c3");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    let firma = con_firma(f.entorno_ssh(), &clave);
    guardar_plan(&f, &a, firma.clone(), &plan_redactado());
    let guardado = f.punta(&bare);
    let cuerpo = f.crudo(&bare, &["cat-file", "-p", &guardado]);
    assert!(!cuerpo.contains("gpgsig"), "plan guardar firmo: {cuerpo}");

    let out = como_persona(&a, firma.clone(), cuenta(1001, "ana"), |e| {
        aprobar_en(e, "TASK-001")
    });
    assert!(out.starts_with("approve ok id=TASK-001 commit="), "{out}");
    let sha = f.punta(&bare);
    assert_eq!(valor(&out, "commit"), sha.get(..12), "{out}");
    verificar_firma(&f, &bare, &clave, &sha);
    let trailer = f.crudo(
        &bare,
        &[
            "log",
            "-1",
            "--format=%(trailers:key=Plan-Blob,valueonly)",
            &sha,
        ],
    );
    let blob = f.crudo(&bare, &["rev-parse", &format!("{sha}:{PLAN}")]);
    assert_eq!(trailer.trim(), blob.trim());
    let md = f.crudo(&bare, &["show", &format!("{sha}:TASK-001/tarea.md")]);
    assert!(md.contains("\nplan_aprobado: true\n"), "{md}");
    let fila = md.lines().last().unwrap();
    assert!(
        fila.ends_with(&format!(
            " | approve | automatico | persona | {} |",
            tc2::VERSION
        )),
        "{fila}"
    );
    // Repetir: nada que escribir ni que firmar.
    let otra = como_persona(&a, firma, cuenta(1001, "ana"), |e| {
        aprobar_en(e, "TASK-001")
    });
    assert!(
        otra.starts_with("approve sin-cambios id=TASK-001"),
        "{otra}"
    );
    assert_eq!(f.punta(&bare), sha);
}

/// Criterio 3 (E2E): con una clave que no firma (no existe), `approve
/// rechazada motivo=firma` y el remoto intacto.
#[test]
fn c3_una_clave_que_no_firma_rechaza_sin_publicar() {
    let f = Fixture::nueva("approve-firma");
    let (bare, a) = planificada(&f);
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let antes = f.huella(&bare, &a);
    let out = como_persona(
        &a,
        con_firma(f.entorno_ssh(), &f.raiz.join("no-existe")),
        cuenta(1001, "ana"),
        |e| aprobar_en(e, "TASK-001"),
    );
    assert_eq!(out, "approve rechazada id=TASK-001 motivo=firma");
    assert_eq!(f.huella(&bare, &a), antes);
}

/// Criterio 3 (E2E): el esqueleto de `plan-final.md` no se aprueba.
#[test]
fn c3_el_esqueleto_no_se_aprueba() {
    let f = Fixture::nueva("approve-esqueleto");
    let (bare, a) = planificada(&f);
    let antes = f.huella(&bare, &a);
    let clave = f.clave_ssh();
    let out = como_persona(
        &a,
        con_firma(f.entorno_ssh(), &clave),
        cuenta(1001, "ana"),
        |e| aprobar_en(e, "TASK-001"),
    );
    assert_eq!(out, "approve rechazada id=TASK-001 motivo=plan-esqueleto");
    assert_eq!(f.huella(&bare, &a), antes);
}

/// TASK-170a (E2E): un plan sin `## Reutilizacion (Regla 4D)` rellena no se
/// aprueba (`plan-sin-reutilizacion-4d`) y el remoto queda intacto.
#[test]
fn un_plan_sin_reutilizacion_4d_no_se_aprueba() {
    let f = Fixture::nueva("approve-reutilizacion");
    let (bare, a) = planificada(&f);
    guardar_plan(&f, &a, f.entorno_ssh(), "# Plan\n\nhecho\n");
    let antes = f.huella(&bare, &a);
    let out = como_persona(
        &a,
        con_firma(f.entorno_ssh(), &f.clave_ssh()),
        cuenta(1001, "ana"),
        |e| aprobar_en(e, "TASK-001"),
    );
    assert_eq!(
        out,
        "approve rechazada id=TASK-001 motivo=plan-sin-reutilizacion-4d"
    );
    assert_eq!(f.huella(&bare, &a), antes);
}

/// D1a (E2E): el agente pide cambios con `--pedir-cambios` (publica
/// `cambios-pedidos-1.md`) y el siguiente `plan`, con los mismos roles, abre
/// la ronda 2.
#[test]
fn d1a_pedir_cambios_y_plan_abre_la_ronda_2() {
    let f = Fixture::nueva("approve-d1a");
    let (bare, a) = planificada(&f);
    let cambios = f.raiz.join("cambios.md");
    std::fs::write(&cambios, "Falta el plan de pruebas\n").unwrap();
    let ruta = cambios.to_str().unwrap();
    let (c, out) = tc2(&f, &a, &["approve", "TASK-001", "--pedir-cambios", ruta]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("approve ok id=TASK-001 commit="), "{out}");
    assert_eq!(
        valor(&out, "cambios-pedidos"),
        Some("cambios-pedidos-1.md"),
        "{out}"
    );
    assert_eq!(
        f.crudo(
            &bare,
            &[
                "show",
                &format!("{RAMA_ESTADO}:TASK-001/planificacion/brainstorm/cambios-pedidos-1.md")
            ]
        ),
        "Falta el plan de pruebas\n"
    );
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "ronda"), Some("2"), "{out}");
    // Otros cambios sobre la ronda 2 abierta, si; repetirlos, sin cambios.
    let (c, out) = tc2(&f, &a, &["approve", "TASK-001", "--pedir-cambios", ruta]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "ronda"), Some("2"), "{out}");
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &a, &["approve", "TASK-001", "--pedir-cambios", ruta]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("approve sin-cambios"), "{out}");
    assert_eq!(f.punta(&bare), p);
}

// --- F4-3 (TASK-038): `tc2 approve --hito <n>` ---

/// C1 de TASK-038 (E2E, firma SSH real): `approve --hito 4` aprueba los
/// diez planes del sprint 4 en un unico commit nuevo, que verifica con
/// `allowed_signers`, con diez `Plan-Blob` iguales a los blobs de cada
/// `plan-final.md` de ese commit, la linea `Operacion: approve-hito|4|...`
/// y `aprobadas=` con las diez; la del sprint 3 no se toca. Cada tarea
/// lleva la misma fila `approve | automatico | persona`. Repetir no firma
/// otra vez.
#[test]
fn f4_3_approve_hito_aprueba_diez_en_un_commit_firmado() {
    let f = Fixture::nueva("approve-hito");
    let (bare, a) = preparar_hito(&f, 10);
    let clave = f.clave_ssh();
    let firma = con_firma(f.entorno_ssh(), &clave);
    let antes = f.punta(&bare);

    let out = como_persona(&a, firma.clone(), cuenta(1001, "ana"), |e| {
        aprobar_hito_en(e, 4)
    });
    println!("{out}");
    assert!(out.starts_with("approve ok hito=4 commit="), "{out}");
    let ids: Vec<String> = (1..=10).map(|i| format!("TASK-{i:03}")).collect();
    assert_eq!(
        valor(&out, "aprobadas"),
        Some(ids.join(",").as_str()),
        "{out}"
    );
    let sha = f.punta(&bare);
    assert_eq!(valor(&out, "commit"), sha.get(..12), "{out}");
    // Un unico commit nuevo sobre el de antes.
    let padre = f.crudo(&bare, &["rev-parse", &format!("{sha}^")]);
    assert_eq!(padre.trim(), antes);
    verificar_firma(&f, &bare, &clave, &sha);

    let trailers = f.crudo(
        &bare,
        &[
            "log",
            "-1",
            "--format=%(trailers:key=Plan-Blob,valueonly)",
            &sha,
        ],
    );
    let trailers: Vec<&str> = trailers.lines().filter(|l| !l.is_empty()).collect();
    let blobs: Vec<String> = ids
        .iter()
        .map(|id| {
            f.crudo(
                &bare,
                &[
                    "rev-parse",
                    &format!("{sha}:{id}/planificacion/plan-final.md"),
                ],
            )
            .trim()
            .to_owned()
        })
        .collect();
    assert_eq!(trailers, blobs);
    let cuerpo = f.crudo(&bare, &["log", "-1", "--format=%B", &sha]);
    assert!(
        cuerpo.contains("\nOperacion: approve-hito|4|1001|ana\n"),
        "{cuerpo}"
    );

    let mut filas = Vec::new();
    for id in &ids {
        let md = f.crudo(&bare, &["show", &format!("{sha}:{id}/tarea.md")]);
        assert!(md.contains("\nplan_aprobado: true\n"), "{md}");
        let fila = md.lines().last().unwrap().to_owned();
        assert!(
            fila.ends_with(&format!(
                " | approve | automatico | persona | {} |",
                tc2::VERSION
            )),
            "{fila}"
        );
        filas.push(fila);
    }
    filas.dedup();
    assert_eq!(filas.len(), 1, "{filas:?}");
    let otra = f.crudo(&bare, &["show", &format!("{sha}:TASK-011/tarea.md")]);
    assert!(otra.contains("\nplan_aprobado: false\n"), "{otra}");
    let cambiados = f.crudo(&bare, &["diff", "--name-only", &antes, &sha]);
    let mut esperados: Vec<String> = ids.iter().map(|id| format!("{id}/tarea.md")).collect();
    esperados.push("ROADMAP.md".to_owned());
    esperados.sort();
    let mut cambiados: Vec<String> = cambiados.lines().map(str::to_owned).collect();
    cambiados.sort();
    assert!(
        cambiados.iter().all(|c| esperados.contains(c)),
        "{cambiados:?}"
    );

    // Repetir: nada que escribir ni que firmar.
    let otra = como_persona(&a, firma, cuenta(1001, "ana"), |e| aprobar_hito_en(e, 4));
    println!("{otra}");
    assert!(otra.starts_with("approve sin-cambios hito=4"), "{otra}");
    assert_eq!(f.punta(&bare), sha);
}

/// C1 de TASK-038 (E2E): todo o nada (D2a). Con una tarea del hito aun
/// `planificada` y sin plan, `rechazada motivo=no-listas
/// tareas=TASK-004:estado-no-valido` y el remoto intacto: las otras dos,
/// listas, tampoco se aprueban ni se firma nada.
#[test]
fn f4_3_approve_hito_todo_o_nada() {
    let f = Fixture::nueva("approve-hito-nada");
    let (bare, a) = preparar_hito(&f, 2);
    let mut v = vec!["new"];
    v.extend_from_slice(FUNC);
    v.extend_from_slice(&["--sprint", "4"]);
    let (c, out) = tc2(&f, &a, &v);
    assert_eq!(c, Some(0), "{out}");
    let antes = f.huella(&bare, &a);
    let clave = f.clave_ssh();
    let out = como_persona(
        &a,
        con_firma(f.entorno_ssh(), &clave),
        cuenta(1001, "ana"),
        |e| aprobar_hito_en(e, 4),
    );
    println!("{out}");
    assert_eq!(
        out,
        "approve rechazada hito=4 motivo=no-listas tareas=TASK-004:estado-no-valido"
    );
    assert_eq!(f.huella(&bare, &a), antes);
}

/// C2 de TASK-038 (E2E sin firma): el agente no aprueba un hito
/// (`rechazada motivo=identidad rol=persona`, remoto intacto); `--hito`
/// con ID, con `--pedir-cambios` o con un hito que no es un numero, `uso`.
#[test]
fn f4_3_approve_hito_agente_y_uso() {
    let f = Fixture::nueva("approve-hito-uso");
    let (bare, a) = planificada(&f);
    let antes = f.huella(&bare, &a);
    let (c, out, err) = tc2_con(&a, f.entorno_ssh(), &["approve", "--hito", "4"]);
    println!("{out}");
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(out, "approve rechazada hito=4 motivo=identidad rol=persona");
    assert!(err.contains("RR-04"), "{err}");
    for (args, motivo) in [
        (vec!["approve", "TASK-001", "--hito", "4"], "hito-con-id"),
        (vec!["approve", "--hito", "4", "TASK-001"], "hito-con-id"),
        (
            vec!["approve", "--hito", "4", "--pedir-cambios", "x.md"],
            "hito-con-pedir-cambios",
        ),
        (vec!["approve", "--hito", "x"], "hito-invalido"),
        (vec!["approve", "--hito"], "sin-hito"),
    ] {
        let (c, out) = tc2(&f, &a, &args);
        println!("{out}");
        assert_eq!(
            (c, out.as_str()),
            (Some(2), format!("approve uso motivo={motivo}").as_str()),
            "{args:?}"
        );
    }
    assert_eq!(f.huella(&bare, &a), antes);
}

/// `tc2 <args>` en `dir` sin ssh (un clon del bare por ruta) y con la
/// carpeta de Claude Code `claude`: (codigo, stdout, stderr).
fn tc2_local(
    f: &Fixture,
    dir: &Path,
    claude: &Path,
    args: &[&str],
) -> (Option<i32>, String, String) {
    let mut e = f.entorno();
    e.push(("CLAUDE_CONFIG_DIR".into(), claude.as_os_str().to_owned()));
    correr(dir, e, args)
}

/// F4-6, criterio 3 (E2E): `plan` con «check» en un criterio detecta
/// `puertas-seguridad`, da 2 roles y el unificador (S03, S05) y congela la
/// senal en `roles.diseno.senales`; el agente que falta en el inventario va
/// con `no-instalado` y su peticion se escribe igual; `approve` muestra a la
/// persona los dominios con su senal y los roles que firma; con el texto
/// reescrito sin la palabra, la revision (`tc2 revisoras --tarea`, el camino
/// de CI) mantiene el aviso `dominio-sin-revisora` (S11) por la senal
/// congelada; y `doctor --recursos` lista el agente anotado que no esta.
#[test]
fn plan_approve_review_usan_la_seleccion() {
    let f = Fixture::nueva("approve-seleccion");
    let claude = comun::claude_con_brainstorm(&f.raiz, &["riesgos"]);
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[&[
            "Puertas",
            "--objetivo",
            "Una funcion nueva",
            "--criterio",
            "el check pasa",
        ]],
        ..Preparar::default()
    });
    let mut e = f.entorno_ssh();
    e.push(("CLAUDE_CONFIG_DIR".into(), claude.as_os_str().to_owned()));
    let (c, out, err) = tc2_con(&a, e, &["plan", "TASK-001"]);
    assert_eq!(c, Some(0), "{out} {err}");
    assert_eq!(valor(&out, "roles"), Some("arquitectura,riesgos"), "{out}");
    assert_eq!(valor(&out, "forma"), Some("unificador"), "{out}");
    assert_eq!(valor(&out, "dominios"), Some("puertas-seguridad"), "{out}");
    assert_eq!(
        valor(&out, "avisos"),
        Some("no-instalado:taskcodetwo:brainstorm-riesgos"),
        "{out}"
    );
    let md = f.crudo(
        &bare,
        &["show", &format!("{RAMA_ESTADO}:TASK-001/tarea.md")],
    );
    assert!(
        md.contains("reglas: [\"M04\", \"S02\", \"S03\", \"S05\", \"S14\"], senales: [\"puertas-seguridad:palabra:check\"], avisos: [\"no-instalado:taskcodetwo:brainstorm-riesgos\"]"),
        "{md}"
    );
    let riesgos = f.crudo(
        &bare,
        &[
            "show",
            &format!(
                "{RAMA_ESTADO}:TASK-001/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md"
            ),
        ],
    );
    assert!(
        riesgos.contains("lanzalo con el agente `taskcodetwo:brainstorm-riesgos`"),
        "{riesgos}"
    );

    // approve: la persona ve lo que firma.
    let clave = f.clave_ssh();
    let firma = con_firma(f.entorno_ssh(), &clave);
    guardar_plan(&f, &a, firma.clone(), &plan_redactado());
    let out = como_persona(&a, firma, cuenta(1001, "ana"), |e| {
        aprobar_en(e, "TASK-001")
    });
    assert!(out.starts_with("approve ok id=TASK-001 commit="), "{out}");
    assert_eq!(
        valor(&out, "dominios"),
        Some("puertas-seguridad:palabra:check"),
        "{out}"
    );
    assert_eq!(valor(&out, "roles"), Some("2"), "{out}");
    assert_eq!(valor(&out, "modelo-diseno"), Some("sonnet"), "{out}");

    // El agente reescribe el texto sin la palabra despues de aprobar.
    f.crudo(
        &f.raiz,
        &[
            "clone",
            "-q",
            "-b",
            RAMA_ESTADO,
            bare.to_str().unwrap(),
            "e2",
        ],
    );
    let e2 = f.raiz.join("e2");
    let t = std::fs::read_to_string(e2.join("TASK-001/tarea.md")).unwrap();
    assert!(t.contains("el check pasa"), "{t}");
    std::fs::write(
        e2.join("TASK-001/tarea.md"),
        t.replace("el check pasa", "la validacion pasa"),
    )
    .unwrap();
    f.crudo(&e2, &["commit", "-q", "-am", "reescribe el texto"]);
    f.crudo(&e2, &["push", "-q", "origin", RAMA_ESTADO]);

    // La revision (camino de CI) sigue viendo el dominio por lo congelado.
    f.crudo(&f.raiz, &["clone", "-q", bare.to_str().unwrap(), "b"]);
    let b = f.raiz.join("b");
    let rutas = f.raiz.join("rutas.txt");
    std::fs::write(&rutas, "src/a.rs\n").unwrap();
    let (c, out, err) = tc2_local(
        &f,
        &b,
        &claude,
        &[
            "revisoras",
            "--tarea",
            "TASK-001",
            "--rutas",
            rutas.to_str().unwrap(),
        ],
    );
    assert_eq!(c, Some(0), "{out} {err}");
    let avisos = valor(&out, "avisos").unwrap_or_default();
    assert!(
        avisos.contains("dominio-sin-revisora:puertas-seguridad"),
        "{out}"
    );
    assert!(
        valor(&out, "reglas").unwrap_or_default().contains("S11"),
        "{out}"
    );

    // doctor --recursos: el agente anotado que no esta instalado.
    let (_, out, _) = tc2_local(&f, &b, &claude, &["doctor", "--recursos"]);
    let linea = out
        .lines()
        .find(|l| l.contains("brainstorm-riesgos"))
        .unwrap_or_else(|| panic!("{out}"));
    assert!(
        linea.contains("falla motivo=no-instalado tipo=agente"),
        "{linea}"
    );
    assert!(linea.contains("tarea=TASK-001"), "{linea}");
}

// --- TASK-245 (F11-9b): el camino confirmado (`approve --confirmar so`) ---

/// El agente como `quien` del entorno: el camino confirmado no lo usa (si lo
/// usara, `approve` se rechazaria por identidad y el control positivo
/// saldria rojo).
fn agente() -> Result<tc2::identidad::Quien, tc2::contrato::Informe> {
    Ok(tc2::identidad::Quien::Agente(cuenta(1001, "ana")))
}

/// El motivo con que el confirmador real rechaza la clave desechable sin
/// frase (el canario: nunca se llega a Windows Hello). En Windows,
/// `clave-sin-proteger` (o `confirmacion` sin el OpenSSH del sistema); fuera,
/// `confirmacion-no-disponible`.
fn motivo_del_canario() -> &'static str {
    if !cfg!(windows) {
        "confirmacion-no-disponible"
    } else if Path::new(tc2::presencia::SSH_KEYGEN_SISTEMA).is_file() {
        "clave-sin-proteger"
    } else {
        "confirmacion"
    }
}

/// El entorno de git con la firma de `clave` y la raiz de datos de la
/// fixture (TASK-266): el binario con `--confirmar so` toma alli el cerrojo
/// de la confirmacion, no en el perfil real.
fn firmado_aislado(f: &Fixture, clave: &Path) -> Vec<(OsString, OsString)> {
    let mut e = con_firma(f.entorno_ssh(), clave);
    e.extend(f.entorno_datos());
    e
}

/// `approve` confirmado de TASK-001 en `a` con `c` y el entorno de git `e`.
fn aprobar_confirmado(
    a: &Path,
    e: Vec<(OsString, OsString)>,
    c: &tc2::presencia::Confirmacion<'_>,
) -> String {
    comun::remoto::con_quien(a, e, &agente, tc2::fecha::ahora(), |e| {
        tc2::plan::aprobar_confirmado(e, "TASK-001", c)
    })
}

/// T1.1 (C1, TASK-245): sin confirmacion concedida, `approve` no escribe.
/// Con cada veredicto que no concede (construido explicito), la linea entera
/// con su motivo, el remoto y el clon intactos (`huella`), el confirmador
/// pedido exactamente una vez y el token ninguna (decision 2), aunque la
/// persona estaria disponible.
#[test]
fn t1_1_sin_confirmacion_approve_no_escribe() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, no_conceden, resolver};
    let f = Fixture::nueva("approve-245-t11");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let antes = f.huella(&bare, &a);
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
        let out = aprobar_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &c);
        assert_eq!(
            out,
            format!("approve rechazada id=TASK-001 motivo={motivo}"),
            "{v:?}"
        );
        assert_eq!(f.huella(&bare, &a), antes, "{v:?}");
        assert_eq!(r.cuantas("confirmar approve TASK-001 "), 1, "{v:?}");
        assert_eq!(
            r.lineas().len(),
            1,
            "sin token ni resolver: {:?}",
            r.lineas()
        );
    }
}

/// T1.2 (C1, control positivo) y T1.3 (el gesto va antes que el token y ata
/// la version): con la firma del desafio concedida de verdad (clave
/// desechable) y el token de una persona de la lista, sale `approve ok`, la
/// rama de estado del remoto avanza exactamente un commit, firmado, y su
/// `Plan-Blob` es la version que se confirmo. El orden es gesto, token y
/// quien; con el agente como `quien` del entorno (no cuenta).
#[test]
fn t1_2_con_confirmacion_y_persona_sale_un_commit() {
    use comun::presencia::{FirmaDesechable, Registro, TOKEN_PERSONA, Tokens, resolver};
    let f = Fixture::nueva("approve-245-t12");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let antes = f.punta(&bare);
    let blob = f.crudo(&bare, &["rev-parse", &format!("{RAMA_ESTADO}:{PLAN}")]);
    let r = Registro::default();
    let confirmador = FirmaDesechable {
        clave: clave.clone(),
        registro: &r,
    };
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let out = aprobar_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &c);
    assert!(out.starts_with("approve ok id=TASK-001 commit="), "{out}");
    let sha = f.punta(&bare);
    let nuevos = f.crudo(&bare, &["rev-list", "--count", &format!("{antes}..{sha}")]);
    assert_eq!(nuevos.trim(), "1");
    verificar_firma(&f, &bare, &clave, &sha);
    let trailer = f.crudo(
        &bare,
        &[
            "log",
            "-1",
            "--format=%(trailers:key=Plan-Blob,valueonly)",
            &sha,
        ],
    );
    assert_eq!(trailer.trim(), blob.trim());
    assert_eq!(
        r.lineas(),
        [
            format!("confirmar approve TASK-001 {}", blob.trim()),
            "token".to_owned(),
            "resolver".to_owned(),
        ]
    );
}

/// T1.3 (C1): si el plan cambia entre el gesto y el sello (un v2 publicado
/// mientras la persona confirma), `rechazada motivo=version-cambiada` y
/// ningun commit de `approve`: el remoto queda en el v2.
#[test]
fn t1_3_un_plan_que_cambia_tras_el_gesto_no_se_sella() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-245-t13");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let r = Registro::default();
    let mut confirmador = Fijo::nuevo(concedida(), &r);
    confirmador.durante = Box::new(|| {
        guardar_plan(
            &f,
            &a,
            f.entorno_ssh(),
            &format!("{}\nv2\n", plan_redactado()),
        );
    });
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let out = aprobar_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &c);
    assert_eq!(out, "approve rechazada id=TASK-001 motivo=version-cambiada");
    let punta = f.punta(&bare);
    let asunto = f.crudo(&bare, &["log", "-1", "--format=%s", &punta]);
    assert!(!asunto.contains("approve"), "{asunto}");
    assert!(
        f.crudo(&bare, &["show", &format!("{RAMA_ESTADO}:{PLAN}")])
            .contains("v2"),
        "el v2 no se publico"
    );
}

/// Criterio 2 de TASK-265: si el plan publicado en `origin` (un v2 desde
/// otro clon) no es el que tenia este clon, `approve --confirmar so` lo ve
/// al traer **antes** del gesto: `rechazada motivo=version-cambiada`, sin
/// desafio, sin token y sin commit (el remoto sigue en el v2). Control
/// positivo: relanzado, el clon ya tiene el v2 y se aprueba con un solo
/// desafio, el del v2.
#[test]
fn t265_version_remota_distinta_no_pide_el_gesto() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-265-remota");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let b = f.clon_de(&bare, "b", 1001, "ana");
    guardar_plan(
        &f,
        &b,
        f.entorno_ssh(),
        &format!("{}\nv2\n", plan_redactado()),
    );
    let v2 = f.punta(&bare);
    let blob_v2 = blob_de(&f, &bare, "TASK-001");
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
    let out = aprobar_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &c);
    assert_eq!(out, "approve rechazada id=TASK-001 motivo=version-cambiada");
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(f.punta(&bare), v2);

    let out = aprobar_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &c);
    assert!(out.starts_with("approve ok id=TASK-001 commit="), "{out}");
    assert_eq!(
        r.lineas(),
        [
            format!("confirmar approve TASK-001 {blob_v2}"),
            "token".to_owned(),
            "resolver".to_owned(),
        ]
    );
}

/// T2.1 (C2) y T2.2 (C2): con la confirmacion concedida y el token del
/// agente, `rechazada motivo=identidad rol=persona` sin escribir; y la
/// identidad se resuelve en cada accion: la primera con la persona aprueba,
/// la segunda con el agente se rechaza (token y resolver pedidos dos veces).
#[test]
fn t2_el_agente_confirmado_no_aprueba_y_quien_se_resuelve_cada_vez() {
    use comun::presencia::{
        Fijo, Registro, TOKEN_AGENTE, TOKEN_PERSONA, Tokens, concedida, resolver,
    };
    let f = Fixture::nueva("approve-245-t2");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let antes = f.huella(&bare, &a);
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_AGENTE, TOKEN_PERSONA, TOKEN_AGENTE], &r);
    let resolver = resolver(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let firma = con_firma(f.entorno_ssh(), &clave);
    let out = aprobar_confirmado(&a, firma.clone(), &c);
    assert_eq!(
        out,
        "approve rechazada id=TASK-001 motivo=identidad rol=persona"
    );
    assert_eq!(f.huella(&bare, &a), antes);

    let out = aprobar_confirmado(&a, firma.clone(), &c);
    assert!(out.starts_with("approve ok id=TASK-001 commit="), "{out}");
    let sha = f.punta(&bare);
    let out = aprobar_confirmado(&a, firma, &c);
    assert_eq!(
        out,
        "approve rechazada id=TASK-001 motivo=identidad rol=persona"
    );
    assert_eq!(f.punta(&bare), sha);
    assert_eq!((r.cuantas("token"), r.cuantas("resolver")), (3, 3));
}

/// H2 de la ronda 1 de TASK-245: `--confirmar so` por el binario pasa por el
/// despacho de `lib.rs` al camino confirmado de `approve` y de `finish`. Con
/// la clave desechable sin frase como `user.signingkey`, el confirmador real
/// rechaza antes de escribir nada (solo ha traido el remoto, TASK-265): en
/// Windows,
/// `clave-sin-proteger` (o `confirmacion` sin el OpenSSH del sistema); fuera
/// de Windows, `confirmacion-no-disponible`. En `finish`, la rama de la tarea
/// aun sin refs no tiene punta que confirmar: `sin-punta` antes del gesto
/// (TASK-258, D6), que solo da el camino confirmado y fija el despacho; que
/// llega al confirmador real lo fija
/// [`t289_finish_confirmar_so_por_el_binario_llega_al_confirmador_real`]. El
/// camino de terminal daria otra linea (`identidad`, o el cierre de
/// `finish`).
#[test]
fn confirmar_so_por_el_binario_va_al_camino_confirmado() {
    let f = Fixture::nueva("approve-245-binario");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let antes = f.huella(&bare, &a);
    let firmado = || firmado_aislado(&f, &clave);
    for (orden, motivo) in [("approve", motivo_del_canario()), ("finish", "sin-punta")] {
        let (c, out, _) = tc2_con(&a, firmado(), &[orden, "TASK-001", "--confirmar", "so"]);
        assert_eq!(c, Some(3), "{out}");
        assert_eq!(
            out,
            format!("{orden} rechazada id=TASK-001 motivo={motivo}")
        );
        assert_eq!(f.huella(&bare, &a), antes, "{orden}");
    }
    let (c, out, _) = tc2_con(
        &a,
        f.entorno_ssh(),
        &["approve", "TASK-001", "--confirmar", "si"],
    );
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "approve uso motivo=confirmar-invalido")
    );
    // TASK-246: `--vistas` solo con `--confirmar so`; un lote sin ella, o con
    // una que no casa con los IDs, `uso`; `finish` no hace lotes.
    let v1 = format!("TASK-001={}", "a".repeat(40));
    for (args, linea) in [
        (
            vec!["approve", "TASK-001", "--vistas", v1.as_str()],
            "approve uso motivo=argumentos-de-mas",
        ),
        (
            vec!["approve", "TASK-001", "TASK-002", "--confirmar", "so"],
            "approve uso motivo=sin-vistas",
        ),
        (
            vec![
                "approve",
                "TASK-001",
                "TASK-002",
                "--confirmar",
                "so",
                "--vistas",
                v1.as_str(),
            ],
            "approve uso motivo=vistas-invalidas",
        ),
        (
            vec![
                "approve",
                "TASK-001",
                "--confirmar",
                "so",
                "--vistas",
                "TASK-001=x",
            ],
            "approve uso motivo=vistas-invalidas",
        ),
        (
            vec!["finish", "TASK-001", "TASK-002", "--confirmar", "so"],
            "finish uso motivo=argumentos-de-mas",
        ),
        // TASK-259: `--origen` solo con `--confirmar so` y solo `panel`.
        (
            vec![
                "approve",
                "TASK-001",
                "--confirmar",
                "so",
                "--origen",
                "otro",
            ],
            "approve uso motivo=origen-invalido",
        ),
        (
            vec!["approve", "TASK-001", "--origen", "panel"],
            "approve uso motivo=argumentos-de-mas",
        ),
    ] {
        let (c, out, _) = tc2_con(&a, f.entorno_ssh(), &args);
        assert_eq!((c, out.as_str()), (Some(2), linea), "{args:?}");
    }
    // Un lote por el binario: una linea por tarea y la de cierre, con el
    // codigo del cierre. La vista de TASK-001 no es la de ahora: se rechaza
    // el lote entero antes del gesto.
    let (c, out, _) = correr(
        &a,
        firmado(),
        &[
            "approve",
            "TASK-001",
            "TASK-002",
            "--confirmar",
            "so",
            "--vistas",
            "TASK-001=-,TASK-002=-",
        ],
    );
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [
            "approve rechazada id=TASK-001 motivo=version-cambiada",
            "approve rechazada id=TASK-002 motivo=no-tocada",
            "approve rechazada lote=2 hechas=0 motivo=version-cambiada",
        ]
    );
    assert_eq!(f.huella(&bare, &a), antes);
}

// --- TASK-246 (F11-9c): el lote de `approve --confirmar so` ---

/// El blob del `plan-final.md` de `id` publicado en `bare` (su version).
fn blob_de(f: &Fixture, bare: &Path, id: &str) -> String {
    f.crudo(
        bare,
        &[
            "rev-parse",
            &format!("{RAMA_ESTADO}:{id}/planificacion/plan-final.md"),
        ],
    )
    .trim()
    .to_owned()
}

/// El lote confirmado de `tareas` (ID y version vista) en `a` con `c`: sus
/// lineas de contrato.
fn lote_confirmado(
    a: &Path,
    e: Vec<(OsString, OsString)>,
    tareas: &[(&str, &str)],
    c: &tc2::presencia::Confirmacion<'_>,
) -> Vec<String> {
    let t: Vec<tc2::plan::TareaVista> = tareas
        .iter()
        .map(|(id, v)| ((*id).to_owned(), Some((*v).to_owned())))
        .collect();
    comun::remoto::con_quien_de(a, e, &agente, tc2::fecha::ahora(), |e| {
        tc2::plan::aprobar_lote_confirmado(e, &t, tc2::plan::aprobar::OrigenLote::Cli, c)
    })
    .iter()
    .map(tc2::contrato::Informe::linea)
    .collect()
}

/// Los commits de `bare` entre `antes` y la punta, del mas viejo al nuevo.
fn commits_desde(f: &Fixture, bare: &Path, antes: &str) -> Vec<String> {
    let punta = f.punta(bare);
    f.crudo(
        bare,
        &["rev-list", "--reverse", &format!("{antes}..{punta}")],
    )
    .lines()
    .map(str::to_owned)
    .collect()
}

/// El valor del trailer `clave` del commit `sha` de `bare`, como lo lee git.
fn trailer(f: &Fixture, bare: &Path, sha: &str, clave: &str) -> String {
    f.crudo(
        bare,
        &[
            "log",
            "-1",
            &format!("--format=%(trailers:key={clave},valueonly)"),
            sha,
        ],
    )
    .trim()
    .to_owned()
}

/// TASK-259: `board --sin-plataforma` en `a` (su linea de contrato y sus
/// avisos en espanol) y los hallazgos `estado lotes` de `doctor`.
fn board_y_doctor(f: &Fixture, a: &Path) -> (String, Vec<String>, Vec<String>) {
    use tc2::tablero::{Conectada, Consulta};
    let g = f.git();
    let sin = |_: &tc2::plataforma::Personas| -> Result<Conectada, Consulta> {
        Err(Consulta::NoConfigurada)
    };
    let e = tc2::tablero::Entorno {
        dir: a,
        git: &g,
        conectar: &sin,
    };
    let idioma = tc2::i18n::Idioma::Es;
    let (_, i, avisos) = tc2::tablero::board_en(&e, tc2::tablero::Modo::SinPlataforma, idioma)
        .unwrap_or_else(|i| panic!("{}", i.linea()));
    let (hs, _) = tc2::doctor::comprobar(&tc2::doctor::Entorno {
        dir: a,
        git: &g,
        conectar: &sin,
        claude: None,
        hello: None,
        credenciales: None,
    })
    .unwrap_or_else(|i| panic!("{}", i.linea()));
    let doctor = hs
        .iter()
        .filter(|h| h.area == "estado" && h.id == "lotes")
        .map(tc2::doctor::Hallazgo::linea)
        .collect();
    (i.linea(), tc2::tablero::textos(&avisos, idioma), doctor)
}

/// T1b de TASK-259: `approve --confirmar so --origen panel` (lo que lanza el
/// panel) deja un commit firmado con `Origen: panel` y `Lote: <id> 1/1`;
/// `--origen` con otro valor, sin valor, repetida o con `=` pegado, `uso
/// motivo=origen-invalido` sin pedir el gesto ni escribir.
#[test]
fn origen_panel_llega_al_commit_y_otro_es_uso() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-259-origen");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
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
    let lanzar = |args: &[&str]| -> Vec<String> {
        let args: Vec<String> = args.iter().map(|x| (*x).to_owned()).collect();
        comun::remoto::con_quien_de(
            &a,
            con_firma(f.entorno_ssh(), &clave),
            &agente,
            tc2::fecha::ahora(),
            |e| tc2::plan::orden_approve_confirmado(&args, e, &c),
        )
        .iter()
        .map(tc2::contrato::Informe::linea)
        .collect()
    };
    let antes = f.huella(&bare, &a);
    for malo in [
        &["TASK-001", "--origen", "cli"][..],
        &["TASK-001", "--origen", "otro"],
        &["TASK-001", "--origen"],
        &["TASK-001", "--origen", "panel", "--origen", "panel"],
        &["TASK-001", "--origen=panel"],
    ] {
        assert_eq!(
            lanzar(malo),
            ["approve uso motivo=origen-invalido"],
            "{malo:?}"
        );
        assert_eq!(f.huella(&bare, &a), antes, "{malo:?}");
    }
    assert!(r.lineas().is_empty(), "{:?}", r.lineas());
    let out = lanzar(&["TASK-001", "--origen", "panel"]);
    assert_eq!(out.len(), 1, "{out:?}");
    assert!(
        out[0].starts_with("approve ok id=TASK-001 commit="),
        "{out:?}"
    );
    let sha = f.punta(&bare);
    verificar_firma(&f, &bare, &clave, &sha);
    assert_eq!(trailer(&f, &bare, &sha, "Origen"), "panel");
    let lote = trailer(&f, &bare, &sha, "Lote");
    assert!(lote.ends_with(" 1/1") && lote.len() == 36, "{lote}");
}

/// P2.1 (criterio 2 de TASK-246): un lote de tres pide **un** desafio (una
/// sola linea `confirmar` con las tres `(id, version)`) y deja tres commits
/// firmados en el remoto, cada uno con el `Plan-Blob` de su tarea; una linea
/// `ok` por tarea y el cierre `lote=3 hechas=3`. Antes, con el cerrojo de la
/// confirmacion tomado por otro (un lote en marcha), `confirmacion-ocupada`
/// sin pedir nada ni escribir.
#[test]
fn lote_de_tres_pide_un_desafio_y_deja_tres_commits() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-246-p21");
    let (bare, a) = comun::remoto::preparar_hito(&f, 3);
    let clave = f.clave_ssh();
    let ids = ["TASK-001", "TASK-002", "TASK-003"];
    let blobs: Vec<String> = ids.iter().map(|id| blob_de(&f, &bare, id)).collect();
    let vistas: Vec<(&str, &str)> = ids
        .iter()
        .zip(&blobs)
        .map(|(id, b)| (*id, b.as_str()))
        .collect();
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
    let firma = con_firma(f.entorno_ssh(), &clave);

    // Con otra confirmacion del usuario en marcha (TASK-266): nada se pide
    // ni se escribe.
    let antes = f.huella(&bare, &a);
    let tomado = tc2::presencia::tomar_confirmacion(Some(&usuario), "approve", "TASK-001")
        .unwrap_or_else(|i| panic!("{}", i.linea()));
    let out = lote_confirmado(&a, firma.clone(), &vistas[..1], &c);
    assert_eq!(
        out,
        ["approve rechazada id=TASK-001 motivo=confirmacion-ocupada"]
    );
    assert!(r.lineas().is_empty(), "{:?}", r.lineas());
    assert_eq!(f.huella(&bare, &a), antes);
    drop(tomado);

    // T2 y T3 de TASK-259: antes del lote, ni `board` ni `doctor` avisan.
    let (linea, avisos, doctor) = board_y_doctor(&f, &a);
    assert!(!linea.contains("lotes-recientes"), "{linea}");
    assert!(!avisos.iter().any(|x| x.contains("lote")), "{avisos:?}");
    assert_eq!(doctor, ["estado lotes ok"]);

    let base = f.punta(&bare);
    let out = lote_confirmado(&a, firma, &vistas, &c);
    assert_eq!(out.len(), 4, "{out:?}");
    for (linea, id) in out.iter().zip(ids) {
        assert!(
            linea.starts_with(&format!("approve ok id={id} commit=")),
            "{out:?}"
        );
    }
    assert_eq!(out[3], "approve ok lote=3 hechas=3");
    assert_eq!(r.cuantas("confirmar"), 1, "{:?}", r.lineas());
    assert_eq!(
        r.lineas()[0],
        format!(
            "confirmar approve TASK-001 {} TASK-002 {} TASK-003 {}",
            blobs[0], blobs[1], blobs[2]
        )
    );
    let commits = commits_desde(&f, &bare, &base);
    assert_eq!(commits.len(), 3, "{commits:?}");
    let mut lotes = Vec::new();
    for (k, ((sha, blob), linea)) in commits.iter().zip(&blobs).zip(&out).enumerate() {
        assert_eq!(valor(linea, "commit"), sha.get(..12), "{linea}");
        verificar_firma(&f, &bare, &clave, sha);
        assert_eq!(trailer(&f, &bare, sha, "Plan-Blob"), *blob);
        // T1 de TASK-259: `Origen` y `Lote` dentro de lo firmado, con el
        // mismo id y `k/3` en orden.
        assert_eq!(trailer(&f, &bare, sha, "Origen"), "cli");
        let lote = trailer(&f, &bare, sha, "Lote");
        let (id, kn) = lote.split_once(' ').unwrap_or_else(|| panic!("{lote}"));
        assert_eq!(kn, format!("{}/3", k + 1), "{lote}");
        assert!(
            id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{lote}"
        );
        lotes.push(id.to_owned());
    }
    lotes.dedup();
    assert_eq!(lotes.len(), 1, "{lotes:?}");
    // T2 y T3 de TASK-259: tras el lote, `board` da la clave y un aviso con
    // las tres tareas; `doctor`, el hallazgo con el mismo lote.
    let id12 = &lotes[0][..12];
    let (linea, avisos, doctor) = board_y_doctor(&f, &a);
    assert!(
        linea.contains(&format!(" lotes-recientes={id12}:3/3")),
        "{linea}"
    );
    let del_lote: Vec<&String> = avisos.iter().filter(|x| x.contains(id12)).collect();
    assert_eq!(del_lote.len(), 1, "{avisos:?}");
    assert!(
        del_lote[0].starts_with(&format!(
            "aviso: aprobacion por lote {id12} (cli, 3 de 3) el "
        )) && del_lote[0].contains(" por ana: TASK-001, TASK-002, TASK-003; "),
        "{}",
        del_lote[0]
    );
    assert_eq!(
        doctor,
        [format!(
            "estado lotes aviso motivo=aprobaciones-por-lote lotes={id12}:3/3"
        )]
    );
    // H4 de la ronda 1: un lote con tareas ya aprobadas se rechaza entero
    // antes del gesto (`no-pendiente`), sin otro desafio ni commit.
    let punta = f.punta(&bare);
    let out = lote_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &vistas[..2], &c);
    assert_eq!(
        out,
        [
            "approve rechazada id=TASK-001 motivo=no-pendiente",
            "approve rechazada id=TASK-002 motivo=no-tocada",
            "approve rechazada lote=2 hechas=0 motivo=no-pendiente",
        ]
    );
    assert_eq!(r.cuantas("confirmar"), 1, "{:?}", r.lineas());
    assert_eq!(f.punta(&bare), punta);
}

/// P2.2 (criterio 2): si TASK-002 falla de verdad (su plan es el esqueleto),
/// el lote se para: queda el commit de TASK-001 y el informe por tarea dice
/// `ok`, el motivo de TASK-002 y `no-tocada` para TASK-003, con el cierre
/// `hechas=1`. El esqueleto pasa la revalidacion previa (su version es la
/// vista): el fallo llega en el paso, tras el desafio.
#[test]
fn lote_que_falla_en_la_del_medio_para_e_informa_por_tarea() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-246-p22");
    let (bare, a) = comun::remoto::preparar_hito_con(&f, 3, |i| i != 2);
    let clave = f.clave_ssh();
    let ids = ["TASK-001", "TASK-002", "TASK-003"];
    let blobs: Vec<String> = ids.iter().map(|id| blob_de(&f, &bare, id)).collect();
    let vistas: Vec<(&str, &str)> = ids
        .iter()
        .zip(&blobs)
        .map(|(id, b)| (*id, b.as_str()))
        .collect();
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
    let base = f.punta(&bare);
    let out = lote_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &vistas, &c);
    assert!(
        out[0].starts_with("approve ok id=TASK-001 commit="),
        "{out:?}"
    );
    assert_eq!(
        out[1..],
        [
            "approve rechazada id=TASK-002 motivo=plan-esqueleto",
            "approve rechazada id=TASK-003 motivo=no-tocada",
            "approve rechazada lote=3 hechas=1 motivo=plan-esqueleto",
        ]
    );
    assert_eq!(r.cuantas("confirmar"), 1);
    let commits = commits_desde(&f, &bare, &base);
    assert_eq!(commits.len(), 1, "{commits:?}");
    assert_eq!(valor(&out[0], "commit"), commits[0].get(..12));
    let md = f.crudo(
        &bare,
        &["show", &format!("{RAMA_ESTADO}:TASK-003/tarea.md")],
    );
    assert!(md.contains("\nplan_aprobado: false\n"), "{md}");
}

/// P3.1 (criterio 3): un plan cambiado entre la bandeja y la confirmacion
/// (un v2 de TASK-002, la del medio, publicado tras leer las versiones)
/// rechaza el lote entero **antes** del gesto: ningun desafio, ningun commit
/// de `approve`, `version-cambiada` en TASK-002 y `no-tocada` en las demas.
#[test]
fn plan_cambiado_tras_la_bandeja_rechaza_el_lote_entero() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-246-p31");
    let (bare, a) = comun::remoto::preparar_hito(&f, 3);
    let clave = f.clave_ssh();
    let ids = ["TASK-001", "TASK-002", "TASK-003"];
    let blobs: Vec<String> = ids.iter().map(|id| blob_de(&f, &bare, id)).collect();
    comun::remoto::guardar_plan_de(
        &f,
        &a,
        f.entorno_ssh(),
        "TASK-002",
        &format!("# Plan 2\n\nv2\n\n{}", comun::remoto::REUTILIZACION),
    );
    assert_ne!(blob_de(&f, &bare, "TASK-002"), blobs[1]);
    let vistas: Vec<(&str, &str)> = ids
        .iter()
        .zip(&blobs)
        .map(|(id, b)| (*id, b.as_str()))
        .collect();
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
    let antes = f.huella(&bare, &a);
    let out = lote_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &vistas, &c);
    assert_eq!(
        out,
        [
            "approve rechazada id=TASK-001 motivo=no-tocada",
            "approve rechazada id=TASK-002 motivo=version-cambiada",
            "approve rechazada id=TASK-003 motivo=no-tocada",
            "approve rechazada lote=3 hechas=0 motivo=version-cambiada",
        ]
    );
    assert!(r.lineas().is_empty(), "{:?}", r.lineas());
    assert_eq!(f.huella(&bare, &a), antes);
}

/// P3.2 (criterio 3): la version confirmada es la que sella el hijo. Si el
/// v2 de TASK-001 se publica entre la revalidacion previa y el sello
/// (mientras la persona confirma), `version-cambiada` y ningun commit de
/// `approve`.
#[test]
fn la_version_confirmada_es_la_que_sella_el_hijo() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-246-p32");
    let (bare, a) = comun::remoto::preparar_hito(&f, 2);
    let clave = f.clave_ssh();
    let ids = ["TASK-001", "TASK-002"];
    let blobs: Vec<String> = ids.iter().map(|id| blob_de(&f, &bare, id)).collect();
    let vistas: Vec<(&str, &str)> = ids
        .iter()
        .zip(&blobs)
        .map(|(id, b)| (*id, b.as_str()))
        .collect();
    let r = Registro::default();
    let mut confirmador = Fijo::nuevo(concedida(), &r);
    confirmador.durante = Box::new(|| {
        comun::remoto::guardar_plan_de(
            &f,
            &a,
            f.entorno_ssh(),
            "TASK-001",
            &format!("# Plan 1\n\nv2\n\n{}", comun::remoto::REUTILIZACION),
        );
    });
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let base = f.punta(&bare);
    let out = lote_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &vistas, &c);
    assert_eq!(
        out,
        [
            "approve rechazada id=TASK-001 motivo=version-cambiada",
            "approve rechazada id=TASK-002 motivo=no-tocada",
            "approve rechazada lote=2 hechas=0 motivo=version-cambiada",
        ]
    );
    assert_eq!(r.cuantas("confirmar"), 1);
    let commits = commits_desde(&f, &bare, &base);
    assert_eq!(commits.len(), 1, "solo el v2: {commits:?}");
    let asunto = f.crudo(&bare, &["log", "-1", "--format=%s", &commits[0]]);
    assert!(!asunto.contains("approve"), "{asunto}");
}

// --- TASK-266: el cerrojo de la confirmacion, uno por usuario ---

/// T1a (criterio 1 de TASK-266): dos clones a la vez con la misma carpeta de
/// usuario. Mientras el clon A pide el gesto (su confirmador), el clon B
/// lanza su `approve --confirmar so`: sale `confirmacion-ocupada` sin pedir
/// ningun gesto (su registro queda vacio); A acaba `ok`.
#[test]
fn dos_clones_a_la_vez_el_segundo_sale_ocupada_sin_dialogo() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    use std::cell::RefCell;
    let f = Fixture::nueva("approve-266-t1a");
    let (bare, a) = preparar_hito(&f, 1);
    let b = f.otro_clon(&bare, "b");
    let clave = f.clave_ssh();
    let blob = blob_de(&f, &bare, "TASK-001");
    let vista = [("TASK-001", blob.as_str())];
    let usuario = f.carpeta_usuario();

    let rb = Registro::default();
    let confirmador_b = Fijo::nuevo(concedida(), &rb);
    let fuente_b = Tokens::de(&[TOKEN_PERSONA], &rb);
    let resolver_b = resolver(&rb, cuenta(1001, "ana"));
    let cb = tc2::presencia::Confirmacion {
        confirmador: &confirmador_b,
        fuente: &fuente_b,
        resolver: &resolver_b,
        carpeta_usuario: Some(&usuario),
    };
    let de_b: RefCell<Vec<String>> = RefCell::default();

    let ra = Registro::default();
    let mut confirmador_a = Fijo::nuevo(concedida(), &ra);
    confirmador_a.durante = Box::new(|| {
        *de_b.borrow_mut() = lote_confirmado(&b, con_firma(f.entorno_ssh(), &clave), &vista, &cb);
    });
    let fuente_a = Tokens::de(&[TOKEN_PERSONA], &ra);
    let resolver_a = resolver(&ra, cuenta(1001, "ana"));
    let ca = tc2::presencia::Confirmacion {
        confirmador: &confirmador_a,
        fuente: &fuente_a,
        resolver: &resolver_a,
        carpeta_usuario: Some(&usuario),
    };
    let out = lote_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &vista, &ca);
    assert_eq!(
        *de_b.borrow(),
        ["approve rechazada id=TASK-001 motivo=confirmacion-ocupada"]
    );
    assert!(rb.lineas().is_empty(), "B pidio algo: {:?}", rb.lineas());
    assert_eq!(out.len(), 1, "{out:?}");
    assert!(
        out[0].starts_with("approve ok id=TASK-001 commit="),
        "{out:?}"
    );
}

/// T1b (criterio 1 de TASK-266) por el binario: con el cerrojo del usuario
/// tomado por otro proceso (este test, como si fuera otro clon), `tc2 approve
/// --confirmar so` sale `confirmacion-ocupada` (codigo 3) sin tocar el
/// remoto: `lib.rs` le pasa la raiz de datos de `LOCALAPPDATA` o
/// `XDG_CACHE_HOME`. Control positivo: suelto, el motivo es el del canario.
#[test]
fn confirmar_so_con_el_cerrojo_del_usuario_tomado_sale_ocupada() {
    let f = Fixture::nueva("approve-266-t1b");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let antes = f.huella(&bare, &a);
    let usuario = f.carpeta_usuario();
    let firmado = || firmado_aislado(&f, &clave);
    let args = ["approve", "TASK-001", "--confirmar", "so"];
    let tomado = tc2::presencia::tomar_confirmacion(Some(&usuario), "approve", "TASK-001")
        .unwrap_or_else(|i| panic!("{}", i.linea()));
    let (c, out, _) = tc2_con(&a, firmado(), &args);
    assert_eq!(
        (c, out.as_str()),
        (
            Some(3),
            "approve rechazada id=TASK-001 motivo=confirmacion-ocupada"
        )
    );
    assert_eq!(f.huella(&bare, &a), antes);
    drop(tomado);
    let (c, out, _) = tc2_con(&a, firmado(), &args);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(
        out,
        format!(
            "approve rechazada id=TASK-001 motivo={}",
            motivo_del_canario()
        )
    );
    assert_eq!(f.huella(&bare, &a), antes);
}

const HIJO_CARPETA: &str = "TC2_HIJO_CARPETA_USUARIO";
const HIJO_SENALES: &str = "TC2_HIJO_SENALES";

/// Proceso hijo de T2: no hace nada salvo que lo lance
/// [`el_cerrojo_se_libera_al_terminar_o_morir_el_hijo`]. Toma el cerrojo de
/// la confirmacion en `TC2_HIJO_CARPETA_USUARIO`, deja `tomado` en
/// `TC2_HIJO_SENALES` y lo tiene hasta que aparece `soltar` (o 60 s).
#[test]
fn hijo_confirmacion() {
    use std::time::{Duration, Instant};
    let Ok(carpeta) = std::env::var(HIJO_CARPETA) else {
        return;
    };
    let senales = std::path::PathBuf::from(std::env::var(HIJO_SENALES).unwrap());
    let cerrojo =
        tc2::presencia::tomar_confirmacion(Some(Path::new(&carpeta)), "approve", "TASK-001")
            .unwrap_or_else(|i| panic!("{}", i.linea()));
    std::fs::write(senales.join("tomado"), "").unwrap();
    let limite = Instant::now() + Duration::from_secs(60);
    while !senales.join("soltar").exists() && Instant::now() < limite {
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(cerrojo);
}

/// T2 y T3b (criterios 2 y 3 de TASK-266): el cerrojo lo tiene un proceso
/// hijo. Mientras lo tiene, aqui sale `confirmacion-ocupada`. Si el hijo
/// muere (`kill`), el sistema lo suelta y se toma (el fichero sigue: un
/// huerfano no bloquea); si termina normal, tambien.
#[test]
fn el_cerrojo_se_libera_al_terminar_o_morir_el_hijo() {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    let f = Fixture::nueva("approve-266-t2");
    let usuario = f.carpeta_usuario();
    let tomar = || tc2::presencia::tomar_confirmacion(Some(&usuario), "approve", "TASK-001");
    let esperar = |cond: &dyn Fn() -> bool, plazo: u64, que: &str| {
        let limite = Instant::now() + Duration::from_secs(plazo);
        while !cond() {
            assert!(Instant::now() < limite, "{que}: plazo vencido");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    for muere in [true, false] {
        let senales = f.raiz.join(format!("senales-{muere}"));
        std::fs::create_dir_all(&senales).unwrap();
        let mut hijo = Command::new(std::env::current_exe().unwrap())
            .args([
                "hijo_confirmacion",
                "--exact",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(HIJO_CARPETA, &usuario)
            .env(HIJO_SENALES, &senales)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        esperar(&|| senales.join("tomado").exists(), 60, "el hijo no tomo");
        assert_eq!(
            tomar().err().map(|i| i.linea()).as_deref(),
            Some("approve rechazada motivo=confirmacion-ocupada"),
            "muere={muere}"
        );
        if muere {
            hijo.kill().unwrap();
            let _ = hijo.wait().unwrap();
        } else {
            std::fs::write(senales.join("soltar"), "").unwrap();
            assert!(hijo.wait().unwrap().success(), "el hijo no acabo bien");
        }
        // R1: en Windows el SO puede tardar un poco en soltarlo tras morir.
        esperar(&|| tomar().is_ok(), 10, "no se solto");
        assert!(usuario.join(tc2::presencia::FICHERO_CONFIRMACION).is_file());
    }
}

// --- TASK-291: `approve --pedir-cambios --confirmar so` y el despacho ---

/// Sin identidad como `quien` del entorno: `--pedir-cambios` lo admite al
/// agente por terminal, asi que solo un `quien` que falla muestra que el
/// camino confirmado no lo usa.
fn sin_identidad() -> Result<tc2::identidad::Quien, tc2::contrato::Informe> {
    Err(
        tc2::contrato::Informe::nuevo("identidad", tc2::contrato::Resultado::Rechazada)
            .con("motivo", "identidad"),
    )
}

/// `approve TASK-001 --pedir-cambios <cambios> --confirmar so` en `a` con
/// `c`, sin identidad como `quien` del entorno.
fn pedir_confirmado(
    a: &Path,
    e: Vec<(OsString, OsString)>,
    cambios: &Path,
    c: &tc2::presencia::Confirmacion<'_>,
) -> String {
    let f = cambios.to_str().unwrap().to_owned();
    comun::remoto::con_quien(a, e, &sin_identidad, tc2::fecha::ahora(), |e| {
        tc2::plan::pedir_cambios_confirmado(e, "TASK-001", &f, c)
    })
}

/// El fichero de cambios pedidos en la raiz de la fixture.
fn cambios_en(f: &Fixture, texto: &str) -> std::path::PathBuf {
    let p = f.raiz.join("cambios.md");
    std::fs::write(&p, texto).unwrap();
    p
}

/// Criterio 1 de TASK-291: con cada veredicto que no concede, `approve
/// --pedir-cambios --confirmar so` sale con la linea de `approve` y su
/// motivo, sin escribir (huella intacta tras el `fetch` previo), con un solo
/// desafio de `pedir-cambios` y sin token ni resolver.
#[test]
fn t291_pedir_cambios_sin_firma_no_escribe() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, no_conceden, resolver};
    let f = Fixture::nueva("approve-291-sin-firma");
    let (bare, a) = planificada(&f);
    let cambios = cambios_en(&f, "Falta el plan de pruebas\n");
    f.git_ssh(&a, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &a);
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
        let out = pedir_confirmado(&a, f.entorno_ssh(), &cambios, &c);
        assert_eq!(
            out,
            format!("approve rechazada id=TASK-001 motivo={motivo}"),
            "{v:?}"
        );
        assert_eq!(f.huella(&bare, &a), antes, "{v:?}");
        assert_eq!(r.cuantas("confirmar pedir-cambios TASK-001 "), 1, "{v:?}");
        assert_eq!(
            r.lineas().len(),
            1,
            "sin token ni resolver: {:?}",
            r.lineas()
        );
    }
}

/// Criterio 2 de TASK-291: si el plan publicado cambio desde otro clon,
/// `approve --pedir-cambios --confirmar so` lo ve al traer antes del gesto
/// (`version-cambiada` sin desafio ni token y sin escribir). Control
/// positivo: relanzado, pide los cambios con un solo desafio.
#[test]
fn t291_pedir_cambios_plan_remoto_distinto_no_pide_el_gesto() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-291-remota");
    let (bare, a) = planificada(&f);
    let cambios = cambios_en(&f, "Falta el plan de pruebas\n");
    let b = f.clon_de(&bare, "b", 1001, "ana");
    guardar_plan(&f, &b, f.entorno_ssh(), &plan_redactado());
    let v2 = f.punta(&bare);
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
    let out = pedir_confirmado(&a, f.entorno_ssh(), &cambios, &c);
    assert_eq!(out, "approve rechazada id=TASK-001 motivo=version-cambiada");
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(f.punta(&bare), v2);

    let out = pedir_confirmado(&a, f.entorno_ssh(), &cambios, &c);
    assert!(out.starts_with("approve ok id=TASK-001 commit="), "{out}");
    assert_eq!(valor(&out, "ronda"), Some("1"), "{out}");
    assert_eq!(
        r.cuantas("confirmar pedir-cambios TASK-001 "),
        1,
        "{:?}",
        r.lineas()
    );
}

/// Criterio 3 de TASK-291: con la firma real del desafio (clave desechable)
/// y el token de la persona, `approve --pedir-cambios --confirmar so` firma
/// el verbo `pedir-cambios` (ningun desafio de `approve`), publica
/// `cambios-pedidos-1.md` y sale `approve ok ... ronda=1`.
#[test]
fn t291_pedir_cambios_confirmado_firma_su_verbo() {
    use comun::presencia::{FirmaDesechable, Registro, TOKEN_PERSONA, Tokens, resolver};
    let f = Fixture::nueva("approve-291-verbo");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    let cambios = cambios_en(&f, "Falta el plan de pruebas\r\n");
    let r = Registro::default();
    let confirmador = FirmaDesechable {
        clave: clave.clone(),
        registro: &r,
    };
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let out = pedir_confirmado(&a, con_firma(f.entorno_ssh(), &clave), &cambios, &c);
    assert!(out.starts_with("approve ok id=TASK-001 commit="), "{out}");
    assert_eq!(valor(&out, "ronda"), Some("1"), "{out}");
    assert_eq!(
        valor(&out, "cambios-pedidos"),
        Some("cambios-pedidos-1.md"),
        "{out}"
    );
    assert_eq!(
        r.cuantas("confirmar pedir-cambios TASK-001 "),
        1,
        "{:?}",
        r.lineas()
    );
    assert_eq!(r.cuantas("confirmar approve "), 0, "{:?}", r.lineas());
    assert_eq!(
        f.publicado(
            &bare,
            "TASK-001/planificacion/brainstorm/cambios-pedidos-1.md"
        ),
        "Falta el plan de pruebas\n"
    );
}

/// Criterio 1 de TASK-289 (H1 de la revision de TASK-258): `finish
/// --confirmar so` por el binario llega al confirmador real. Con la rama de
/// TASK-001 (la de su `tarea.md` publicado) creada local en el clon, hay
/// punta antes y despues del `fetch`, y el confirmador real rechaza la clave
/// desechable sin frase con el motivo del canario: codigo 3, sin escribir
/// (huella intacta) y no `sin-punta`.
#[test]
fn t289_finish_confirmar_so_por_el_binario_llega_al_confirmador_real() {
    let f = Fixture::nueva("finish-289-binario");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    let rama = md
        .lines()
        .find_map(|l| l.strip_prefix("rama:"))
        .map(|v| v.trim().trim_matches('"').to_owned())
        .unwrap_or_else(|| panic!("sin rama: {md}"));
    f.crudo(&a, &["branch", "-q", &rama]);
    f.git_ssh(&a, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &a);

    let (c, out, _) = tc2_con(
        &a,
        firmado_aislado(&f, &clave),
        &["finish", "TASK-001", "--confirmar", "so"],
    );

    assert_eq!(c, Some(3), "{out}");
    assert_eq!(
        out,
        format!(
            "finish rechazada id=TASK-001 motivo={}",
            motivo_del_canario()
        )
    );
    assert_ne!(out, "finish rechazada id=TASK-001 motivo=sin-punta");
    assert_eq!(f.huella(&bare, &a), antes);
}

/// Criterio 1 de TASK-291 (R2): `--confirmar so` por el binario llega al
/// camino confirmado de las cuatro ordenes (`approve --pedir-cambios`,
/// `liberar`, `reasignar` y `dependencias`): con la clave desechable sin
/// frase el confirmador real las rechaza con el motivo del canario, codigo
/// 3 y sin escribir (por terminal saldria otra linea: el agente pide
/// cambios, libera y se rechaza por identidad o `requiere-persona`). Y los
/// `uso` del despacho.
#[test]
fn t291_confirmar_so_por_el_binario_en_las_cuatro() {
    let f = Fixture::nueva("approve-291-binario");
    let (bare, a) = planificada(&f);
    let clave = f.clave_ssh();
    let cambios = cambios_en(&f, "Falta el plan de pruebas\n");
    let cambios = cambios.to_str().unwrap();
    f.git_ssh(&a, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &a);
    let canario = motivo_del_canario();
    for (args, orden) in [
        (
            vec!["approve", "TASK-001", "--pedir-cambios", cambios],
            "approve",
        ),
        (vec!["liberar", "TASK-001"], "liberar"),
        (vec!["reasignar", "TASK-001", "beto"], "reasignar"),
        (
            vec!["dependencias", "TASK-001", "--quitar", "TASK-009"],
            "dependencias",
        ),
    ] {
        let mut args = args;
        args.extend(["--confirmar", "so"]);
        let (c, out, _) = tc2_con(&a, firmado_aislado(&f, &clave), &args);
        assert_eq!(c, Some(3), "{out}");
        assert_eq!(
            out,
            format!("{orden} rechazada id=TASK-001 motivo={canario}"),
            "{args:?}"
        );
        assert_eq!(f.huella(&bare, &a), antes, "{args:?}");
    }
    let vistas = "TASK-001=-";
    for (args, linea) in [
        (
            vec!["liberar", "TASK-001", "--confirmar", "si"],
            "liberar uso motivo=confirmar-invalido",
        ),
        (
            vec!["reasignar", "TASK-001", "beto", "--confirmar"],
            "reasignar uso motivo=confirmar-invalido",
        ),
        (
            vec![
                "dependencias",
                "TASK-001",
                "--quitar",
                "TASK-009",
                "--confirmar=so",
            ],
            "dependencias uso motivo=confirmar-invalido",
        ),
        (
            vec![
                "approve",
                "TASK-001",
                "--pedir-cambios",
                cambios,
                "--confirmar",
                "so",
                "--vistas",
                vistas,
            ],
            "approve uso motivo=argumentos-de-mas",
        ),
        (
            vec![
                "approve",
                "TASK-001",
                "--pedir-cambios",
                cambios,
                "--confirmar",
                "so",
                "--origen",
                "panel",
            ],
            "approve uso motivo=argumentos-de-mas",
        ),
        (
            vec![
                "approve",
                "TASK-001",
                "--pedir-cambios",
                "--confirmar",
                "so",
            ],
            "approve uso motivo=sin-fichero",
        ),
        (
            vec![
                "approve",
                "TASK-1",
                "--pedir-cambios",
                cambios,
                "--confirmar",
                "so",
            ],
            "approve uso motivo=id-invalido",
        ),
        (
            vec!["approve", "--hito", "1", "--confirmar", "so"],
            "approve uso motivo=confirmar-solo-tarea",
        ),
    ] {
        let (c, out, _) = tc2_con(&a, f.entorno_ssh(), &args);
        assert_eq!((c, out.as_str()), (Some(2), linea), "{args:?}");
    }
    assert_eq!(f.huella(&bare, &a), antes);
}

/// M2 de la revision de TASK-265 (biblioteca, sin `--vistas`): en un lote,
/// que la tarea siga esperando `approve` solo se mira tras traer el remoto.
/// TASK-002 esta planificada en este clon y pendiente en `origin` (otro clon
/// la planifico y guardo su plan): sale `version-cambiada` de TASK-002, la
/// otra `no-tocada`, sin gesto ni token y sin escribir (no `no-pendiente`,
/// que daria mirarlo tambien antes de traer).
#[test]
fn t291_no_pendiente_del_lote_solo_cuenta_tras_el_fetch() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-291-lote");
    let dos: &[&str] = &[
        "Dos",
        "--objetivo",
        "Otra funcion",
        "--criterio",
        "hace otra",
    ];
    let (bare, a) = comun::remoto::planificada_de(
        &f,
        &Preparar {
            config: Some(CONFIG_AUTOMATICO),
            altas: &[FUNC, dos],
            ..Default::default()
        },
    );
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let b = f.clon_de(&bare, "b", 1001, "ana");
    let (c, out, err) = correr(&b, f.entorno_ssh(), &["plan", "TASK-002"]);
    assert_eq!(c, Some(0), "{out} {err}");
    comun::remoto::guardar_plan_de(&f, &b, f.entorno_ssh(), "TASK-002", &plan_redactado());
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
    let t: Vec<tc2::plan::TareaVista> =
        vec![("TASK-001".to_owned(), None), ("TASK-002".to_owned(), None)];
    let lineas: Vec<String> =
        comun::remoto::con_quien_de(&a, f.entorno_ssh(), &agente, tc2::fecha::ahora(), |e| {
            tc2::plan::aprobar_lote_confirmado(e, &t, tc2::plan::aprobar::OrigenLote::Cli, &c)
        })
        .iter()
        .map(tc2::contrato::Informe::linea)
        .collect();
    assert_eq!(
        lineas,
        [
            "approve rechazada id=TASK-001 motivo=no-tocada",
            "approve rechazada id=TASK-002 motivo=version-cambiada",
            "approve rechazada lote=2 hechas=0 motivo=version-cambiada",
        ]
    );
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(f.punta(&bare), antes);
}

/// Criterio 2 de TASK-291 (R3): si el plan cambia mientras la persona
/// confirma (un v2 publicado), `approve --pedir-cambios --confirmar so` sale
/// `version-cambiada` al escribir y no publica `cambios-pedidos-1.md`.
#[test]
fn t291_pedir_cambios_con_el_plan_cambiado_durante_el_gesto_no_escribe() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("approve-291-durante");
    let (bare, a) = planificada(&f);
    let cambios = cambios_en(&f, "Falta el plan de pruebas\n");
    let r = Registro::default();
    let mut confirmador = Fijo::nuevo(concedida(), &r);
    confirmador.durante = Box::new(|| {
        guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    });
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let out = pedir_confirmado(&a, f.entorno_ssh(), &cambios, &c);
    assert_eq!(out, "approve rechazada id=TASK-001 motivo=version-cambiada");
    assert_eq!(
        r.cuantas("confirmar pedir-cambios TASK-001 "),
        1,
        "{:?}",
        r.lineas()
    );
    let rutas = f.crudo(&bare, &["ls-tree", "-r", "--name-only", RAMA_ESTADO]);
    assert!(!rutas.contains("cambios-pedidos-1.md"), "{rutas}");
    assert!(
        f.publicado(&bare, PLAN).contains("hecho"),
        "el v2 no se publico"
    );
}

// --- TASK-292: `--confirmar so` en `confiar`, `init` y `actualizar --plan` ---

/// El `plan=` de la ultima linea de `out`.
fn plan_de_la_linea(out: &str) -> String {
    out.lines()
        .last()
        .and_then(|l| valor(l, "plan"))
        .unwrap_or_else(|| panic!("sin plan= en {out}"))
        .to_owned()
}

/// Criterio 1 de TASK-292 (R2): `--confirmar so` por el binario llega al
/// camino confirmado de las tres ordenes de repo: con la clave desechable
/// sin frase y `personas.yml` en la base, el confirmador real las rechaza
/// con el motivo del canario, codigo 3 y sin escribir (por terminal,
/// `confiar` saldria por identidad e `init` y `actualizar` aplicarian). Y
/// los `uso` del despacho: `--confirmar=so` con el texto de repo,
/// `--simular` con `--confirmar so` (`confirmar-solo-plan`), `--cli` con su
/// propio `uso` e `init --plan` sin `--confirmar so` (D6).
#[test]
fn t292_confirmar_so_por_el_binario_en_las_de_repo() {
    use comun::migrado::{hash_simulado, repo_aplicable};
    use comun::verificacion::{CLAVE, Caso, Paso};
    let canario = motivo_del_canario();

    let c = Caso::nuevo("approve-292-confiar");
    c.proyecto(Paso::Verde);
    c.fx.personas_en_base(&c.repo);
    let clave = c.fx.clave_ssh();
    let (codigo, out, err) = correr(
        &c.repo,
        firmado_aislado(&c.fx, &clave),
        &["confiar", CLAVE, "--confirmar", "so"],
    );
    assert_eq!(codigo, Some(3), "{out}{err}");
    assert_eq!(out, format!("confiar rechazada motivo={canario}\n"));
    assert!(
        std::fs::read_dir(c.fx.datos().join("taskcodetwo").join("confianza"))
            .map_or(0, Iterator::count)
            == 0
    );
    let (codigo, out, err) = correr(
        &c.repo,
        c.fx.entorno(),
        &["confiar", CLAVE, "--confirmar=so"],
    );
    assert_eq!(
        (codigo, out.as_str()),
        (Some(2), "confiar uso motivo=confirmar-invalido\n")
    );
    assert!(
        err.contains("init --plan <hash> --confirmar so") && !err.contains("TASK-NNN"),
        "{err}"
    );

    let f = Fixture::nueva("approve-292-init");
    f.crudo(&f.raiz, &["init", "-q", "-b", "develop", "repo"]);
    let repo = f.raiz.join("repo");
    f.personas_en_base(&repo);
    let (_, out, _) = correr(&repo, f.entorno(), &["init", "--simular"]);
    let h = plan_de_la_linea(&out);
    let antes = comun::instantanea(&repo, &[]);
    let (codigo, out, err) = correr(
        &repo,
        firmado_aislado(&f, &clave),
        &["init", "--plan", &h, "--confirmar", "so"],
    );
    assert_eq!(codigo, Some(3), "{out}{err}");
    assert_eq!(out, format!("init rechazada motivo={canario}\n"));
    assert_eq!(comun::instantanea(&repo, &[]), antes);
    for (args, linea) in [
        (
            vec!["init", "--simular", "--confirmar", "so"],
            "init uso motivo=confirmar-solo-plan\n",
        ),
        (
            vec!["init", "--plan", h.as_str()],
            "init uso motivo=argumentos\n",
        ),
    ] {
        let (codigo, out, _) = correr(&repo, f.entorno(), &args);
        assert_eq!((codigo, out.as_str()), (Some(2), linea), "{args:?}");
    }
    assert_eq!(comun::instantanea(&repo, &[]), antes);

    let f = Fixture::nueva("approve-292-actualizar");
    let (repo, ruta, _) = repo_aplicable(&f);
    f.personas_en_base(&repo);
    let h = hash_simulado(&f, &repo, &["--config", &ruta]);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    let (codigo, out, err) = correr(
        &repo,
        firmado_aislado(&f, &clave),
        &[
            "actualizar",
            "--plan",
            &h,
            "--config",
            &ruta,
            "--confirmar",
            "so",
        ],
    );
    assert_eq!(codigo, Some(3), "{out}{err}");
    assert_eq!(out, format!("actualizar rechazada motivo={canario}\n"));
    assert_eq!(f.crudo(&repo, &["for-each-ref"]), refs);
    assert!(!repo.join(".git/taskcodetwo/actualizar").exists());
    let (codigo, out, _) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--simular", "--confirmar", "so"],
    );
    assert_eq!(
        (codigo, out.as_str()),
        (Some(2), "actualizar uso motivo=confirmar-solo-plan\n")
    );
    let (codigo, out, _) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--cli", "--confirmar", "so"],
    );
    assert_eq!(codigo, Some(2), "{out}");
    assert!(
        out.starts_with("actualizar uso ") && !out.contains("confirmar-"),
        "{out}"
    );
}

/// R1-ENRUTADO (TASK-296): `approve` y `finish` con `--confirmar github`
/// por el binario van al detector de credenciales de persona (o fuera de
/// Windows a `confirmacion-no-disponible`), no al camino `so` ni al de
/// terminal, que sin tarea darian `uso`. R2-TEST-ORIGIN: corre en un repo
/// propio con `origin` en GitHub, para no depender del `origin` del clon
/// donde se lanzan los tests (con una ruta local saldria `plataforma`). Solo
/// lectura: el detector no escribe nada.
#[test]
fn t296_approve_y_finish_con_github_van_por_el_detector() {
    let f = Fixture::nueva("t296-github");
    let repo = f.repo_sin_remoto("repo");
    let origin = "https://github.com/ejemplo/repo.git";
    f.crudo(&repo, &["remote", "add", "origin", origin]);
    for op in ["approve", "finish"] {
        let (c, out, _) = correr(&repo, f.entorno(), &[op, "--confirmar", "github"]);
        let linea = out.lines().next().unwrap_or_default();
        assert!(
            [
                format!(
                    "{op} rechazada motivo={}",
                    tc2::credenciales_persona::MOTIVO
                ),
                format!("{op} rechazada motivo=confirmacion-no-disponible"),
            ]
            .iter()
            .any(|p| linea.starts_with(p.as_str())),
            "{op}: {linea}"
        );
        assert_eq!(c, Some(3), "{op}");
    }
}
