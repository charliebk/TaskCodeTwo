//! `notas-release`: una linea por PR integrado en una release (F7-3), con el
//! filtro de la divergencia 1 del ADR F1-3.

use std::path::Path;

use super::{Git, Paso, Subcomando, commit_de, es_ancestro, exigir};
use crate::contrato::{Informe, Resultado};

/// Las notas de una release: una linea por merge del primer padre en
/// `desde..hasta` (o en toda la historia de `hasta` sin `desde`), del mas
/// nuevo al mas viejo, con el formato de [`linea_de_merge`]. Se omiten los
/// merges cuyo segundo padre ya esta contenido en `desde` (ADR F1-3,
/// divergencia 1): la vuelta a `develop` de un hotfix ya publicado.
pub fn notas_release(
    git: &Git,
    dir: &Path,
    op: &str,
    desde: Option<&str>,
    hasta: &str,
) -> Paso<Vec<String>> {
    let valido = |r: &str| !r.is_empty() && !r.starts_with('-') && !r.contains("..");
    if !valido(hasta) || desde.is_some_and(|d| !valido(d)) {
        return Err(Informe::nuevo(op, Resultado::Uso).con("motivo", "argumento-invalido"));
    }
    let rango = desde.map_or_else(|| hasta.to_owned(), |d| format!("{d}..{hasta}"));
    let mut notas = Vec::new();
    for m in merges_del_primer_padre(git, dir, op, &rango)? {
        if let (Some(d), Some(s)) = (desde, m.segundo.as_deref())
            && es_ancestro(git, dir, op, s, d)?
        {
            continue;
        }
        notas.push(linea_de_merge(&m.mensaje));
    }
    Ok(notas)
}

/// El merge del primer padre de `en` (p. ej. `origin/main`) cuyo segundo
/// padre es exactamente el commit de `padre` (p. ej. el `sha` de un PR
/// mergeado u `origin/develop`), del mas nuevo al mas viejo, o `None` si no
/// hay ninguno (o `padre` no existe). Nunca la punta a ciegas: es el commit
/// que pone el tag de una release (F7-3).
pub fn merge_con_segundo_padre(
    git: &Git,
    dir: &Path,
    op: &str,
    en: &str,
    padre: &str,
) -> Paso<Option<String>> {
    let Some(padre) = commit_de(git, dir, op, padre)? else {
        return Ok(None);
    };
    Ok(merges_del_primer_padre(git, dir, op, en)?
        .into_iter()
        .find(|m| m.segundo.as_deref() == Some(padre.as_str()))
        .map(|m| m.commit))
}

/// Si `commit` es uno de los merges del primer padre de `en` (p. ej.
/// `origin/main`): el unico sitio valido del tag de una release. Un commit
/// que solo es ancestro de `en` (p. ej. la punta de `develop`, que entro por
/// el segundo padre del merge) no lo es. `false` si `commit` no existe.
pub fn es_merge_del_primer_padre(
    git: &Git,
    dir: &Path,
    op: &str,
    en: &str,
    commit: &str,
) -> Paso<bool> {
    let Some(commit) = commit_de(git, dir, op, commit)? else {
        return Ok(false);
    };
    Ok(merges_del_primer_padre(git, dir, op, en)?
        .iter()
        .any(|m| m.commit == commit))
}

/// Un merge del primer padre: su commit, su segundo padre y su mensaje.
struct Merge {
    commit: String,
    segundo: Option<String>,
    mensaje: String,
}

/// Los merges del primer padre de `rango`, del mas nuevo al mas viejo: el
/// unico parser del `log --first-parent --merges` de las notas y del merge
/// de una release.
fn merges_del_primer_padre(git: &Git, dir: &Path, op: &str, rango: &str) -> Paso<Vec<Merge>> {
    let log = exigir(
        git,
        dir,
        op,
        Subcomando::Log,
        &[
            "--first-parent",
            "--merges",
            "--format=%H%x1f%P%x1f%B%x1e",
            rango,
            "--",
        ],
    )?;
    Ok(log
        .split('\x1e')
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .map(|registro| {
            let mut campos = registro.splitn(3, '\x1f');
            let commit = campos.next().unwrap_or_default().to_owned();
            let segundo = campos
                .next()
                .and_then(|p| p.split_whitespace().nth(1))
                .map(str::to_owned);
            let mensaje = campos.next().unwrap_or_default().to_owned();
            Merge {
                commit,
                segundo,
                mensaje,
            }
        })
        .collect())
}

/// La linea de notas de un mensaje de merge:
/// - GitHub (`Merge pull request #N from <rama>` y el titulo en el cuerpo):
///   `<titulo> (#N)`, o la rama si no hay cuerpo.
/// - GitLab (`Merge branch 'x' into 'y'`, el titulo y `See merge request
///   grupo/p!N`): `<titulo> (!N)`.
/// - TaskCode 0.16 (`merge(<tipo>): <rama> -> <base>`): la rama.
/// - Cualquier otro: el asunto tal cual.
pub(crate) fn linea_de_merge(mensaje: &str) -> String {
    let mut lineas = mensaje.lines().map(str::trim);
    let asunto = lineas.next().unwrap_or_default();
    let cuerpo: Vec<&str> = lineas.filter(|l| !l.is_empty()).collect();
    let numero = |n: &str| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
    if let Some((n, rama)) = asunto
        .strip_prefix("Merge pull request #")
        .and_then(|r| r.split_once(" from "))
        && numero(n)
    {
        let titulo = cuerpo.first().copied().unwrap_or(rama);
        return format!("{titulo} (#{n})");
    }
    const MR: &str = "See merge request ";
    if asunto.starts_with("Merge branch '")
        && let Some(n) = cuerpo
            .iter()
            .find_map(|l| l.strip_prefix(MR))
            .and_then(|r| r.rsplit_once('!'))
            .map(|(_, n)| n)
            .filter(|n| numero(n))
        && let Some(titulo) = cuerpo.iter().find(|l| !l.starts_with(MR))
    {
        return format!("{titulo} (!{n})");
    }
    if let Some((rama, _)) = asunto
        .strip_prefix("merge(")
        .and_then(|r| r.split_once("): "))
        .and_then(|(_, r)| r.rsplit_once(" -> "))
    {
        return rama.to_owned();
    }
    asunto.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::prueba;

    /// T4: el formato reconoce GitHub (`#N`), GitLab (`!N`) y el merge de la
    /// 0.16, y lo demas cae al asunto.
    #[test]
    fn linea_de_merge_de_cada_plataforma_y_respaldo() {
        assert_eq!(
            linea_de_merge("Merge pull request #12 from o/feature/a\n\nTASK-001 login\n"),
            "TASK-001 login (#12)"
        );
        assert_eq!(
            linea_de_merge("Merge pull request #7 from o/feature/a"),
            "o/feature/a (#7)"
        );
        assert_eq!(
            linea_de_merge(
                "Merge branch 'feature/b' into 'develop'\n\nTASK-002 informes\n\nSee merge request grupo/p!34"
            ),
            "TASK-002 informes (!34)"
        );
        assert_eq!(
            linea_de_merge("merge(feature): feature/task-055-resultado -> develop"),
            "feature/task-055-resultado"
        );
        // Sin numero valido o sin la linea del merge request: el asunto.
        assert_eq!(
            linea_de_merge("Merge pull request #x from o/a\n\nTitulo"),
            "Merge pull request #x from o/a"
        );
        assert_eq!(
            linea_de_merge("Merge branch 'a' into 'b'\n\nTitulo"),
            "Merge branch 'a' into 'b'"
        );
        assert_eq!(linea_de_merge("Arreglo a mano\n\ncuerpo"), "Arreglo a mano");
    }

    /// Merge `--no-ff` de `rama` en la rama actual con `mensaje`.
    fn mergear(raiz: &Path, dir: &Path, rama: &str, mensaje: &str) -> prueba::R<()> {
        prueba::sh(raiz, dir, &["merge", "-q", "--no-ff", "-m", mensaje, rama])?;
        Ok(())
    }

    /// Commit en una rama nueva `rama` desde `base` que escribe `fichero`.
    fn rama_con_commit(
        raiz: &Path,
        dir: &Path,
        (rama, base): (&str, &str),
        fichero: &str,
    ) -> prueba::R<()> {
        prueba::sh(raiz, dir, &["checkout", "-q", "-b", rama, base])?;
        std::fs::write(dir.join(fichero), rama)?;
        prueba::sh(raiz, dir, &["add", fichero])?;
        prueba::sh(raiz, dir, &["commit", "-q", "-m", rama])?;
        Ok(())
    }

    /// T3: la historia del PoC 3 de F1-3 (release v0.1.0, TASK-010 en
    /// `develop`, hotfix v0.1.1 con su vuelta a `develop` y release v0.2.0).
    /// Las notas de v0.2.0 omiten la vuelta del hotfix, ya publicada en
    /// v0.1.1, y no repiten lo de v0.1.0; sin `desde`, todos los merges.
    #[test]
    fn notas_de_v0_2_0_omiten_la_vuelta_del_hotfix() -> prueba::R<()> {
        let raiz = prueba::carpeta("git-notas")?;
        prueba::aislar(&raiz)?;
        prueba::sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "repo"])?;
        let r = raiz.join("repo");
        let sh = |args: &[&str]| prueba::sh(&raiz, &r, args);
        sh(&["commit", "-q", "--allow-empty", "-m", "inicial"])?;
        sh(&["branch", "main"])?;
        rama_con_commit(&raiz, &r, ("feature/a", "develop"), "a.txt")?;
        sh(&["checkout", "-q", "develop"])?;
        mergear(
            &raiz,
            &r,
            "feature/a",
            "Merge pull request #1 from o/feature/a\n\nTASK-008 alta",
        )?;
        sh(&["checkout", "-q", "main"])?;
        mergear(
            &raiz,
            &r,
            "develop",
            "Merge pull request #2 from o/develop\n\nRelease v0.1.0",
        )?;
        sh(&["tag", "-a", "-m", "v0.1.0", "v0.1.0"])?;
        rama_con_commit(&raiz, &r, ("feature/b", "develop"), "informes.txt")?;
        sh(&["checkout", "-q", "develop"])?;
        mergear(
            &raiz,
            &r,
            "feature/b",
            "Merge pull request #4 from o/feature/b\n\nTASK-010 informes",
        )?;
        rama_con_commit(&raiz, &r, ("hotfix/c", "v0.1.0"), "c.txt")?;
        sh(&["checkout", "-q", "main"])?;
        mergear(
            &raiz,
            &r,
            "hotfix/c",
            "Merge pull request #5 from o/hotfix/c\n\nTASK-009 hotfix",
        )?;
        sh(&["tag", "-a", "-m", "v0.1.1", "v0.1.1"])?;
        sh(&["checkout", "-q", "develop"])?;
        mergear(
            &raiz,
            &r,
            "hotfix/c",
            "Merge pull request #6 from o/hotfix/c\n\nTASK-009 vuelta",
        )?;
        let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
        let notas =
            notas_release(&git, &r, "release", Some("v0.1.1"), "develop").map_err(|i| i.linea())?;
        assert_eq!(notas, vec!["TASK-010 informes (#4)".to_owned()]);
        let todas = notas_release(&git, &r, "release", None, "develop").map_err(|i| i.linea())?;
        assert_eq!(
            todas,
            vec![
                "TASK-009 vuelta (#6)".to_owned(),
                "TASK-010 informes (#4)".to_owned(),
                "TASK-008 alta (#1)".to_owned(),
            ]
        );
        Ok(())
    }
}
