//! Nunca rojo ni ajeno en `lote/*` (ADR F1-16, decision 6, D3a): en cada
//! llamada y antes del PR final, el CLI recorre el primer padre de
//! `lote/<nombre>` desde el commit de `develop` del que salio. Cada commit
//! tiene que ser un merge con primer padre el anterior, el trailer `Tarea:`
//! de una tarea del lote (una sola vez), segundo padre el sha revisado que
//! el diario anoto para ella y el arbol que da `git merge-tree` de sus dos
//! padres. Lo demas para el lote (`lote-con-commits-ajenos`) y el PR final no
//! se abre. Que el motor de merge de la plataforma de el mismo arbol que
//! `git merge-tree` no esta verificado (F2-6): si no coincide, falla
//! cerrado.

use std::path::Path;

use super::diario::Diario;
use crate::contrato::{Informe, corto};
use crate::git::{Git, Subcomando, exigir};

/// Las tareas integradas en `punta` (la rama del lote en `origin`) desde
/// `d.desde`, en orden. `Ok(Err(sha))`: el primer commit que no es un merge
/// del lote con lo revisado. `Err`: git fallo.
pub fn integradas(
    g: &Git,
    dir: &Path,
    op: &str,
    punta: &str,
    d: &Diario,
) -> Result<Result<Vec<String>, String>, Informe> {
    let rango = format!("{}..{punta}", d.desde);
    let log = exigir(
        g,
        dir,
        op,
        Subcomando::Log,
        &[
            "--first-parent",
            "--reverse",
            "--format=%H%x1f%P%x1f%T%x1f%(trailers:key=Tarea,valueonly,separator=%x2C)%x1e",
            &rango,
            "--",
        ],
    )?;
    let revisadas = d.integradas();
    let mut anterior = d.desde.clone();
    let mut hechas: Vec<String> = Vec::new();
    for registro in log.split('\x1e').map(str::trim).filter(|r| !r.is_empty()) {
        let campos: Vec<&str> = registro.split('\x1f').collect();
        let [sha, padres, arbol, tarea] = campos.as_slice() else {
            return Ok(Err(registro.chars().take(12).collect()));
        };
        let padres: Vec<&str> = padres.split_whitespace().collect();
        let tarea = tarea.trim();
        let ajeno = || Ok(Err(corto(sha).to_owned()));
        let [primero, segundo] = padres.as_slice() else {
            return ajeno();
        };
        let del_lote = *primero == anterior
            && d.tareas.iter().any(|t| t == tarea)
            && !hechas.iter().any(|h| h == tarea)
            && revisadas.contains(&(tarea, *segundo));
        if !del_lote {
            return ajeno();
        }
        let esperado = exigir(
            g,
            dir,
            op,
            Subcomando::MergeTree,
            &["--write-tree", "--no-messages", primero, segundo],
        )?;
        if esperado.lines().next().map(str::trim) != Some(*arbol) {
            return ajeno();
        }
        hechas.push(tarea.to_owned());
        (*sha).clone_into(&mut anterior);
    }
    Ok(Ok(hechas))
}

#[cfg(test)]
mod tests {
    //! IMP-1 de la ronda 1 de TASK-086: cada guarda de procedencia con un
    //! caso que solo ella para, sobre un repo git real pequeno (sin remoto:
    //! la punta es una rama local).

    use super::*;
    use crate::git::prueba::{self, R, sh};
    use crate::lote::diario::{Evento, INTEGRADA, Lanzar};

    /// Repo con `develop` (un commit) y dos ramas de tarea que salen de el,
    /// cada una con su fichero: `(raiz, desde, sha de t1, sha de t2)`.
    fn repo(nombre: &str) -> R<(prueba::Carpeta, String, String, String)> {
        let raiz = prueba::carpeta(nombre)?;
        prueba::aislar(&raiz)?;
        let r: &Path = &raiz;
        sh(r, r, &["init", "-q", "-b", "develop"])?;
        std::fs::write(r.join("base.txt"), "base\n")?;
        sh(r, r, &["add", "."])?;
        sh(r, r, &["commit", "-q", "-m", "base"])?;
        let desde = sh(r, r, &["rev-parse", "HEAD"])?;
        let mut shas = Vec::new();
        for t in ["t1", "t2"] {
            sh(r, r, &["checkout", "-q", "-b", t, "develop"])?;
            std::fs::write(r.join(format!("{t}.txt")), "x\n")?;
            sh(r, r, &["add", "."])?;
            sh(r, r, &["commit", "-q", "-m", t])?;
            shas.push(sh(r, r, &["rev-parse", "HEAD"])?);
        }
        sh(r, r, &["checkout", "-q", "-b", "lote/n", "develop"])?;
        let t2 = shas.pop().ok_or("t2")?;
        let t1 = shas.pop().ok_or("t1")?;
        Ok((raiz, desde, t1, t2))
    }

    /// Merge `--no-ff` de `sha` en la rama actual con el trailer de `tarea`.
    fn merge(r: &Path, sha: &str, tarea: &str) -> R<String> {
        let m = format!("Integra {tarea}\n\nTarea: {tarea}");
        sh(r, r, &["merge", "-q", "--no-ff", "-m", &m, sha])?;
        sh(r, r, &["rev-parse", "HEAD"])
    }

    /// El diario de un lote de TASK-001 y TASK-002 desde `desde` con las
    /// integraciones `(tarea, sha)`.
    fn diario(desde: &str, integradas: &[(&str, &str)]) -> Diario {
        let tareas = ["TASK-001".to_owned(), "TASK-002".to_owned()];
        let mut d = Lanzar::nuevo("n", desde, &tareas, 0).diario;
        for (id, sha) in integradas {
            let mut e = Evento::nuevo(INTEGRADA, 0).de(id);
            e.sha = Some((*sha).to_owned());
            d.eventos.push(e);
        }
        d
    }

    fn integradas_de(r: &Path, d: &Diario) -> R<Result<Vec<String>, String>> {
        let g = Git::nuevo().con_entorno(prueba::entorno(r));
        integradas(&g, r, "lote", "lote/n", d).map_err(|i| i.linea().into())
    }

    /// El camino bueno: dos merges con su trailer y lo revisado.
    #[test]
    fn dos_merges_del_lote() -> R<()> {
        let (raiz, desde, t1, t2) = repo("primer-padre-ok")?;
        merge(&raiz, &t1, "TASK-001")?;
        merge(&raiz, &t2, "TASK-002")?;
        let d = diario(&desde, &[("TASK-001", &t1), ("TASK-002", &t2)]);
        assert_eq!(
            integradas_de(&raiz, &d)?,
            Ok(vec!["TASK-001".to_owned(), "TASK-002".to_owned()])
        );
        Ok(())
    }

    /// Segundo padre que no es el sha que el diario anoto para la tarea
    /// (un merge de una rama no revisada con trailer, padres y arbol
    /// correctos): ajeno.
    #[test]
    fn segundo_padre_no_revisado_es_ajeno() -> R<()> {
        let (raiz, desde, t1, _) = repo("primer-padre-segundo")?;
        let m = merge(&raiz, &t1, "TASK-001")?;
        let d = diario(&desde, &[("TASK-001", &desde)]);
        assert_eq!(integradas_de(&raiz, &d)?, Err(corto(&m).to_owned()));
        Ok(())
    }

    /// El mismo trailer dos veces, las dos con lo revisado: el segundo es
    /// ajeno (una tarea se integra una sola vez).
    #[test]
    fn trailer_repetido_es_ajeno() -> R<()> {
        let (raiz, desde, t1, t2) = repo("primer-padre-repetido")?;
        merge(&raiz, &t1, "TASK-001")?;
        let m = merge(&raiz, &t2, "TASK-001")?;
        let d = diario(&desde, &[("TASK-001", &t1), ("TASK-001", &t2)]);
        assert_eq!(integradas_de(&raiz, &d)?, Err(corto(&m).to_owned()));
        Ok(())
    }

    /// Un merge con trailer, padres y lo revisado, pero con un cambio de mas
    /// en su arbol (no el de `git merge-tree`): ajeno.
    #[test]
    fn arbol_distinto_del_merge_es_ajeno() -> R<()> {
        let (raiz, desde, t1, _) = repo("primer-padre-arbol")?;
        let r: &Path = &raiz;
        sh(r, r, &["merge", "-q", "--no-ff", "--no-commit", &t1])?;
        std::fs::write(r.join("colado.txt"), "x\n")?;
        sh(r, r, &["add", "colado.txt"])?;
        sh(r, r, &["commit", "-q", "-m", "Integra\n\nTarea: TASK-001"])?;
        let m = sh(r, r, &["rev-parse", "HEAD"])?;
        let d = diario(&desde, &[("TASK-001", &t1)]);
        assert_eq!(integradas_de(r, &d)?, Err(corto(&m).to_owned()));
        Ok(())
    }
}
