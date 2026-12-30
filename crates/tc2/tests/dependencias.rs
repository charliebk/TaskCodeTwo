//! TASK-253 (parte c de TASK-250): `tc2 dependencias TASK-NNN [--quitar ..]
//! [--poner ..]` con el binario real, como la lanza el agente (rechazada por
//! la puerta de persona), y con la biblioteca cuando hace falta una persona
//! en un terminal (`Quien::Persona`, que el binario solo da con un token
//! real; sin ninguna variable de escape en el binario).
//!
//! Como en `tests/liberar.rs`: `origin` apunta a `ssh://git@github.com/o/r.git`
//! y el transporte ssh se sustituye con `GIT_SSH_COMMAND`, que sirve el
//! remoto bare de la fixture.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::{Path, PathBuf};

use comun::{
    Fixture, lanzar,
    remoto::{Preparar, como_persona, cuenta},
    salida, valor,
};
use tc2::ciclo::orden_dependencias;
use tc2::estado::{self};
use tc2::i18n::{Idioma, Mensaje};

const RAMA_ESTADO: &str = estado::RAMA;

/// `tc2 <args>` en `dir` con el remoto: (codigo, la unica linea de stdout).
fn tc2(f: &Fixture, dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    salida(&lanzar(dir, f.entorno_ssh(), args))
}

/// Remoto con TASK-001 (Uno), TASK-002 (Dos, descartada) y TASK-003 (Tres,
/// que depende de la 002): el caso de TASK-133 y TASK-134.
fn con_descartada(f: &Fixture) -> (PathBuf, PathBuf) {
    let (bare, a) = f.preparar(&Preparar {
        altas: &[&["Uno"], &["Dos"], &["Tres", "--dependencia", "TASK-002"]],
        ..Default::default()
    });
    let (c, out) = tc2(f, &a, &["descartar", "TASK-002", "ya no"]);
    assert_eq!(c, Some(0), "{out}");
    (bare, a)
}

/// `tc2 dependencias <args>` lanzada por ana en persona: (linea de contrato,
/// avisos en es).
fn como_ana(f: &Fixture, a: &Path, args: &[&str]) -> (String, Vec<String>) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let mut avisos: Vec<Mensaje> = Vec::new();
    let linea = como_persona(a, f.entorno_ssh(), cuenta(1001, "ana"), |e| {
        orden_dependencias(&args, e, &mut avisos, None)
    });
    (linea, avisos.iter().map(|m| m.texto(Idioma::Es)).collect())
}

/// C1 (puerta de persona): un agente (sin terminal) sale `rechazada
/// motivo=identidad rol=persona`, codigo 3, y la rama de estado no cambia.
#[test]
fn un_agente_no_cambia_las_dependencias() {
    let f = Fixture::nueva("dependencias-agente");
    let (bare, a) = con_descartada(&f);
    let antes = f.punta(&bare);
    let (c, out) = tc2(
        &f,
        &a,
        &["dependencias", "TASK-003", "--quitar", "TASK-002"],
    );
    assert_eq!(c, Some(3), "{out}");
    assert!(out.starts_with("dependencias rechazada "), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("identidad"), "{out}");
    assert_eq!(valor(&out, "rol"), Some("persona"), "{out}");
    assert_eq!(f.punta(&bare), antes);
    assert!(
        f.publicado(&bare, "TASK-003/tarea.md").contains("TASK-002"),
        "la tarea cambio"
    );
}

/// C1 y C2: la persona cambia las dependencias (`--quitar` y `--poner`): sale
/// `ok` con la lista nueva, un solo commit con `tarea.md` y ROADMAP, y
/// repetirla da `sin-cambios` sin commit. Poner una descartada avisa.
#[test]
fn la_persona_cambia_las_dependencias_en_un_commit_con_el_roadmap() {
    let f = Fixture::nueva("dependencias-persona");
    let (bare, a) = con_descartada(&f);
    let antes = f.punta(&bare);
    let (out, avisos) = como_ana(
        &f,
        &a,
        &["TASK-003", "--quitar", "TASK-002", "--poner", "TASK-001"],
    );
    assert!(
        out.starts_with("dependencias ok id=TASK-003 commit="),
        "{out}"
    );
    assert_eq!(valor(&out, "dependencias"), Some("TASK-001"), "{out}");
    assert!(avisos.is_empty(), "{avisos:?}");
    let md = f.publicado(&bare, "TASK-003/tarea.md");
    assert!(md.contains("TASK-001") && !md.contains("TASK-002"), "{md}");
    let cambiados = f.crudo(&bare, &["show", "--name-only", "--format=", RAMA_ESTADO]);
    let mut cambiados: Vec<&str> = cambiados.lines().collect();
    cambiados.sort_unstable();
    assert_eq!(cambiados, ["ROADMAP.md", "TASK-003/tarea.md"]);
    let n = f.crudo(
        &bare,
        &["rev-list", "--count", &format!("{antes}..{RAMA_ESTADO}")],
    );
    assert_eq!(n.trim(), "1");

    // Repetirla: sin-cambios, sin commit.
    let publicada = f.punta(&bare);
    let (out, avisos) = como_ana(
        &f,
        &a,
        &["TASK-003", "--quitar", "TASK-002", "--poner", "TASK-001"],
    );
    assert!(
        out.starts_with("dependencias sin-cambios id=TASK-003"),
        "{out}"
    );
    assert_eq!(valor(&out, "dependencias"), Some("TASK-001"), "{out}");
    assert!(avisos.is_empty(), "{avisos:?}");
    assert_eq!(f.punta(&bare), publicada);

    // Poner una descartada vale y se avisa.
    let (out, avisos) = como_ana(&f, &a, &["TASK-003", "--poner", "TASK-002"]);
    assert!(
        out.starts_with("dependencias ok id=TASK-003 commit="),
        "{out}"
    );
    assert_eq!(
        valor(&out, "dependencias"),
        Some("TASK-001,TASK-002"),
        "{out}"
    );
    assert_eq!(
        avisos,
        ["aviso: se depende de tareas descartadas: TASK-002"],
        "{out}"
    );
}

/// Los rechazos salen sin escribir: una dependencia que no existe es `uso`
/// (2) y un ciclo (aqui, la autodependencia), `rechazada` (3); sin `--quitar` ni `--poner`, `uso`.
#[test]
fn los_rechazos_no_escriben_nada() {
    let f = Fixture::nueva("dependencias-rechazos");
    let (bare, a) = con_descartada(&f);
    let antes = f.punta(&bare);
    let (out, _) = como_ana(&f, &a, &["TASK-003", "--poner", "TASK-099"]);
    assert!(out.starts_with("dependencias uso id=TASK-003"), "{out}");
    assert_eq!(
        valor(&out, "motivo"),
        Some("referencia-inexistente"),
        "{out}"
    );
    let (out, _) = como_ana(&f, &a, &["TASK-001", "--poner", "TASK-001"]);
    assert!(
        out.starts_with("dependencias rechazada id=TASK-001"),
        "{out}"
    );
    assert_eq!(valor(&out, "motivo"), Some("ciclo"), "{out}");
    let (out, _) = como_ana(&f, &a, &["TASK-003"]);
    assert!(out.starts_with("dependencias uso "), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("sin-cambios-pedidos"), "{out}");
    assert_eq!(f.punta(&bare), antes);
}

/// C3: en un repo con una tarea que depende de una descartada, `tc2 next` la
/// lista en `depende-de-descartada` y deja de hacerlo tras repuntarla.
#[test]
fn next_deja_de_listar_la_dependencia_de_una_descartada_tras_repuntar() {
    let f = Fixture::nueva("dependencias-next");
    let (_, a) = con_descartada(&f);
    let (c, out) = tc2(&f, &a, &["next"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(
        valor(&out, "depende-de-descartada"),
        Some("TASK-003>TASK-002"),
        "{out}"
    );
    let (out, _) = como_ana(
        &f,
        &a,
        &["TASK-003", "--quitar", "TASK-002", "--poner", "TASK-001"],
    );
    assert!(out.starts_with("dependencias ok "), "{out}");
    let (c, out) = tc2(&f, &a, &["next"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "depende-de-descartada"), None, "{out}");
}

// --- TASK-291: `dependencias` con `--confirmar so` ---

/// El agente como `quien` del entorno: el camino confirmado no lo usa.
fn agente() -> Result<tc2::identidad::Quien, tc2::contrato::Informe> {
    Ok(tc2::identidad::Quien::Agente(cuenta(1001, "ana")))
}

/// `dependencias TASK-003 --quitar TASK-002 --poner TASK-001` en `a` por el
/// camino confirmado con `c`.
fn confirmado(f: &Fixture, a: &Path, c: &tc2::presencia::Confirmacion<'_>) -> String {
    let args: Vec<String> = ["TASK-003", "--quitar", "TASK-002", "--poner", "TASK-001"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    comun::remoto::con_quien(a, f.entorno_ssh(), &agente, tc2::fecha::ahora(), |e| {
        orden_dependencias(&args, e, &mut Vec::new(), Some(c))
    })
}

/// Criterio 1 de TASK-291: con cada veredicto que no concede, `dependencias
/// --confirmar so` sale con su linea entera y su motivo, sin escribir (huella
/// intacta tras el `fetch` previo), con un solo desafio de `dependencias` y
/// sin token ni resolver.
#[test]
fn t291_dependencias_sin_firma_no_escribe() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, no_conceden, resolver};
    let f = Fixture::nueva("dependencias-291-sin-firma");
    let (bare, a) = con_descartada(&f);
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
        let out = confirmado(&f, &a, &c);
        assert_eq!(
            out,
            format!("dependencias rechazada id=TASK-003 motivo={motivo}"),
            "{v:?}"
        );
        assert_eq!(f.huella(&bare, &a), antes, "{v:?}");
        assert_eq!(r.cuantas("confirmar dependencias TASK-003 "), 1, "{v:?}");
        assert_eq!(
            r.lineas().len(),
            1,
            "sin token ni resolver: {:?}",
            r.lineas()
        );
    }
}

/// Criterio 2 de TASK-291: si la tarea publicada cambio desde otro clon,
/// `dependencias --confirmar so` lo ve al traer antes del gesto
/// (`version-cambiada` sin desafio ni token y sin escribir). Control
/// positivo: relanzado, escribe la lista pedida con un solo desafio.
#[test]
fn t291_dependencias_version_remota_distinta_no_pide_el_gesto() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("dependencias-291-remota");
    let (bare, a) = con_descartada(&f);
    let b = f.clon_github(&bare, "b");
    comun::remoto::editar(&f, &b, "TASK-003", "Tres", "Tres bis");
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
    let out = confirmado(&f, &a, &c);
    assert_eq!(
        out,
        "dependencias rechazada id=TASK-003 motivo=version-cambiada"
    );
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(f.punta(&bare), antes);

    let out = confirmado(&f, &a, &c);
    assert!(
        out.starts_with("dependencias ok id=TASK-003 commit="),
        "{out}"
    );
    assert_eq!(valor(&out, "dependencias"), Some("TASK-001"), "{out}");
    assert_eq!(
        r.cuantas("confirmar dependencias TASK-003 "),
        1,
        "{:?}",
        r.lineas()
    );
    let md = f.publicado(&bare, "TASK-003/tarea.md");
    assert!(md.contains("Tres bis") && md.contains("TASK-001"), "{md}");
    assert!(!md.contains("TASK-002"), "{md}");
}

/// Criterio 2 de TASK-291 (R3): si la tarea cambia mientras la persona
/// confirma, `dependencias --confirmar so` sale `version-cambiada` al
/// escribir y nada se escribe (la lista sigue con TASK-002).
#[test]
fn t291_dependencias_con_la_tarea_cambiada_durante_el_gesto_no_escribe() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("dependencias-291-durante");
    let (bare, a) = con_descartada(&f);
    let r = Registro::default();
    let mut confirmador = Fijo::nuevo(concedida(), &r);
    confirmador.durante =
        Box::new(|| comun::remoto::editar(&f, &a, "TASK-003", "Tres", "Tres bis"));
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, cuenta(1001, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let out = confirmado(&f, &a, &c);
    assert_eq!(
        out,
        "dependencias rechazada id=TASK-003 motivo=version-cambiada"
    );
    assert_eq!(
        r.cuantas("confirmar dependencias TASK-003 "),
        1,
        "{:?}",
        r.lineas()
    );
    let md = f.publicado(&bare, "TASK-003/tarea.md");
    assert!(md.contains("Tres bis") && md.contains("TASK-002"), "{md}");
}
