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
