//! `guardar "<mensaje>" <rutas...>`: commit de las rutas dadas y solo de
//! ellas, nunca `add -A` (RF-23, ADR F1-4 D2a). Con un merge abierto (lo deja
//! `actualizar-rama` tras un conflicto) cierra el merge si las rutas resuelven
//! todos los conflictos y ya no tienen marcas.
//!
//! [`guardar_todo`] (TASK-172a, `tc2 pausa`) guarda todo el trabajo del
//! worktree con la misma lista explicita: lo que da `status` (seguidos y no
//! seguidos no ignorados; los ignorados no salen y no se guardan nunca).
//! Falla cerrado, sin commit, ante un merge, rebase, cherry-pick o revert a
//! medias, HEAD suelto o `develop`/`main`, una ruta que casa con
//! [`PATRONES_SECRETO`] o un fichero de mas de [`TAMANO_MAX`] bytes: lo que se
//! guarda se publica y sin force no hay vuelta atras.

use std::path::{Component, Path, PathBuf};

use super::remoto::{merge_abierto, rama_de_tarea, sin_resolver};
use super::{Git, Paso, Subcomando, commit_de, entradas_status, exigir, registros_status};
use crate::contrato::{Informe, Resultado, corto};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::git as txt;

const OP: &str = "guardar";

/// Guarda `rutas` (relativas a `dir`) con `mensaje`.
pub fn guardar(git: &Git, dir: &Path, mensaje: &str, rutas: &[&str]) -> Informe {
    let _hooks = git.hooks_de_la_persona();
    guardar_paso(git, dir, mensaje, rutas).unwrap_or_else(|i| i)
}

/// Nombres de fichero que [`guardar_todo`] no publica nunca (TASK-172a): se
/// comparan con el ultimo componente de la ruta, sin distinguir mayusculas.
/// Cada `*` casa con cualquier texto (tambien vacio): `*.x` con lo que
/// acaba en `.x`, `x*` con lo que empieza por `x`, `a*b` con lo que empieza
/// por `a` y acaba en `b`; sin `*`, el nombre exacto. Salvo
/// [`EXCEPCIONES_SECRETO`].
pub const PATRONES_SECRETO: &[&str] = &[
    ".env",
    ".env.*",
    ".envrc",
    "*.pem",
    "*.key",
    "*.p12",
    "*.pfx",
    "*.jks",
    "*.keystore",
    "*.kdbx",
    "*.ppk",
    "*.gpg",
    "*.tfvars",
    "*.tfstate",
    "*.tfstate.*",
    "id_rsa*",
    "id_dsa*",
    "id_ecdsa*",
    "id_ed25519*",
    ".netrc",
    "_netrc",
    ".npmrc",
    ".pypirc",
    ".git-credentials",
    ".htpasswd",
    "credentials",
    "credentials.json",
    "service-account*.json",
    "secrets.json",
    "secrets.yaml",
    "secrets.yml",
];

/// Carpetas cuyo contenido [`guardar_todo`] no publica nunca: casan con
/// cualquier componente de directorio de la ruta (no con el nombre del
/// fichero), sin distinguir mayusculas. Las excepciones no valen dentro.
pub const DIRECTORIOS_SECRETO: &[&str] = &[".env", ".aws", ".ssh", ".gnupg"];

/// Carpetas de secretos que solo cuentan en la raiz del repositorio: un
/// `secrets/` arriba del todo guarda secretos, pero `src/secrets/mod.rs` es
/// codigo (IMP-4 de la ronda 2 de TASK-172a).
pub const DIRECTORIOS_SECRETO_RAIZ: &[&str] = &["secrets"];

/// Nombres sin secretos que casan con [`PATRONES_SECRETO`] y si se guardan:
/// plantillas de `.env` y claves publicas (`*.pub`). Misma forma que los
/// patrones.
pub const EXCEPCIONES_SECRETO: &[&str] = &[".env.example", ".env.sample", ".env.template", "*.pub"];

/// Tamano maximo de un fichero que guarda [`guardar_todo`], en bytes (5 MiB):
/// lo que pasa de ahi es un binario o un volcado que no va en la rama.
pub const TAMANO_MAX: u64 = 5 * 1024 * 1024;

/// Si `nombre` (en minusculas) casa con `patron` (forma de
/// [`PATRONES_SECRETO`]).
fn casa(patron: &str, nombre: &str) -> bool {
    let mut partes = patron.split('*');
    let primera = partes.next().unwrap_or_default();
    let Some(mut resto) = nombre.strip_prefix(primera) else {
        return false;
    };
    let siguientes: Vec<&str> = partes.collect();
    let Some((ultima, medias)) = siguientes.split_last() else {
        // Sin `*`: el nombre exacto.
        return resto.is_empty();
    };
    for m in medias {
        match resto.find(m) {
            Some(i) => resto = &resto[i + m.len()..],
            None => return false,
        }
    }
    resto.ends_with(ultima)
}

/// Si `ruta` (relativa, con `/`) esta en una carpeta de
/// [`DIRECTORIOS_SECRETO`] o su nombre casa con [`PATRONES_SECRETO`] sin
/// casar con [`EXCEPCIONES_SECRETO`].
fn es_secreto(ruta: &str) -> bool {
    let ruta = ruta.to_lowercase();
    let mut partes: Vec<&str> = ruta.split('/').collect();
    let nombre = partes.pop().unwrap_or_default();
    if partes.iter().any(|d| DIRECTORIOS_SECRETO.contains(d))
        || partes
            .first()
            .is_some_and(|d| DIRECTORIOS_SECRETO_RAIZ.contains(d))
    {
        return true;
    }
    !EXCEPCIONES_SECRETO.iter().any(|p| casa(p, nombre))
        && PATRONES_SECRETO.iter().any(|p| casa(p, nombre))
}

/// Guarda en un commit todo el trabajo del worktree de `dir` con `mensaje`
/// (TASK-172a): `ok` con `commit=`, `sin-cambios` si no hay nada, o
/// `rechazada` sin commit (`motivo=estado-roto` con `a-medias=`, `sin-rama`,
/// `rama-protegida`, `secreto` o `demasiado-grande`, con `ficheros=`).
pub fn guardar_todo(git: &Git, dir: &Path, mensaje: &str) -> Informe {
    let _hooks = git.hooks_de_la_persona();
    guardar_todo_paso(git, dir, mensaje).unwrap_or_else(|i| i)
}

fn guardar_todo_paso(git: &Git, dir: &Path, mensaje: &str) -> Paso<Informe> {
    let raiz =
        PathBuf::from(exigir(git, dir, OP, Subcomando::RevParse, &["--show-toplevel"])?.trim());
    if let Some(operacion) = a_medias(git, &raiz)? {
        return Ok(Informe::nuevo(OP, Resultado::Rechazada)
            .con("motivo", "estado-roto")
            .con("a-medias", operacion)
            .diagnostico(Mensaje::nuevo(&txt::ESTADO_ROTO).con("operacion", operacion)));
    }
    rama_de_tarea(git, &raiz, OP)?;
    let salida = exigir(
        git,
        &raiz,
        OP,
        Subcomando::Status,
        &["--porcelain", "-z", "--untracked-files=all"],
    )?;
    let mut rutas = Vec::new();
    for (xy, ruta, origen) in registros_status(&salida) {
        // El origen de un renombrado tambien entra: si no, su borrado queda
        // en el indice y el worktree no queda limpio.
        if let (Some(o), true) = (origen, xy.starts_with('R')) {
            rutas.push(o);
        }
        rutas.push(ruta);
    }
    if rutas.is_empty() {
        return Ok(Informe::nuevo(OP, Resultado::SinCambios));
    }
    let en_disco = |r: &String| raiz.join(r).symlink_metadata().ok();
    let secretos: Vec<String> = rutas
        .iter()
        .filter(|r| es_secreto(r) && en_disco(r).is_some())
        .cloned()
        .collect();
    if !secretos.is_empty() {
        return Ok(Informe::nuevo(OP, Resultado::Rechazada)
            .con("motivo", "secreto")
            .con_lista("ficheros", secretos.clone())
            .diagnostico(
                Mensaje::nuevo(&txt::SECRETO_SIN_PUBLICAR).con("ficheros", secretos.join(" ")),
            ));
    }
    let grandes: Vec<String> = rutas
        .iter()
        .filter(|r| en_disco(r).is_some_and(|m| m.len() > TAMANO_MAX))
        .cloned()
        .collect();
    if !grandes.is_empty() {
        return Ok(Informe::nuevo(OP, Resultado::Rechazada)
            .con("motivo", "demasiado-grande")
            .con_lista("ficheros", grandes.clone())
            .diagnostico(
                Mensaje::nuevo(&txt::DEMASIADO_GRANDE)
                    .con("ficheros", grandes.join(" "))
                    .con("max", TAMANO_MAX.to_string()),
            ));
    }
    let lista: Vec<&str> = rutas.iter().map(String::as_str).collect();
    guardar_paso(git, &raiz, mensaje, &lista)
}

/// La operacion de git que esta a medias en `dir` (merge, rebase,
/// cherry-pick o revert), si hay una.
fn a_medias(git: &Git, dir: &Path) -> Paso<Option<&'static str>> {
    for (r, nombre) in [
        ("MERGE_HEAD", "merge"),
        ("CHERRY_PICK_HEAD", "cherry-pick"),
        ("REVERT_HEAD", "revert"),
        ("REBASE_HEAD", "rebase"),
    ] {
        if commit_de(git, dir, OP, r)?.is_some() {
            return Ok(Some(nombre));
        }
    }
    for carpeta in ["rebase-merge", "rebase-apply"] {
        let p = exigir(git, dir, OP, Subcomando::RevParse, &["--git-path", carpeta])?;
        if dir.join(p.trim()).exists() {
            return Ok(Some("rebase"));
        }
    }
    Ok(None)
}

fn uso(motivo: &str) -> Informe {
    Informe::nuevo(OP, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(&crate::i18n::catalogo::cli::USO_GUARDAR)
}

fn guardar_paso(git: &Git, dir: &Path, mensaje: &str, rutas: &[&str]) -> Paso<Informe> {
    if mensaje.trim().is_empty() {
        return Err(uso("mensaje-vacio"));
    }
    if rutas.is_empty() {
        return Err(uso("sin-rutas"));
    }
    let prefijo = exigir(git, dir, OP, Subcomando::RevParse, &["--show-prefix"])?;
    let mut desde_raiz = Vec::with_capacity(rutas.len());
    for r in rutas {
        match relativa_a_la_raiz(prefijo.trim(), r) {
            Some(p) => desde_raiz.push(p),
            None => return Err(uso("ruta-fuera-del-repo")),
        }
    }
    let mut args = vec!["--"];
    args.extend_from_slice(rutas);

    if merge_abierto(git, dir, OP)? {
        let pendientes: Vec<String> = sin_resolver(git, dir, OP)?
            .into_iter()
            .filter(|f| !desde_raiz.contains(f))
            .collect();
        if !pendientes.is_empty() {
            return Ok(Informe::nuevo(OP, Resultado::Rechazada)
                .con("motivo", "conflicto-sin-resolver")
                .con_lista("ficheros", pendientes.clone())
                .diagnostico(
                    Mensaje::nuevo(&txt::RESUELVE_Y_GUARDA_CON_EL_RESTO)
                        .con("ficheros", pendientes.join(" ")),
                ));
        }
        let con_marcas: Vec<String> = rutas
            .iter()
            .filter(|r| tiene_marcas(&dir.join(r)))
            .map(|r| (*r).to_owned())
            .collect();
        if !con_marcas.is_empty() {
            return Ok(Informe::nuevo(OP, Resultado::Rechazada)
                .con("motivo", "marcas-de-conflicto")
                .con_lista("ficheros", con_marcas.clone())
                .diagnostico(
                    Mensaje::nuevo(&txt::QUITA_LAS_MARCAS).con("ficheros", con_marcas.join(" ")),
                ));
        }
        let estado = exigir(
            git,
            dir,
            OP,
            Subcomando::Status,
            &["--porcelain", "-z", "--untracked-files=all"],
        )?;
        let (add, _) = repartir(dir, rutas, &desde_raiz, &entradas_con_origen(&estado));
        if !add.is_empty() {
            let mut a = vec!["--"];
            a.extend_from_slice(&add);
            exigir(git, dir, OP, Subcomando::Add, &a)?;
        }
        // Durante un merge el commit es del indice entero (el merge), no
        // parcial: git no admite rutas aqui.
        exigir(git, dir, OP, Subcomando::Commit, &["-q", "-m", mensaje])?;
        let head = commit_de(git, dir, OP, "HEAD")?.unwrap_or_default();
        return Ok(Informe::nuevo(OP, Resultado::Ok)
            .con("commit", corto(&head))
            .con("tipo", "merge")
            .con("ficheros", rutas.len().to_string())
            .con("sin-guardar", sin_guardar(git, dir)?.to_string()));
    }

    let mut status = vec!["--porcelain", "-z", "--untracked-files=all"];
    status.extend_from_slice(&args);
    let salida = exigir(git, dir, OP, Subcomando::Status, &status)?;
    let cambios = entradas_status(&salida).len();
    if cambios == 0 {
        return Ok(Informe::nuevo(OP, Resultado::SinCambios)
            .con("sin-guardar", sin_guardar(git, dir)?.to_string()));
    }
    let (add, commit) = repartir(dir, rutas, &desde_raiz, &entradas_con_origen(&salida));
    if !add.is_empty() {
        let mut a = vec!["--"];
        a.extend_from_slice(&add);
        exigir(git, dir, OP, Subcomando::Add, &a)?;
    }
    // `--only`: el commit lleva solo estas rutas aunque haya otras en el
    // indice (RF-23).
    let mut c = vec!["-q", "-m", mensaje, "--only", "--"];
    c.extend_from_slice(&commit);
    exigir(git, dir, OP, Subcomando::Commit, &c)?;
    let head = commit_de(git, dir, OP, "HEAD")?.unwrap_or_default();
    Ok(Informe::nuevo(OP, Resultado::Ok)
        .con("commit", corto(&head))
        .con("ficheros", cambios.to_string())
        .con("sin-guardar", sin_guardar(git, dir)?.to_string()))
}

/// Reparte las rutas pedidas en las que hay que pasar al indice (`add`) y
/// las que entran en el commit:
/// - en disco: `add` y commit;
/// - borrada en el worktree sin pasar al indice (` D`): `add` y commit;
/// - borrada ya en el indice (`git rm`, origen de un `git mv`): solo commit,
///   porque `add` de una ruta que no esta ni en disco ni en el indice falla;
/// - desconocida para git y ausente del disco: se ignora (nada que guardar).
fn repartir<'a>(
    dir: &Path,
    rutas: &[&'a str],
    desde_raiz: &[String],
    status: &[(String, String)],
) -> (Vec<&'a str>, Vec<&'a str>) {
    let (mut add, mut commit) = (Vec::new(), Vec::new());
    for (r, raiz) in rutas.iter().zip(desde_raiz) {
        let estados: Vec<&str> = status
            .iter()
            .filter(|(_, s)| {
                s == raiz
                    || s.strip_prefix(raiz.as_str())
                        .is_some_and(|resto| resto.starts_with('/'))
            })
            .map(|(xy, _)| xy.as_str())
            .collect();
        if dir.join(r).symlink_metadata().is_ok() || estados.iter().any(|xy| xy.ends_with('D')) {
            add.push(*r);
            commit.push(*r);
        } else if !estados.is_empty() {
            commit.push(*r);
        }
    }
    (add, commit)
}

/// Como [`entradas_status`], pero un renombrado tambien aporta su ruta de
/// origen, como borrada en el indice (`D `). La copia (`C`) tambien trae el
/// origen, pero el origen sigue ahi.
fn entradas_con_origen(salida: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for (xy, ruta, origen) in registros_status(salida) {
        if let (Some(o), true) = (origen, xy.starts_with('R')) {
            v.push(("D ".to_owned(), o));
        }
        v.push((xy, ruta));
    }
    v
}

/// Cambios que quedan en el worktree sin guardar (se informan, no se tocan).
fn sin_guardar(git: &Git, dir: &Path) -> Paso<usize> {
    let s = exigir(
        git,
        dir,
        OP,
        Subcomando::Status,
        &["--porcelain", "-z", "--untracked-files=all"],
    )?;
    Ok(entradas_status(&s).len())
}

/// Lineas de marca de conflicto que deja git (`<<<<<<< ` y `>>>>>>> `).
fn tiene_marcas(fichero: &Path) -> bool {
    std::fs::read(fichero).is_ok_and(|b| {
        String::from_utf8_lossy(&b).lines().any(|l| {
            l.starts_with("<<<<<<< ")
                || l.starts_with(">>>>>>> ")
                || l == "<<<<<<<"
                || l == ">>>>>>>"
        })
    })
}

/// Ruta relativa a la raiz del worktree, con `/`, resolviendo `.` y `..`.
/// `None` si sale del worktree o es absoluta.
fn relativa_a_la_raiz(prefijo: &str, ruta: &str) -> Option<String> {
    let mut partes: Vec<String> = prefijo
        .split('/')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    let ruta = ruta.replace('\\', "/");
    for c in Path::new(&ruta).components() {
        match c {
            Component::Normal(p) => partes.push(p.to_string_lossy().into_owned()),
            Component::CurDir => {}
            Component::ParentDir => {
                partes.pop()?;
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(partes.join("/"))
}

#[cfg(test)]
mod tests {
    use super::{
        DIRECTORIOS_SECRETO, DIRECTORIOS_SECRETO_RAIZ, EXCEPCIONES_SECRETO, PATRONES_SECRETO, casa,
        entradas_con_origen, es_secreto, relativa_a_la_raiz,
    };

    /// Un nombre de ejemplo que casa con `patron`: cada `*` por `x` (y, si
    /// el patron empieza o acaba en `*`, tambien con texto delante o detras).
    fn ejemplos(patron: &str) -> Vec<String> {
        let base = patron.replace('*', "x");
        let mut v = vec![base.clone(), patron.replace('*', "")];
        if patron.contains('*') {
            v.push(patron.replacen('*', "algo.largo", 1).replace('*', ""));
        }
        v.retain(|e| !e.is_empty());
        v
    }

    /// TASK-172a (IMP-1 de la ronda 1): cada patron para (con mayusculas y en
    /// una subcarpeta), cada carpeta de secretos para lo que haya dentro,
    /// cada excepcion pasa, y los casos que publico la sonda del revisor se
    /// paran.
    #[test]
    fn patrones_de_secreto() {
        for p in PATRONES_SECRETO {
            for e in ejemplos(p) {
                // `*.pub` es excepcion: un ejemplo que acabe asi no cuenta.
                if casa("*.pub", &e) {
                    continue;
                }
                assert!(es_secreto(&e), "{p}: {e}");
                assert!(es_secreto(&format!("a/b/{}", e.to_uppercase())), "{p}: {e}");
            }
        }
        for d in DIRECTORIOS_SECRETO {
            for dentro in [
                format!("{d}/x.txt"),
                format!("a/{d}/b/README.md"),
                format!("{}/config", d.to_uppercase()),
                format!("{d}/id_rsa.pub"),
            ] {
                assert!(es_secreto(&dentro), "{d}: {dentro}");
            }
        }
        for d in DIRECTORIOS_SECRETO_RAIZ {
            assert!(es_secreto(&format!("{d}/db.txt")), "{d}");
            assert!(es_secreto(&format!("{}/x", d.to_uppercase())), "{d}");
            assert!(!es_secreto(&format!("src/{d}/mod.rs")), "{d}");
            assert!(!es_secreto(&format!("crates/a/{d}/b.rs")), "{d}");
        }
        for p in EXCEPCIONES_SECRETO {
            for e in ejemplos(p) {
                assert!(!es_secreto(&e), "{p}: {e}");
            }
        }
        // La sonda de la ronda 1 (todos se publicaban) y otros obvios.
        for s in [
            ".envrc",
            ".aws/credentials",
            "terraform.tfvars",
            "a.tfstate",
            "a.tfstate.backup",
            ".env/x",
            "secrets/db.txt",
            "service-account.json",
            "service-account-prod.json",
            "claves.gpg",
            ".htpasswd",
            "id_rsa.bak",
            "id_ed25519.old",
            "credentials",
            ".ssh/config",
            ".gnupg/pubring.kbx",
            "conf/.ENV.local",
            "cert.P12",
            "cert.pfx",
            ".netrc",
            ".npmrc",
            ".pypirc",
        ] {
            assert!(es_secreto(s), "{s}");
        }
        for no in [
            ".env.example",
            "conf/.env.sample",
            "id_rsa.pub",
            "id_ed25519.pub",
            "src/env.rs",
            "keys.rs",
            "README.md",
            "secretos.md",
            "docs/secrets.md",
            "credentials.md",
            "environment/x.txt",
            "a.tf",
        ] {
            assert!(!es_secreto(no), "{no}");
        }
    }

    /// Un renombrado (`R`) aporta su origen como `D `; una copia (`C`), no.
    #[test]
    fn el_origen_cuenta_solo_en_los_renombrados() {
        let s = "R  nuevo.txt\0viejo.txt\0C  copia.txt\0orig.txt\0 M a.txt\0";
        let par = |xy: &str, r: &str| (xy.to_owned(), r.to_owned());
        assert_eq!(
            entradas_con_origen(s),
            vec![
                par("D ", "viejo.txt"),
                par("R ", "nuevo.txt"),
                par("C ", "copia.txt"),
                par(" M", "a.txt"),
            ]
        );
    }

    #[test]
    fn rutas_relativas_a_la_raiz() {
        assert_eq!(
            relativa_a_la_raiz("", "a/b.txt").as_deref(),
            Some("a/b.txt")
        );
        assert_eq!(
            relativa_a_la_raiz("sub/", "./x.txt").as_deref(),
            Some("sub/x.txt")
        );
        assert_eq!(
            relativa_a_la_raiz("sub/", "..\\y.txt").as_deref(),
            Some("y.txt")
        );
        assert_eq!(relativa_a_la_raiz("", "../fuera.txt"), None);
        assert_eq!(relativa_a_la_raiz("", "/abs.txt"), None);
    }
}
