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
    guardar_paso(git, dir, mensaje, rutas).unwrap_or_else(|i| i)
}

/// Nombres de fichero que [`guardar_todo`] no publica nunca (TASK-172a): se
/// comparan con el ultimo componente de la ruta, sin distinguir mayusculas.
/// `*.x` casa con lo que acaba en `.x`; `x.*`, con lo que empieza por `x.`;
/// el resto, con el nombre exacto. Salvo [`EXCEPCIONES_SECRETO`].
pub const PATRONES_SECRETO: &[&str] = &[
    ".env",
    ".env.*",
    "*.pem",
    "*.key",
    "*.p12",
    "*.pfx",
    "*.jks",
    "*.keystore",
    "*.kdbx",
    "*.ppk",
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    ".netrc",
    "_netrc",
    ".npmrc",
    ".pypirc",
    ".git-credentials",
    "credentials.json",
    "secrets.json",
    "secrets.yaml",
    "secrets.yml",
];

/// Plantillas sin secretos que casan con [`PATRONES_SECRETO`] y si se
/// guardan.
pub const EXCEPCIONES_SECRETO: &[&str] = &[".env.example", ".env.sample", ".env.template"];

/// Tamano maximo de un fichero que guarda [`guardar_todo`], en bytes (5 MiB):
/// lo que pasa de ahi es un binario o un volcado que no va en la rama.
pub const TAMANO_MAX: u64 = 5 * 1024 * 1024;

/// Si el nombre de `ruta` casa con [`PATRONES_SECRETO`].
fn es_secreto(ruta: &str) -> bool {
    let nombre = ruta.rsplit('/').next().unwrap_or(ruta).to_lowercase();
    if EXCEPCIONES_SECRETO.contains(&nombre.as_str()) {
        return false;
    }
    PATRONES_SECRETO.iter().any(|p| {
        if let Some(fin) = p.strip_prefix('*') {
            nombre.ends_with(fin)
        } else if let Some(inicio) = p.strip_suffix('*') {
            nombre.starts_with(inicio)
        } else {
            nombre == *p
        }
    })
}

/// Guarda en un commit todo el trabajo del worktree de `dir` con `mensaje`
/// (TASK-172a): `ok` con `commit=`, `sin-cambios` si no hay nada, o
/// `rechazada` sin commit (`motivo=estado-roto` con `a-medias=`, `sin-rama`,
/// `rama-protegida`, `secreto` o `demasiado-grande`, con `ficheros=`).
pub fn guardar_todo(git: &Git, dir: &Path, mensaje: &str) -> Informe {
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
    use super::{entradas_con_origen, es_secreto, relativa_a_la_raiz};

    /// TASK-172a: los patrones de secreto por el nombre del fichero, sin
    /// distinguir mayusculas, con las plantillas de `.env` fuera.
    #[test]
    fn patrones_de_secreto() {
        for s in [
            ".env",
            "conf/.ENV.local",
            "a/b/servidor.pem",
            "clave.KEY",
            "id_ed25519",
            ".git-credentials",
            "infra/secrets.yaml",
        ] {
            assert!(es_secreto(s), "{s}");
        }
        for no in [
            ".env.example",
            "src/env.rs",
            "id_ed25519.pub",
            "keys.rs",
            "README.md",
            "secretos.md",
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
