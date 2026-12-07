//! `diff-tarea`: resumen en una linea de lo que cambia la tarea frente a su
//! base (ADR F1-4). El diff completo, a peticion, es de `review` (F6-2).
//! [`ficheros_de_rama`]: los ficheros que toca una rama, para el aviso de
//! solape de `start` (F3-11).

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
    let rango = format!("{base}...{rama}");
    let s = exigir(
        git,
        dir,
        op,
        Subcomando::Diff,
        &["--name-only", "-z", "--no-renames", &rango, "--"],
    )?;
    Ok(s.split('\0')
        .filter(|r| !r.is_empty())
        .map(str::to_owned)
        .collect())
}

/// El `merge-base` de `HEAD` con `base` y el diff sin contexto desde el
/// hasta el worktree (`-U0`, sin renombrados: un fichero movido sale entero
/// nuevo), para los candidatos 4D de `tc2 hallazgos candidatos` (TASK-170c).
pub(crate) fn texto_de_rama(git: &Git, dir: &Path, op: &str, base: &str) -> Paso<(String, String)> {
    let desde = exigir(git, dir, op, Subcomando::MergeBase, &["HEAD", base])?;
    let desde = desde.trim().to_owned();
    let diff = exigir(
        git,
        dir,
        op,
        Subcomando::Diff,
        // Prefijos fijos: con `diff.mnemonicPrefix` o `diff.noprefix` la
        // ruta saldria como `w/...` o sin quitar (IMP-2 de la ronda 1).
        &[
            "-U0",
            "--no-color",
            "--no-ext-diff",
            "--no-renames",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            &desde,
        ],
    )?;
    Ok((desde, diff))
}

/// Los renombrados `(vieja, nueva)` desde `desde` hasta el worktree, con la
/// deteccion de renombrados de git (`-M`), para no tomar un fichero movido
/// por copia de su ruta vieja (TASK-170c).
pub(crate) fn renombres(
    git: &Git,
    dir: &Path,
    op: &str,
    desde: &str,
) -> Paso<BTreeSet<(String, String)>> {
    let s = exigir(
        git,
        dir,
        op,
        Subcomando::Diff,
        &[
            "--name-status",
            "-z",
            "-M",
            "--no-color",
            "--no-ext-diff",
            desde,
        ],
    )?;
    // Con -z: `<estado>\0<ruta>\0`, y en un renombrado `R<n>\0<vieja>\0<nueva>\0`.
    let mut v = BTreeSet::new();
    let mut campos = s.split('\0');
    while let Some(estado) = campos.next() {
        if estado.starts_with('R') {
            if let (Some(a), Some(b)) = (campos.next(), campos.next()) {
                v.insert((a.to_owned(), b.to_owned()));
            }
        } else if estado.starts_with('C') {
            campos.next();
            campos.next();
        } else if !estado.is_empty() {
            campos.next();
        }
    }
    Ok(v)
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
    let numstat = exigir(git, dir, OP, Subcomando::Diff, &["--numstat", "-z", desde])?;
    let (mut ficheros, mut mas, mut menos) = (0usize, 0u64, 0u64);
    // Con -z: `<mas>\t<menos>\t<ruta>\0`; en binarios, `-\t-\t`; en un
    // renombrado la ruta va vacia y siguen dos campos con las rutas.
    let mut campos = numstat.split('\0');
    while let Some(c) = campos.next() {
        if c.is_empty() {
            continue;
        }
        let mut partes = c.splitn(3, '\t');
        let (a, b, ruta) = (partes.next(), partes.next(), partes.next());
        if ruta == Some("") {
            campos.next();
            campos.next();
        }
        ficheros += 1;
        mas += a.and_then(|x| x.parse().ok()).unwrap_or(0);
        menos += b.and_then(|x| x.parse().ok()).unwrap_or(0);
    }
    Ok(Informe::nuevo(OP, Resultado::Ok)
        .con("base", base)
        .con("desde", corto(desde))
        .con("ficheros", ficheros.to_string())
        .con("mas", mas.to_string())
        .con("menos", menos.to_string()))
}
