//! TASK-261, criterio 2: `tc2 ronda-extra TASK-NNN "<motivo>"` con el
//! binario real, como la lanza el agente (rechazada por la puerta de
//! persona), y con la biblioteca cuando hace falta la persona: en un
//! terminal (`Quien::Persona`) o confirmada con `--confirmar so` (los dobles
//! de `comun::presencia`). El tope de rondas se lee con el lector de
//! `tc2 hallazgos` ([`tope_efectivo`]).
//!
//! Como en `tests/dependencias.rs`: `origin` apunta a
//! `ssh://git@github.com/o/r.git` y el transporte ssh se sustituye con
//! `GIT_SSH_COMMAND`, que sirve el remoto bare de la fixture.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::PathBuf;

use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver as resolver_de};
use comun::remoto::{FUNC, Preparar, como_persona, con_quien, cuenta, editar};
use comun::{Fixture, lanzar, salida, valor};
use tc2::ciclo::orden_ronda_extra;
use tc2::config::Config;
use tc2::hallazgos::ronda::tope_efectivo;
use tc2::tarea::Documento;

const MD: &str = "TASK-001/tarea.md";

/// Remoto con la TASK-001 de [`FUNC`] en curso.
fn en_curso(f: &Fixture) -> (PathBuf, PathBuf) {
    let (bare, a) = f.preparar(&Preparar {
        altas: &[FUNC],
        ..Default::default()
    });
    editar(
        f,
        &a,
        "TASK-001",
        "estado: \"planificada\"",
        "estado: \"en-curso\"",
    );
    (bare, a)
}

/// El tope de rondas de revision de `md` con la configuracion del suelo.
fn tope(md: &str) -> u32 {
    let Ok(Documento::Formato2(_, c)) = tc2::tarea::leer(md) else {
        panic!("{md}")
    };
    tope_efectivo(&Config::suelo(), Some(&c))
}

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

/// Puerta de persona: un agente (sin terminal) sale `rechazada
/// motivo=identidad rol=persona`, codigo 3, sin escribir; la persona en su
/// terminal anota la linea con su login y el tope de rondas sube en 1.
#[test]
fn el_agente_no_y_la_persona_sube_el_tope() {
    let f = Fixture::nueva("ronda-extra-persona");
    let (bare, a) = en_curso(&f);
    let antes = f.punta(&bare);
    let tope_antes = tope(&f.publicado(&bare, MD));
    let o = lanzar(
        &a,
        f.entorno_ssh(),
        &["ronda-extra", "TASK-001", "por el CRLF"],
    );
    let (c, out) = salida(&o);
    assert_eq!(c, Some(3), "{out}");
    assert!(out.starts_with("ronda-extra rechazada "), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("identidad"), "{out}");
    assert_eq!(valor(&out, "rol"), Some("persona"), "{out}");
    assert_eq!(f.punta(&bare), antes);

    let a_args = args(&["TASK-001", "por el CRLF"]);
    let out = como_persona(&a, f.entorno_ssh(), cuenta(1001, "ana"), |e| {
        orden_ronda_extra(&a_args, e, None)
    });
    assert!(
        out.starts_with("ronda-extra ok id=TASK-001 commit="),
        "{out}"
    );
    let md = f.publicado(&bare, MD);
    let hoy = &tc2::fecha::instante(tc2::fecha::ahora())[..10];
    assert!(
        md.contains(&format!(
            "## Rondas extra\n\n- Ronda extra autorizada por @ana el {hoy} — por el CRLF\n\n## Transiciones"
        )),
        "{md}"
    );
    assert_eq!(tope(&md), tope_antes + 1);
}

/// `--confirmar so`: quien autoriza es la persona confirmada (ana), no el
/// `quien` del entorno (el agente de beto); si la tarea cambia entre el
/// gesto y la escritura, `version-cambiada` y nada escrito.
#[test]
fn confirmada_anota_a_la_persona_y_con_la_tarea_cambiada_no() {
    let f = Fixture::nueva("ronda-extra-confirmada");
    let (bare, a) = en_curso(&f);
    let agente = || -> Result<tc2::identidad::Quien, tc2::contrato::Informe> {
        Ok(tc2::identidad::Quien::Agente(cuenta(1002, "beto")))
    };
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
    let a_args = args(&["TASK-001", "una mas"]);
    let out = con_quien(&a, f.entorno_ssh(), &agente, tc2::fecha::ahora(), |e| {
        orden_ronda_extra(&a_args, e, Some(&c))
    });
    assert!(
        out.starts_with("ronda-extra ok id=TASK-001 commit="),
        "{out}"
    );
    let md = f.publicado(&bare, MD);
    assert!(md.contains("autorizada por @ana el "), "{md}");
    assert!(!md.contains("@beto"), "{md}");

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
    let a_args = args(&["TASK-001", "otra mas"]);
    let out = con_quien(&a, f.entorno_ssh(), &agente, tc2::fecha::ahora(), |e| {
        orden_ronda_extra(&a_args, e, Some(&c))
    });
    assert_eq!(
        out,
        "ronda-extra rechazada id=TASK-001 motivo=version-cambiada"
    );
    assert!(!f.publicado(&bare, MD).contains("otra mas"));
}
