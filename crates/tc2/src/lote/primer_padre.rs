//! Nunca rojo ni ajeno en `lote/*` (ADR F1-16, decision 6, D3a): en cada
//! llamada y antes del PR final, el CLI recorre el primer padre de
//! `lote/<nombre>` desde el commit de `develop` del que salio. Cada commit
//! tiene que ser un merge con primer padre el anterior, el trailer `Tarea:`
//! de una tarea del lote (una sola vez), segundo padre el sha revisado que
//! el diario anoto para ella y el arbol que da `git merge-tree` de sus dos
//! padres. Lo demas para el lote (`lote-con-commits-ajenos`) y el PR final no
//! se abre.
//!
//! Reconciliacion (TASK-087c): un merge de una tarea del lote que el diario
//! no anoto (un corte entre `integrar-en-lote` y la escritura del diario)
//! vale si su segundo padre es la punta de la rama de la tarea en `origin`;
//! sale aparte para que se anote `integrada` con `motivo: reconciliada`. Que el motor de merge de la plataforma de el mismo arbol que
//! `git merge-tree` no esta verificado (F2-6): si no coincide, falla
//! cerrado.

use std::path::Path;

use super::diario::Diario;
use crate::contrato::{Informe, corto};
use crate::git::{Git, Subcomando, exigir};

/// Las integradas de [`integradas`]: todas, en orden, y las reconciliadas
/// (`(id, segundo padre)`, ausentes del diario).
pub type Integradas = (Vec<String>, Vec<(String, String)>);

/// Las tareas integradas en `punta` (la rama del lote en `origin`) desde
/// `d.desde`, en orden, y las reconciliadas: un merge de una tarea del lote,
/// no integrada antes y sin `integrada` en el diario, cuyo segundo padre es
/// `punta_de(id)` (la punta de su rama en `origin`, que solo se pide
/// entonces). `Ok(Err(sha))`: el primer commit que no es un merge del lote
/// con lo revisado. `Err`: git (o `punta_de`) fallo.
pub fn integradas(
    g: &Git,
    dir: &Path,
    op: &str,
    punta: &str,
    d: &Diario,
    punta_de: &dyn Fn(&str) -> Result<Option<String>, Informe>,
) -> Result<Result<Integradas, String>, Informe> {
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
    let mut reconciliadas: Vec<(String, String)> = Vec::new();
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
        let candidata = *primero == anterior
            && d.tareas.iter().any(|t| t == tarea)
            && !hechas.iter().any(|h| h == tarea);
        if !candidata {
            return ajeno();
        }
        let anotada = revisadas.iter().any(|(t, _)| *t == tarea);
        let reconciliada = !anotada && punta_de(tarea)?.as_deref() == Some(*segundo);
        if !reconciliada && !revisadas.contains(&(tarea, *segundo)) {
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
        if reconciliada {
            reconciliadas.push((tarea.to_owned(), (*segundo).to_owned()));
        }
        (*sha).clone_into(&mut anterior);
    }
    Ok(Ok((hechas, reconciliadas)))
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

    /// [`integradas`] con la punta en `origin` de cada tarea que da
    /// `puntas` (sin ella, `None`).
    fn integradas_con(
        r: &Path,
        d: &Diario,
        puntas: &[(&str, &str)],
    ) -> R<Result<Integradas, String>> {
        let g = Git::nuevo().con_entorno(prueba::entorno(r));
        let punta_de = |id: &str| {
            Ok(puntas
                .iter()
                .find(|(t, _)| *t == id)
                .map(|(_, sha)| (*sha).to_owned()))
        };
        integradas(&g, r, "lote", "lote/n", d, &punta_de).map_err(|i| i.linea().into())
    }

    /// Las integradas sin reconciliar ninguna (`punta_de` no se llama).
    fn integradas_de(r: &Path, d: &Diario) -> R<Result<Vec<String>, String>> {
        let g = Git::nuevo().con_entorno(prueba::entorno(r));
        let nunca = |id: &str| -> Result<Option<String>, Informe> {
            Err(Informe::nuevo("punta-de", crate::contrato::Resultado::Error).con("tarea", id))
        };
        let v = integradas(&g, r, "lote", "lote/n", d, &nunca).map_err(|i| i.linea())?;
        Ok(v.map(|(hechas, reconciliadas)| {
            assert!(reconciliadas.is_empty(), "{reconciliadas:?}");
            hechas
        }))
    }

    /// C3 de TASK-087c: un merge de TASK-002 que el diario no anoto (corte
    /// tras `integrar-en-lote`) con segundo padre la punta de su rama en
    /// `origin` se reconcilia; el de TASK-001, anotado, no pide su punta.
    #[test]
    fn merge_sin_diario_se_reconcilia() -> R<()> {
        let (raiz, desde, t1, t2) = repo("primer-padre-reconcilia")?;
        merge(&raiz, &t1, "TASK-001")?;
        merge(&raiz, &t2, "TASK-002")?;
        let d = diario(&desde, &[("TASK-001", &t1)]);
        assert_eq!(
            integradas_con(&raiz, &d, &[("TASK-002", &t2)])?,
            Ok((
                vec!["TASK-001".to_owned(), "TASK-002".to_owned()],
                vec![("TASK-002".to_owned(), t2.clone())]
            ))
        );
        Ok(())
    }

    /// C3 de TASK-087c: si la punta de la rama en `origin` no es el segundo
    /// padre (alguien empujo tras el merge, o no hay rama), el merge sin
    /// diario sigue siendo ajeno.
    #[test]
    fn segundo_padre_distinto_de_origin_sigue_ajeno() -> R<()> {
        let (raiz, desde, t1, _) = repo("primer-padre-reconcilia-ajeno")?;
        let m = merge(&raiz, &t1, "TASK-001")?;
        let d = diario(&desde, &[]);
        for puntas in [&[("TASK-001", desde.as_str())][..], &[]] {
            assert_eq!(
                integradas_con(&raiz, &d, puntas)?,
                Err(corto(&m).to_owned())
            );
        }
        Ok(())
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
