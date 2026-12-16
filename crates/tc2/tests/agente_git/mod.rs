//! Para los E2E de F6-1 (TASK-047): el agente crea una rama con un commit y
//! la empuja con su propia identidad, por git y con el entorno de
//! `tc2::plataforma::entorno_git` (cabecera por `GIT_CONFIG_*`, autor del
//! agente). La configuracion de git del usuario queda fuera (ni su ayudante
//! de credenciales ni su firma): si el push sale, es por el token del
//! agente. Carpeta temporal bajo `std::env::temp_dir()`, borrada al soltar.
//!
//! F6-2 (TASK-048): [`preparar_rama`] deja la rama con su commit sin
//! empujarla, para que la empuje `tc2::revision::publicar` con el entorno
//! que da el adaptador (`entorno-push`).
//!
//! TASK-066d: [`clonar`] deja el clon en `base` con el entorno del agente,
//! y [`equipo`] lanza `tc2` desde tres clones a la vez contra el remoto real.
//! [`identificar`] deja en un clon la persona del token (TASK-066d, TASK-196b).

#![allow(dead_code)]
#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::comun::Fixture;
use crate::comun::git::git_en;
use tc2::contrato::Resultado;
use tc2::git::{self, Git};
use tc2::identidad;
use tc2::plataforma::{AutorGit, CredencialesFijas, Proveedor, Rol, Secreto, entorno_git};

pub mod equipo;

/// Clon temporal del agente.
pub struct Clon {
    /// Carpeta temporal con la configuracion aislada; se borra al soltar.
    fixture: Fixture,
    pub dir: PathBuf,
    env: Vec<(OsString, OsString)>,
    /// Solo el aislamiento de la configuracion del usuario, sin token: el
    /// entorno base del puerto `Git` de F6-2.
    pub aislado: Vec<(OsString, OsString)>,
}

impl Clon {
    pub fn git(&self, dir: &Path, args: &[&str]) -> String {
        git_en(dir, &self.env, args).trim().to_owned()
    }

    /// El entorno del agente: configuracion aislada, cabecera con su token y
    /// su autor.
    pub fn entorno(&self) -> Vec<(OsString, OsString)> {
        self.env.clone()
    }

    /// La carpeta temporal del clon (se borra al soltarlo).
    pub fn raiz(&self) -> &Path {
        &self.fixture.raiz
    }
}

/// Clona `base` de `url_repo` en una carpeta temporal `nombre`, con el token
/// del agente (tambien prueba que el agente lee por git) y su autor, y deja
/// el clon en `base` siguiendo a `origin/<base>`.
pub fn clonar(
    proveedor: Proveedor,
    (url_repo, prefijo): (&str, &str),
    token: &Secreto,
    autor: &AutorGit,
    base: &str,
    nombre: &str,
) -> Clon {
    let fixture = Fixture::nueva(nombre);
    let aislado = fixture.entorno();
    let mut env = aislado.clone();
    env.extend(entorno_git(proveedor, prefijo, token, Some(autor)));
    let clon = Clon {
        dir: fixture.raiz.join("clon"),
        fixture,
        env,
        aislado,
    };
    clon.git(&clon.fixture.raiz, &["init", "-q", "-b", base, "clon"]);
    clon.git(&clon.dir, &["remote", "add", "origin", url_repo]);
    clon.git(&clon.dir, &["fetch", "-q", "origin", base]);
    clon.git(
        &clon.dir,
        &[
            "checkout",
            "-q",
            "-B",
            base,
            "--track",
            &format!("origin/{base}"),
        ],
    );
    clon
}

/// `tc2 identidad` en el clon `c` por el camino de produccion, con un
/// terminal y el token de la `persona`: la linea de contrato (TASK-066d; el
/// lote real de TASK-196b la necesita para que el agente actue en su nombre).
pub fn identificar(c: &Clon, persona: Secreto) -> String {
    let g = Git::nuevo().con_entorno(c.entorno());
    let e = identidad::Entorno {
        dir: &c.dir,
        git: &g,
        tty: true,
        credenciales: Box::new(CredencialesFijas::nuevas().con(Rol::Persona, persona)),
        ahora: tc2::fecha::ahora(),
    };
    identidad::orden(&[], e).linea()
}

/// Clona `base` de `url_repo` (con el token del agente: tambien prueba que
/// el agente lee por git) y crea `rama` con un commit de `autor`, sin
/// empujarla. Devuelve el clon y el sha del commit.
pub fn preparar_rama(
    proveedor: Proveedor,
    url_repo: &str,
    prefijo: &str,
    token: &Secreto,
    autor: &AutorGit,
    (base, rama): (&str, &str),
) -> (Clon, String) {
    let nombre = format!("e2e-agente-{}", rama.replace('/', "-"));
    let clon = clonar(proveedor, (url_repo, prefijo), token, autor, base, &nombre);
    clon.git(&clon.dir, &["checkout", "-q", "-b", rama]);
    let fichero = format!("e2e/{}.txt", rama.replace('/', "-"));
    std::fs::create_dir_all(clon.dir.join("e2e")).unwrap();
    std::fs::write(clon.dir.join(&fichero), "commit del agente (TASK-047)\n").unwrap();
    clon.git(&clon.dir, &["add", &fichero]);
    clon.git(
        &clon.dir,
        &["commit", "-q", "-m", "e2e: commit del agente (TASK-047)"],
    );
    let sha = clon.git(&clon.dir, &["rev-parse", "HEAD"]);
    (clon, sha)
}

/// Como [`preparar_rama`], y empuja la rama con `tc2::git::push`.
pub fn publicar_rama(
    proveedor: Proveedor,
    url_repo: &str,
    prefijo: &str,
    token: &Secreto,
    autor: &AutorGit,
    ramas: (&str, &str),
) -> (Clon, String) {
    let (clon, sha) = preparar_rama(proveedor, url_repo, prefijo, token, autor, ramas);
    let g = Git::nuevo().con_entorno(clon.env.clone());
    let i = git::push(&g, &clon.dir, &git::ESPERAS_PUSH);
    eprintln!("  {}", i.linea());
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    (clon, sha)
}
