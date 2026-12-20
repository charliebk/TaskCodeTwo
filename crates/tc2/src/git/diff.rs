//! `diff-tarea`: resumen en una linea de lo que cambia la tarea frente a su
//! base (ADR F1-4). El diff completo, a peticion, es de `review` (F6-2).
//! [`ficheros_de_rama`]: los ficheros que toca una rama, para el aviso de
//! solape de `start` (F3-11). [`numstat`]: lineas por fichero, para
//! `diff-tarea` y el diluvio de `review` (TASK-176).

use std::collections::BTreeSet;
use std::path::Path;

use super::{Git, Paso, Subcomando, commit_de, exigir, rama_actual};
use crate::contrato::{Informe, Resultado, corto};
use crate::i18n::catalogo::git as txt;

/// Ficheros y lineas que cambian desde el `merge-base` con `base`, la base
/// de la tarea en `origin` ([`crate::tarea::base_de`]; incluye lo no
/// guardado del worktree, no los ficheros sin seguimiento).
pub fn diff_tarea(git: &Git, dir: &Path, base: &str) -> Informe {
    diff_paso(git, dir, base).unwrap_or_else(|i| i)
}

/// Los ficheros que cambia `rama` desde su `merge-base` con `base` (F3-11):
/// un solo `git diff --name-only -z --no-renames <base>...<rama> --`, sin
/// red. Con `--no-renames` un renombrado da los dos nombres (el viejo y el
/// nuevo), como S08 de F1-15; con `-z` y `core.quotepath=false`, las rutas
/// tal cual, sin comillas. Un `diff` que falla (sin `merge-base`, la base o
/// la rama no existen) es el `Err`.
pub fn ficheros_de_rama(
    git: &Git,
    dir: &Path,
    op: &str,
    base: &str,
    rama: &str,
) -> Paso<BTreeSet<String>> {
    nombres_del_diff(git, dir, op, &[&format!("{base}...{rama}")])
}

/// Los ficheros que cambian de `desde` a `hasta` (dos puntos, sin
/// `merge-base`: `desde` puede ser un arbol, como el que da
/// `hallazgos desde`), con las mismas reglas que [`ficheros_de_rama`]
/// (TASK-232: la ronda local).
pub fn ficheros_entre(
    git: &Git,
    dir: &Path,
    op: &str,
    desde: &str,
    hasta: &str,
) -> Paso<BTreeSet<String>> {
    nombres_del_diff(git, dir, op, &[desde, hasta])
}

/// `git diff --name-only -z --no-renames <rango> --`: la regla unica de los
/// nombres de [`ficheros_de_rama`] y [`ficheros_entre`].
fn nombres_del_diff(git: &Git, dir: &Path, op: &str, rango: &[&str]) -> Paso<BTreeSet<String>> {
    let mut args = vec!["--name-only", "-z", "--no-renames"];
    args.extend_from_slice(rango);
    args.push("--");
    let s = exigir(git, dir, op, Subcomando::Diff, &args)?;
    Ok(s.split('\0')
        .filter(|r| !r.is_empty())
        .map(str::to_owned)
        .collect())
}

/// `git diff --numstat -z <desde...>`: `(ruta, anadidas, borradas)` por
/// fichero. Un binario cuenta 0 y 0; en un renombrado (sin `--no-renames`),
/// la ruta nueva. Lo usan `diff-tarea` y el diluvio de `review` (TASK-176).
pub fn numstat(git: &Git, dir: &Path, op: &str, desde: &[&str]) -> Paso<Vec<(String, u64, u64)>> {
    let mut args = vec!["--numstat", "-z"];
    args.extend_from_slice(desde);
    let s = exigir(git, dir, op, Subcomando::Diff, &args)?;
    let mut v = Vec::new();
    // Con -z: `<mas>\t<menos>\t<ruta>\0`; en binarios, `-\t-\t`; en un
    // renombrado la ruta va vacia y siguen dos campos con las rutas.
    let mut campos = s.split('\0');
    while let Some(c) = campos.next() {
        if c.is_empty() {
            continue;
        }
        let mut partes = c.splitn(3, '\t');
        let (a, b, ruta) = (partes.next(), partes.next(), partes.next());
        let ruta = match ruta {
            Some("") => {
                campos.next();
                campos.next().unwrap_or_default()
            }
            r => r.unwrap_or_default(),
        };
        let n = |x: Option<&str>| x.and_then(|x| x.parse().ok()).unwrap_or(0);
        v.push((ruta.to_owned(), n(a), n(b)));
    }
    Ok(v)
}

/// El `merge-base` de `HEAD` (o de `hasta`) con `base` y el diff sin
/// contexto desde el hasta el worktree, o hasta el commit `hasta` sin
/// checkout (`-U0`, sin renombrados: un fichero movido sale entero nuevo),
/// para los candidatos 4D de `tc2 hallazgos candidatos` (TASK-170c; el
/// `hasta` es el head del PR en el revisor IA de CI, TASK-178).
pub(crate) fn texto_de_rama(
    git: &Git,
    dir: &Path,
    op: &str,
    base: &str,
    hasta: Option<&str>,
) -> Paso<(String, String)> {
    let cabeza = hasta.unwrap_or("HEAD");
    let desde = exigir(git, dir, op, Subcomando::MergeBase, &[cabeza, base])?;
    let desde = desde.trim().to_owned();
    // Prefijos fijos: con `diff.mnemonicPrefix` o `diff.noprefix` la ruta
    // saldria como `w/...` o sin quitar (IMP-2 de la ronda 1).
    let mut args = vec![
        "-U0",
        "--no-color",
        "--no-ext-diff",
        "--no-renames",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        &desde,
    ];
    args.extend(hasta);
    let diff = exigir(git, dir, op, Subcomando::Diff, &args)?;
    Ok((desde, diff))
}

/// Los ficheros de `desde` que ya no estan en el worktree (o en el commit
/// `hasta`): las rutas viejas de lo movido o borrado, para no tomar un
/// fichero movido por copia de su ruta vieja (TASK-179; sin la deteccion de
/// renombrados de git, que empareja mal con copias exactas o con lo muy
/// reescrito).
pub(crate) fn borrados(
    git: &Git,
    dir: &Path,
    op: &str,
    desde: &str,
    hasta: Option<&str>,
) -> Paso<BTreeSet<String>> {
    let mut args = vec![
        "--name-only",
        "-z",
        "--no-renames",
        "--diff-filter=D",
        "--no-color",
        "--no-ext-diff",
        desde,
    ];
    args.extend(hasta);
    let s = exigir(git, dir, op, Subcomando::Diff, &args)?;
    Ok(s.split('\0')
        .filter(|r| !r.is_empty())
        .map(str::to_owned)
        .collect())
}

fn diff_paso(git: &Git, dir: &Path, base: &str) -> Paso<Informe> {
    const OP: &str = "diff-tarea";
    if rama_actual(git, dir, OP)?.is_none() {
        return Ok(Informe::nuevo(OP, Resultado::Rechazada)
            .con("motivo", "sin-rama")
            .diagnostico(&txt::LANZALO_EN_EL_WORKTREE));
    }
    if commit_de(git, dir, OP, base)?.is_none() {
        return Ok(Informe::nuevo(OP, Resultado::Rechazada)
            .con("base", base)
            .con("motivo", "base-no-existe"));
    }
    let desde = exigir(git, dir, OP, Subcomando::MergeBase, &["HEAD", base])?;
    let desde = desde.trim();
    let filas = numstat(git, dir, OP, &[desde])?;
    let ficheros = filas.len();
    let mas: u64 = filas.iter().map(|f| f.1).sum();
    let menos: u64 = filas.iter().map(|f| f.2).sum();
    Ok(Informe::nuevo(OP, Resultado::Ok)
        .con("base", base)
        .con("desde", corto(desde))
        .con("ficheros", ficheros.to_string())
        .con("mas", mas.to_string())
        .con("menos", menos.to_string()))
}
