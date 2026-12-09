//! F7-3 (TASK-056b): `tc2 release vX.Y.Z` con repos git reales (remoto
//! bare, clon y otro clon que mergea) y la plataforma doble de `finish`.
//!
//! - T6: sin PR, lo abre de `develop` a `main` con las notas y sale
//!   `esperando` sin tag (a); con el PR en verde, `merge-pr` con el `sha`
//!   evaluado y el tag anotado sobre el merge de `main` cuyo segundo padre
//!   es ese `sha`, con las notas como mensaje (b); repetir converge sin
//!   pedir nada a la plataforma (c).
//! - T6b: un argumento que no es `vX.Y.Z` es `uso`; una version no mayor que
//!   la ultima de `main`, `version-no-mayor`.
//! - T6c: sin merges nuevos en `develop`, `nada-que-publicar`.
//! - T6d: con el merge ya hecho y sin PR, el agente recibe
//!   `requiere-persona` sin tag; la persona pone el tag sobre ese merge.
//! - IMP-1: un tag sobre la punta de `develop` ya en `main` no es una
//!   release publicada: `version-no-mayor`, no `sin-cambios`.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::{Path, PathBuf};
use std::rc::Rc;

use comun::plataforma::{Apuntes, Doble, Nada, Parcial};
use comun::{CONFIG_REVISOR, Fixture, contrato, escribir};
use tc2::contrato::{Informe, Resultado};
use tc2::estado::Operacion;
use tc2::git::Git;
use tc2::identidad::Quien;
use tc2::plataforma::{Paso, Plataforma, PrAbierto, Rol, puertas};
use tc2::{release, revision, toma};

/// La nota del unico merge de `develop` de [`con_un_merge`].
const NOTA: &str = "TASK-001 alta (#1)";

fn catalogo(_: &str) -> Option<Box<dyn Operacion>> {
    None
}

fn ana() -> Result<Quien, Informe> {
    Ok(Quien::Agente(comun::remoto::cuenta(7, "ana")))
}

fn persona() -> Result<Quien, Informe> {
    Ok(Quien::Persona(comun::remoto::cuenta(7, "ana")))
}

/// `release <args>` en `dir` con la plataforma `p` y quien la lanza.
fn release_con<P: Parcial + Clone + 'static>(
    g: &Git,
    dir: &Path,
    p: &P,
    quien: &dyn Fn() -> Result<Quien, Informe>,
    args: &[&str],
) -> Informe {
    let base = toma::Entorno {
        dir,
        git: g,
        quien,
        catalogo: &catalogo,
        ahora: tc2::fecha::ahora(),
    };
    let p = p.clone();
    let conectar = move || -> Paso<Box<dyn Plataforma>> { Ok(Box::new(Doble(p.clone()))) };
    let e = revision::Entorno {
        base: &base,
        conectar: &conectar,
        esperas: &[],
        claude: None,
    };
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let i = release::orden(&args, &e);
    eprintln!("  {}", i.linea());
    contrato(&i);
    i
}

/// `release v0.1.0` lanzada por el agente.
fn release_v010<P: Parcial + Clone + 'static>(g: &Git, dir: &Path, p: &P) -> Informe {
    release_con(g, dir, p, &ana, &["v0.1.0"])
}

/// Remoto bare y clon con la configuracion del revisor en `develop` y un
/// merge `--no-ff` de `feature/a` en `develop` (sin pasar a `main`).
fn con_un_merge(f: &Fixture) -> (PathBuf, PathBuf) {
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_REVISOR)], "config");
    f.crudo(&clon, &["checkout", "-q", "-b", "feature/a"]);
    escribir(&clon, "a.txt", "a\n");
    f.crudo(&clon, &["add", "a.txt"]);
    f.crudo(&clon, &["commit", "-q", "-m", "a"]);
    f.crudo(&clon, &["checkout", "-q", "develop"]);
    let mensaje = "Merge pull request #1 from o/feature/a\n\nTASK-001 alta";
    f.crudo(
        &clon,
        &["merge", "-q", "--no-ff", "-m", mensaje, "feature/a"],
    );
    f.crudo(&clon, &["push", "-q", "origin", "develop"]);
    (bare, clon)
}

/// En el clon `otro`, merge `--no-ff` de `origin/develop` en `main` con
/// `mensaje`, publicado.
fn mergear_develop_en_main(f: &Fixture, otro: &Path, mensaje: &str) {
    f.crudo(otro, &["fetch", "-q", "origin"]);
    f.crudo(otro, &["checkout", "-q", "-B", "main", "origin/main"]);
    f.crudo(
        otro,
        &["merge", "-q", "--no-ff", "-m", mensaje, "origin/develop"],
    );
    f.crudo(otro, &["push", "-q", "origin", "main"]);
}

/// Una revision de `dir`, sin el salto final.
fn rev(f: &Fixture, dir: &Path, r: &str) -> String {
    f.crudo(dir, &["rev-parse", r]).trim().to_owned()
}

/// Los tags del remoto (vacio si no hay ninguno).
fn tags(f: &Fixture, bare: &Path) -> String {
    f.refs(bare, &["refs/tags"])
}

/// T6 (a, b y c): sin PR lo abre y espera sin tag; con el PR en verde lo
/// mergea con el `sha` evaluado y pone el tag sobre ese merge (no sobre la
/// punta de `main`, que ya avanzo, ni sobre el `sha`), con las notas como
/// mensaje; repetir da `sin-cambios` sin pedir nada a la plataforma.
#[test]
fn release_abre_el_pr_mergea_pone_el_tag_y_repetir_converge() {
    let f = Fixture::nueva("release-pr");
    let g = f.git();
    let (bare, clon) = con_un_merge(&f);

    // (a) Sin PR: lo abre de `develop` a `main` con las notas y espera.
    let doble = Rc::new(Apuntes {
        pr_nuevo: 12,
        ..Apuntes::default()
    });
    let i = release_v010(&g, &clon, &doble);
    assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
    assert_eq!(i.valor("pr"), Some("12"));
    let pedido = ["develop", "main", "Release v0.1.0", NOTA].map(str::to_owned);
    assert_eq!(*doble.abiertos_nuevos.borrow(), [pedido]);
    assert!(doble.merges.borrow().is_empty());
    assert_eq!(tags(&f, &bare), "");

    // Con el PR abierto y sus puertas sin `ok`: sin merge ni tag.
    let sha = rev(&f, &bare, "develop");
    let pr = PrAbierto {
        numero: 12,
        rama: "develop".to_owned(),
        base: "main".to_owned(),
        sha: sha.clone(),
        borrador: false,
    };
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr.clone()],
        puertas: Some(Informe::nuevo(
            puertas::ESTADO_PUERTAS,
            Resultado::Esperando,
        )),
        ..Apuntes::default()
    });
    let i = release_v010(&g, &clon, &doble);
    assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
    assert!(doble.merges.borrow().is_empty());
    assert_eq!(tags(&f, &bare), "");

    // (b) Con el PR en verde: merge con el `sha` evaluado y tag sobre el.
    let otro = f.otro_clon(&bare, "otro");
    let entorno = f.entorno();
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr],
        puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
        mergear: Some(Box::new(move || {
            let git = |args: &[&str]| comun::git::git_en(&otro, &entorno, args);
            git(&["fetch", "-q", "origin"]);
            git(&["checkout", "-q", "-B", "main", "origin/main"]);
            let mensaje = "Merge pull request #12 from o/develop\n\nRelease v0.1.0";
            git(&["merge", "-q", "--no-ff", "-m", mensaje, "origin/develop"]);
            // `main` avanza antes del tag: el tag no va a su punta.
            git(&["commit", "-q", "--allow-empty", "-m", "otro en main"]);
            git(&["push", "-q", "origin", "main"]);
            // `develop` avanza tras el merge: el merge se busca por el `sha`
            // evaluado, no por la punta de `develop`.
            git(&["checkout", "-q", "-B", "develop", "origin/develop"]);
            git(&["commit", "-q", "--allow-empty", "-m", "otro en develop"]);
            git(&["push", "-q", "origin", "develop"]);
        })),
        ..Apuntes::default()
    });
    let i = release_v010(&g, &clon, &doble);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("pr"), Some("12"));
    assert_eq!(i.valor("notas"), Some("1"));
    assert_eq!(*doble.merges.borrow(), [(12, sha.clone())]);
    assert!(doble.abiertos_nuevos.borrow().is_empty());
    assert_eq!(*doble.roles.borrow(), [Rol::Persona, Rol::Persona]);
    let checks = doble.modelos.borrow().first().map(|m| m.checks.clone());
    let esperado = ["verificacion", "carril"].map(|c| (c.to_owned(), puertas::ID_ACTIONS));
    assert_eq!(checks, Some(esperado.to_vec()));
    assert_eq!(rev(&f, &bare, "v0.1.0^{commit}"), rev(&f, &bare, "main^"));
    assert_eq!(rev(&f, &bare, "v0.1.0^{commit}^2"), sha);
    let mensaje = f.crudo(&bare, &["tag", "-l", "--format=%(contents)", "v0.1.0"]);
    assert_eq!(mensaje.trim(), NOTA);

    // (c) Repetir converge sin pedir nada a la plataforma.
    let i = release_v010(&g, &clon, &Nada);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
}

/// T6b: lo que no es `vX.Y.Z` es `uso`; con `v0.1.0` publicada en `main` y
/// un merge nuevo en `develop`, pedir `v0.1.0` otra vez o una menor es
/// `version-no-mayor`, sin conectar ni poner tags.
#[test]
fn release_rechaza_lo_que_no_es_version_o_no_es_mayor() {
    let f = Fixture::nueva("release-version");
    let g = f.git();
    let (bare, clon) = con_un_merge(&f);
    f.crudo(
        &clon,
        &["tag", "-a", "-m", "v0.1.0", "v0.1.0", "origin/main"],
    );
    f.crudo(&clon, &["push", "-q", "origin", "v0.1.0"]);
    let antes = tags(&f, &bare);

    for v in ["1.2.3", "v1.2", "v1.2.3-rc1"] {
        let i = release_con(&g, &clon, &Nada, &ana, &[v]);
        assert_eq!(i.resultado, Resultado::Uso, "{v}: {}", i.linea());
    }
    for v in ["v0.1.0", "v0.0.9"] {
        let i = release_con(&g, &clon, &Nada, &ana, &[v]);
        assert_eq!(i.resultado, Resultado::Rechazada, "{v}: {}", i.linea());
        assert_eq!(i.valor("motivo"), Some("version-no-mayor"), "{v}");
        assert_eq!(i.valor("ultimo"), Some("v0.1.0"), "{v}");
    }
    assert_eq!(tags(&f, &bare), antes);
}

/// T6c: sin merges en `develop` (solo un commit directo), `rechazada
/// motivo=nada-que-publicar` sin conectar ni poner tags.
#[test]
fn release_sin_merges_nuevos_no_publica_nada() {
    let f = Fixture::nueva("release-nada");
    let g = f.git();
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_REVISOR)], "config");

    let i = release_v010(&g, &clon, &Nada);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("nada-que-publicar"));
    assert_eq!(tags(&f, &bare), "");
}

/// IMP-1 de la ronda 1: un `v0.1.0` publicado sobre la punta de `develop`
/// (ancestro de `main` por el segundo padre del merge, pero no un merge de
/// `main`) no da por publicada la release: sin el atajo, `v0.1.0` ya esta en
/// `main` y sale `version-no-mayor`, nunca `sin-cambios`.
#[test]
fn release_con_el_tag_fuera_del_merge_de_main_no_converge() {
    let f = Fixture::nueva("release-tag-fuera");
    let g = f.git();
    let (bare, clon) = con_un_merge(&f);
    f.crudo(
        &clon,
        &["tag", "-a", "-m", "v0.1.0", "v0.1.0", "origin/develop"],
    );
    f.crudo(&clon, &["push", "-q", "origin", "v0.1.0"]);
    let otro = f.otro_clon(&bare, "otro");
    mergear_develop_en_main(&f, &otro, "release a mano");
    let antes = tags(&f, &bare);

    let i = release_con(&g, &clon, &Nada, &persona, &["v0.1.0"]);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("version-no-mayor"));
    assert_eq!(tags(&f, &bare), antes);
}

/// T6d: con `develop` ya mergeado en `main` a mano y sin PR, el agente
/// recibe `requiere-persona` sin tag; la persona pone el tag, sin
/// plataforma, sobre el merge cuyo segundo padre es `origin/develop`.
#[test]
fn release_con_el_merge_hecho_solo_la_persona_pone_el_tag() {
    let f = Fixture::nueva("release-hecho");
    let g = f.git();
    let (bare, clon) = con_un_merge(&f);
    let otro = f.otro_clon(&bare, "otro");
    mergear_develop_en_main(&f, &otro, "release a mano");

    let i = release_con(&g, &clon, &Nada, &ana, &["v0.1.0"]);
    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("requiere-persona"));
    assert_eq!(tags(&f, &bare), "");

    let i = release_con(&g, &clon, &Nada, &persona, &["v0.1.0"]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("pr"), None);
    assert_eq!(rev(&f, &bare, "v0.1.0^{commit}"), rev(&f, &bare, "main"));
    assert_eq!(
        rev(&f, &bare, "v0.1.0^{commit}^2"),
        rev(&f, &bare, "develop")
    );
}
