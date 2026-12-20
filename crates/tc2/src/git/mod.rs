//! Capa de operaciones Git deterministas (F2-2, ADR F1-4).
//!
//! Cada operacion es una funcion que recibe el puerto [`Git`] y la carpeta
//! desde la que se lanza, y devuelve un [`Informe`] con el contrato de
//! salida. Son publicas en la biblioteca para que las compongan los comandos
//! de fase (F2-3, F3-6, F7-3); en el binario solo se ven `guardar` y
//! `actualizar-rama` (D1a).
//!
//! El remoto es siempre `origin` y las bases, `origin/develop`,
//! `origin/main` (ADR F1-3) u `origin/lote/<nombre>` (F4-7); la de cada
//! tarea la da [`crate::tarea::base_de`] y quien llama la pasa.

mod diff;
pub(crate) mod estado;
mod guardar;
mod notas;
#[cfg(test)]
pub(crate) mod prueba;
mod puerto;
pub(crate) mod rama;
pub(crate) mod remoto;
mod tag;
mod worktree;

pub(crate) use diff::{borrados, texto_de_rama};
pub use diff::{diff_tarea, ficheros_de_rama, ficheros_entre, numstat};
pub use estado::{Cambio, Sello};
pub use guardar::{
    DIRECTORIOS_SECRETO, DIRECTORIOS_SECRETO_RAIZ, EXCEPCIONES_SECRETO, PATRONES_SECRETO,
    TAMANO_MAX, guardar, guardar_todo,
};
pub use notas::{es_merge_del_primer_padre, merge_con_segundo_padre, notas_release};
pub use puerto::{
    ErrorGit, Git, PREFIJO_REFS_PROPIAS, RamaPropia, SalidaCruda, SalidaGit, Subcomando,
};
pub use rama::{
    comprobar_id, comprobar_id_salvo, crear_rama_y_worktree, fechas_de_ramas, ids_con_rama,
    localizar_principal, partes_de_rama, reanudar, validar_base,
};
pub use remoto::{
    ESPERAS_PUSH, FalloRemoto, actualizar_principal, actualizar_rama, clasificar_fallo_remoto,
    fetch, push,
};
pub use tag::{es_tag_de_release, tag_anotado, ultimo_tag};
pub(crate) use worktree::quitar_en;
pub use worktree::{quitar_worktree, worktree_publicado};

use std::path::{Component, Path, PathBuf};

pub(crate) use puerto::primera_linea_no_vacia;
use puerto::{Salida, primera_linea};

use crate::contrato::{Informe, Resultado};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::git as txt;

/// Nombre del remoto (ADR F1-3).
pub const REMOTO: &str = "origin";

/// Carpeta de los worktrees de tarea, relativa al worktree principal.
pub const CARPETA_WORKTREES: &str = crate::huella::CARPETA_WORKTREES;

/// Resultado interno: el `Err` ya es el informe que se devuelve.
pub(crate) type Paso<T> = Result<T, Informe>;

/// El worktree principal de `dir` con lo de ahora del remoto (4D-16): si hay
/// `origin`, `fetch`, y si falla, su informe. El preambulo de las ordenes
/// que exigen red (`plan`, `start`, `review`, `descartar`, `liberar`...);
/// `op` es la orden que pregunta por el remoto.
pub fn traer(git: &Git, dir: &Path, op: &str) -> Result<PathBuf, Informe> {
    let principal = localizar_principal(git, dir)?;
    if estado::hay_remoto(git, &principal, op)? {
        let f = fetch(git, &principal);
        if !f.resultado.es_exito() {
            return Err(f);
        }
    }
    Ok(principal)
}

/// La salida de una llamada a `git` (cualquier forma del puerto), con el
/// fallo al lanzar convertido en un informe `error` con `git=<sub>`.
pub(crate) fn lanzado<S>(op: &str, sub: Subcomando, r: Result<S, ErrorGit>) -> Paso<S> {
    r.map_err(|e| {
        Informe::nuevo(op, Resultado::Error)
            .con("git", sub.nombre())
            .diagnostico(e.mensaje())
    })
}

/// Como [`lanzado`], pero un codigo distinto de 0 tambien es `error`.
pub(crate) fn exigida<S: Salida>(op: &str, sub: Subcomando, r: Result<S, ErrorGit>) -> Paso<S> {
    let s = lanzado(op, sub, r)?;
    if s.codigo() == 0 {
        Ok(s)
    } else {
        Err(Informe::nuevo(op, Resultado::Error)
            .con("git", sub.nombre())
            .diagnostico(git_fallo(sub, &s)))
    }
}

/// Lanza `git` y convierte el fallo al lanzar en un informe `error`.
pub(crate) fn correr(
    git: &Git,
    dir: &Path,
    op: &str,
    sub: Subcomando,
    args: &[&str],
) -> Paso<SalidaGit> {
    lanzado(op, sub, git.ejecutar(dir, sub, args))
}

/// Diagnostico de un subcomando de git que termino con error.
pub(crate) fn git_fallo(sub: Subcomando, s: &impl Salida) -> Mensaje {
    Mensaje::nuevo(&txt::GIT_FALLO)
        .con("subcomando", sub.nombre())
        .con("error", primera_linea(s.stderr()))
}

/// Como [`correr`], pero un codigo distinto de 0 tambien es `error`.
pub(crate) fn exigir(
    git: &Git,
    dir: &Path,
    op: &str,
    sub: Subcomando,
    args: &[&str],
) -> Paso<String> {
    Ok(exigida(op, sub, git.ejecutar(dir, sub, args))?.stdout)
}

/// Commit al que apunta `referencia`, o `None` si no existe.
pub(crate) fn commit_de(git: &Git, dir: &Path, op: &str, referencia: &str) -> Paso<Option<String>> {
    objeto_de(git, dir, op, &format!("{referencia}^{{commit}}"))
}

/// SHA del objeto que nombra `expresion` (`<commit>^{tree}`,
/// `<commit>:<ruta>`...), o `None` si no existe.
pub(crate) fn objeto_de(git: &Git, dir: &Path, op: &str, expresion: &str) -> Paso<Option<String>> {
    let s = correr(
        git,
        dir,
        op,
        Subcomando::RevParse,
        &["-q", "--verify", "--end-of-options", expresion],
    )?;
    Ok(s.exito().then(|| s.stdout.trim().to_owned()))
}

/// Si `a` esta contenido en `b`.
pub(crate) fn es_ancestro(git: &Git, dir: &Path, op: &str, a: &str, b: &str) -> Paso<bool> {
    let s = correr(
        git,
        dir,
        op,
        Subcomando::MergeBase,
        &["--is-ancestor", a, b],
    )?;
    match s.codigo {
        0 => Ok(true),
        1 => Ok(false),
        _ => {
            Err(Informe::nuevo(op, Resultado::Error)
                .diagnostico(git_fallo(Subcomando::MergeBase, &s)))
        }
    }
}

/// Si el commit `sha`, que viene de texto, existe y esta contenido en
/// `referencia` (que tambien tiene que existir). Unico sitio que combina
/// [`commit_de`] con [`es_ancestro`] para validar un sha leido de una tarea.
pub(crate) fn contiene(git: &Git, dir: &Path, op: &str, sha: &str, referencia: &str) -> Paso<bool> {
    Ok(commit_de(git, dir, op, sha)?.is_some()
        && commit_de(git, dir, op, referencia)?.is_some()
        && es_ancestro(git, dir, op, sha, referencia)?)
}

/// `git merge-tree --write-tree <args>`: el arbol de la mezcla, sin tocar
/// arbol de trabajo, indice ni refs. `None` si la mezcla tiene conflictos
/// (codigo 1); otro codigo, o un 0 sin SHA en la primera linea, es `error`.
/// Lo usan el diff incremental de `hallazgos desde` y el revert de
/// `actualizar --deshacer` (TASK-200).
pub(crate) fn arbol_de_fusion(
    git: &Git,
    dir: &Path,
    op: &str,
    args: &[&str],
) -> Paso<Option<String>> {
    let mut todos = vec!["--write-tree"];
    todos.extend_from_slice(args);
    let s = correr(git, dir, op, Subcomando::MergeTree, &todos)?;
    let arbol = s.stdout.lines().next().unwrap_or_default().trim();
    match s.codigo {
        0 if es_sha(arbol) => Ok(Some(arbol.to_owned())),
        1 => Ok(None),
        _ => Err(Informe::nuevo(op, Resultado::Error)
            .con("git", Subcomando::MergeTree.nombre())
            .diagnostico(git_fallo(Subcomando::MergeTree, &s))),
    }
}

/// Rama local en la que esta `dir`, o `None` si HEAD esta suelto.
pub(crate) fn rama_actual(git: &Git, dir: &Path, op: &str) -> Paso<Option<String>> {
    let s = exigir(
        git,
        dir,
        op,
        Subcomando::RevParse,
        &["--symbolic-full-name", "HEAD"],
    )?;
    Ok(s.trim().strip_prefix("refs/heads/").map(str::to_owned))
}

/// Formato de [`historia`]: SHA, padres, instante del commit y asunto,
/// separados por U+001F.
pub const FORMATO_HISTORIA: &str = "--format=%H%x1f%P%x1f%ct%x1f%s";

/// La historia de `develop` para la estimacion (F3-13; ADR F1-17, punto 1):
/// un solo `git log` de `origin/develop` o, sin el, de `develop`, con
/// [`FORMATO_HISTORIA`]. Sin ninguna de las dos, vacia (no hay commits que
/// contar).
pub fn historia(git: &Git, dir: &Path, op: &str) -> Paso<String> {
    for r in ["refs/remotes/origin/develop", "refs/heads/develop"] {
        if commit_de(git, dir, op, r)?.is_some() {
            return exigir(git, dir, op, Subcomando::Log, &[FORMATO_HISTORIA, r, "--"]);
        }
    }
    Ok(String::new())
}

/// `develop` y `main` no se tocan desde una operacion de tarea.
pub(crate) fn es_protegida(rama: &str) -> bool {
    rama == "develop" || rama == "main"
}

/// La regla de SHA de commit vive en `distribucion` (MEN-4 de TASK-153), que
/// tambien usa `xtask`.
pub(crate) use distribucion::es_sha;

/// La rama `rama` de `origin` (`origin/<rama>`): la forma en que se compara
/// con la base de una tarea ([`crate::tarea::base_de`]).
pub fn en_origin(rama: &str) -> String {
    format!("{REMOTO}/{rama}")
}

/// Un worktree de `git worktree list --porcelain`.
#[derive(Debug, Clone)]
pub(crate) struct Worktree {
    pub ruta: PathBuf,
    pub rama: Option<String>,
    /// Con `git worktree lock`: `git worktree remove` lo rechaza.
    pub bloqueado: bool,
}

pub(crate) fn worktrees(git: &Git, dir: &Path, op: &str) -> Paso<Vec<Worktree>> {
    let s = exigir(git, dir, op, Subcomando::Worktree, &["list", "--porcelain"])?;
    let mut v: Vec<Worktree> = Vec::new();
    for l in s.lines() {
        if let Some(r) = l.strip_prefix("worktree ") {
            v.push(Worktree {
                ruta: PathBuf::from(r),
                rama: None,
                bloqueado: false,
            });
        } else if let (Some(r), Some(w)) = (l.strip_prefix("branch refs/heads/"), v.last_mut()) {
            w.rama = Some(r.to_owned());
        } else if let (true, Some(w)) = (l == "locked" || l.starts_with("locked "), v.last_mut()) {
            w.bloqueado = true;
        }
    }
    Ok(v)
}

/// Si dos rutas son la misma carpeta (en Windows `git` escribe `C:/...` y el
/// sistema puede dar nombres cortos 8.3: se comparan canonicas si existen).
pub(crate) fn misma_ruta(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => normalizar(a) == normalizar(b),
    }
}

fn normalizar(p: &Path) -> Vec<String> {
    p.components()
        .filter(|c| !matches!(c, Component::CurDir))
        .map(|c| {
            let t = c.as_os_str().to_string_lossy().replace('\\', "/");
            if cfg!(windows) { t.to_lowercase() } else { t }
        })
        .collect()
}

/// Registros de `git status --porcelain -z`: (estado XY, ruta, origen). Las
/// de renombrado (`R`) y copia (`C`) traen un segundo campo, la ruta de
/// origen.
pub(crate) fn registros_status(salida: &str) -> Vec<(String, String, Option<String>)> {
    let mut v = Vec::new();
    let mut campos = salida.split('\0').filter(|c| !c.is_empty());
    while let Some(c) = campos.next() {
        let xy = c.get(..2).unwrap_or(c).to_owned();
        let ruta = c.get(3..).unwrap_or("").to_owned();
        let origen = if xy.starts_with('R') || xy.starts_with('C') {
            campos.next().map(str::to_owned)
        } else {
            None
        };
        v.push((xy, ruta, origen));
    }
    v
}

/// Entradas de `git status --porcelain -z`: (estado XY, ruta), sin la ruta
/// de origen de los renombrados y las copias.
pub(crate) fn entradas_status(salida: &str) -> Vec<(String, String)> {
    registros_status(salida)
        .into_iter()
        .map(|(xy, ruta, _)| (xy, ruta))
        .collect()
}

/// Nombre de la rama de una tarea (ADR F1-3): `<tipo>/<task-nnn>-<slug>`.
pub fn nombre_de_rama(id: &str, tipo: &str, slug: &str) -> String {
    format!("{tipo}/{}-{slug}", id.to_lowercase())
}

/// Ruta relativa al principal, con `/`, para la linea de contrato.
pub fn worktree_relativo(id: &str) -> String {
    format!("{CARPETA_WORKTREES}/{id}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tarea::id_valido;

    /// TASK-155 (4D-16): sin `origin`, `traer` da el principal sin hacer
    /// `fetch` (que fallaria); con un `origin` que no existe, el informe del
    /// `fetch` que fallo.
    #[test]
    fn traer_solo_hace_fetch_con_remoto() -> prueba::R<()> {
        let raiz = prueba::carpeta("git-traer")?;
        prueba::aislar(&raiz)?;
        prueba::sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "clon"])?;
        let clon = raiz.join("clon");
        let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
        let sin = traer(&git, &clon, "plan");
        let falta = raiz.join("no-existe.git");
        let url = falta.to_str().ok_or("ruta no UTF-8")?;
        prueba::sh(&raiz, &clon, &["remote", "add", "origin", url])?;
        let con = traer(&git, &clon, "plan");
        let principal = sin.map_err(|i| i.linea())?;
        assert!(principal.ends_with("clon"), "{principal:?}");
        let i = con
            .err()
            .ok_or("con un origin que no existe traer tenia que fallar")?;
        assert_eq!(i.comando, "fetch", "{}", i.linea());
        assert!(!i.resultado.es_exito(), "{}", i.linea());
        Ok(())
    }

    #[test]
    fn status_z_con_renombrado_y_espacios() {
        let s = " M a b.txt\0R  nuevo.txt\0viejo.txt\0C  copia.txt\0orig.txt\0?? d/\0";
        let e = entradas_status(s);
        assert_eq!(
            e,
            vec![
                (" M".to_owned(), "a b.txt".to_owned()),
                ("R ".to_owned(), "nuevo.txt".to_owned()),
                ("C ".to_owned(), "copia.txt".to_owned()),
                ("??".to_owned(), "d/".to_owned()),
            ]
        );
        let origenes: Vec<Option<String>> = registros_status(s).into_iter().map(|r| r.2).collect();
        assert_eq!(
            origenes,
            vec![
                None,
                Some("viejo.txt".to_owned()),
                Some("orig.txt".to_owned()),
                None
            ]
        );
    }

    #[test]
    fn ids_ramas_y_bases() {
        assert!(id_valido("TASK-007") && id_valido("TASK-1234"));
        assert!(!id_valido("TASK-7") && !id_valido("task-007") && !id_valido("TASK-00a"));
        // TASK-151 (4D-01): la misma regla que el `id:` de la tarea.
        assert!(id_valido("TASK-012a") && !id_valido("TASK-01ab") && !id_valido("TASK-012A"));
        assert_eq!(
            nombre_de_rama("TASK-007", "feature", "login"),
            "feature/task-007-login"
        );
        assert_eq!(en_origin("lote/noche"), "origin/lote/noche");
    }
}
