//! TASK-261, criterio 1: `tc2 criterios TASK-NNN --criterio "<texto>"...`
//! con el binario real, como la lanza el agente (rechazada por la puerta de
//! persona), y con la biblioteca cuando hace falta la persona: en un
//! terminal (`Quien::Persona`) o confirmada con `--confirmar so` (los dobles
//! de `comun::presencia`). El commit va firmado con la clave desechable de
//! [`con_firma`].
//!
//! Como en `tests/dependencias.rs`: `origin` apunta a
//! `ssh://git@github.com/o/r.git` y el transporte ssh se sustituye con
//! `GIT_SSH_COMMAND`, que sirve el remoto bare de la fixture.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::{Path, PathBuf};

use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver as resolver_de};
use comun::remoto::{
    FUNC, Preparar, como_persona, con_firma, con_quien, cuenta, editar, verificar_firma,
};
use comun::{Fixture, lanzar, salida, valor};
use tc2::ciclo::orden_criterios;
use tc2::estado;

const MD: &str = "TASK-001/tarea.md";

/// Remoto con la TASK-001 de [`FUNC`] (planificada, «hace algo»).
fn preparada(f: &Fixture) -> (PathBuf, PathBuf) {
    f.preparar(&Preparar {
        altas: &[FUNC],
        ..Default::default()
    })
}

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

/// Puerta de persona: un agente (sin terminal) sale `rechazada
/// motivo=identidad rol=persona`, codigo 3, y la rama de estado no cambia;
/// la persona en su terminal reescribe los criterios en un solo commit
/// firmado (solo la tarea) que verifica con su clave.
#[test]
fn el_agente_no_y_la_persona_reescribe_en_un_commit_firmado() {
    let f = Fixture::nueva("criterios-persona");
    let (bare, a) = preparada(&f);
    let antes = f.punta(&bare);
    let o = lanzar(
        &a,
        f.entorno_ssh(),
        &["criterios", "TASK-001", "--criterio", "otra cosa"],
    );
    let (c, out) = salida(&o);
    assert_eq!(c, Some(3), "{out}");
    assert!(out.starts_with("criterios rechazada "), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("identidad"), "{out}");
    assert_eq!(valor(&out, "rol"), Some("persona"), "{out}");
    assert_eq!(f.punta(&bare), antes);

    let clave = f.clave_ssh();
    let a_args = args(&[
        "TASK-001",
        "--criterio",
        "uno nuevo",
        "--criterio",
        "dos nuevo",
    ]);
    let out = como_persona(
        &a,
        con_firma(f.entorno_ssh(), &clave),
        cuenta(1001, "ana"),
        |e| orden_criterios(&a_args, e, None),
    );
    assert!(out.starts_with("criterios ok id=TASK-001 commit="), "{out}");
    let md = f.publicado(&bare, MD);
    assert!(
        md.contains("## Criterios de aceptacion\n\n- [ ] uno nuevo\n- [ ] dos nuevo\n\n## "),
        "{md}"
    );
    assert!(!md.contains("hace algo"), "{md}");
    let sha = f.punta(&bare);
    let n = f.crudo(&bare, &["rev-list", "--count", &format!("{antes}..{sha}")]);
    assert_eq!(n.trim(), "1");
    let cambiados = f.crudo(&bare, &["show", "--name-only", "--format=", estado::RAMA]);
    let mut cambiados: Vec<&str> = cambiados.lines().collect();
    cambiados.sort_unstable();
    // Los criterios no salen en el ROADMAP: solo cambia la tarea.
    assert_eq!(cambiados, [MD]);
    verificar_firma(&f, &bare, &clave, &sha);
}

/// El agente como `quien` del entorno: el camino confirmado no lo usa.
fn agente() -> Result<tc2::identidad::Quien, tc2::contrato::Informe> {
    Ok(tc2::identidad::Quien::Agente(cuenta(1002, "beto")))
}

/// `criterios` confirmado (`--confirmar so`) en `a` con el confirmador `c`.
fn confirmado(f: &Fixture, a: &Path, clave: &Path, c: &tc2::presencia::Confirmacion<'_>) -> String {
    let a_args = args(&["TASK-001", "--criterio", "confirmado"]);
    con_quien(
        a,
        con_firma(f.entorno_ssh(), clave),
        &agente,
        tc2::fecha::ahora(),
        |e| orden_criterios(&a_args, e, Some(c)),
    )
}

/// `--confirmar so`: con el gesto concedido y el token de la persona,
/// escribe aunque quien del entorno sea el agente, y el desafio lleva la
/// version de la tarea con la lista nueva; si la tarea cambia entre el
/// gesto y la escritura, `version-cambiada` y nada escrito.
#[test]
fn confirmado_escribe_y_con_la_tarea_cambiada_no() {
    let f = Fixture::nueva("criterios-confirmado");
    let (bare, a) = preparada(&f);
    let clave = f.clave_ssh();
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA, TOKEN_PERSONA], &r);
    let resolver = resolver_de(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let out = confirmado(&f, &a, &clave, &c);
    assert!(out.starts_with("criterios ok id=TASK-001 commit="), "{out}");
    assert!(f.publicado(&bare, MD).contains("- [ ] confirmado\n"));
    assert_eq!(
        r.cuantas("confirmar criterios TASK-001 "),
        1,
        "{:?}",
        r.lineas()
    );

    // Otra tarea: mientras la persona confirma, alguien cambia el objetivo.
    let r = Registro::default();
    let mut confirmador = Fijo::nuevo(concedida(), &r);
    confirmador.durante = Box::new(|| {
        editar(
            &f,
            &a,
            "TASK-001",
            "Una funcion nueva",
            "Una funcion distinta",
        );
    });
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver_de(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let a_args = args(&["TASK-001", "--criterio", "despues"]);
    let out = con_quien(
        &a,
        con_firma(f.entorno_ssh(), &clave),
        &agente,
        tc2::fecha::ahora(),
        |e| orden_criterios(&a_args, e, Some(&c)),
    );
    assert_eq!(
        out,
        "criterios rechazada id=TASK-001 motivo=version-cambiada"
    );
    let md = f.publicado(&bare, MD);
    assert!(
        md.contains("Una funcion distinta") && !md.contains("despues"),
        "{md}"
    );
}

/// Criterio 2 de TASK-265: si la tarea publicada cambio desde otro clon y
/// este aun no lo ha traido, `criterios --confirmar so` lo ve al traer
/// **antes** del gesto: `rechazada motivo=version-cambiada`, sin desafio ni
/// token y sin escribir. Control positivo: relanzado (el clon ya lo trajo),
/// escribe con un solo desafio.
#[test]
fn t265_version_remota_distinta_no_pide_el_gesto() {
    let f = Fixture::nueva("criterios-265-remota");
    let (bare, a) = preparada(&f);
    let clave = f.clave_ssh();
    let b = f.clon_github(&bare, "b");
    editar(
        &f,
        &b,
        "TASK-001",
        "Una funcion nueva",
        "Una funcion distinta",
    );
    let antes = f.punta(&bare);
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver_de(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let out = confirmado(&f, &a, &clave, &c);
    assert_eq!(
        out,
        "criterios rechazada id=TASK-001 motivo=version-cambiada"
    );
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(f.punta(&bare), antes);

    let out = confirmado(&f, &a, &clave, &c);
    assert!(out.starts_with("criterios ok id=TASK-001 commit="), "{out}");
    assert_eq!(
        r.cuantas("confirmar criterios TASK-001 "),
        1,
        "{:?}",
        r.lineas()
    );
    let md = f.publicado(&bare, MD);
    assert!(
        md.contains("Una funcion distinta") && md.contains("- [ ] confirmado\n"),
        "{md}"
    );
}
