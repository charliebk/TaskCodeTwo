//! `tc2 actualizar --deshacer` (TASK-200, parte c de TASK-064c): tras el
//! merge del PR de la migracion, su revert por otro PR y la rama de estado
//! congelada, sin forzar ni borrar nada (F1-5).
//!
//! La orden va en dos fases y ninguna ref se escribe antes de acabar la
//! primera. Esta parte (TASK-200a) solo tiene la primera, la de lectura:
//! abre el clon con el cerrojo ([`super::abrir_clon`]), exige un marcador
//! con `completa: true` (si no, `rechazada motivo=sin-migracion`) y
//! localiza el merge de `actualizar/formato-2` en la rama base
//! ([`localizar_merge`]; si no esta, `rechazada motivo=sin-merge`). No pasa
//! por `preparar_aplicacion`: con una migracion terminada reintentaria el
//! push y con una a medias la desharia. Nada escribe refs ni toca el arbol.
//!
//! Con todo valido sale, de momento, `rechazada motivo=sin-implementar`
//! con el merge localizado: es transitorio y lo quita TASK-200b, que anade
//! la segunda fase (revert, congelacion, publicacion y desmontaje).

use std::path::Path;

use super::marcador::{self, Marcador};
use super::{NOMBRE, abrir_clon};
use crate::contrato::{Informe, Resultado};
use crate::git::{self, Git, Subcomando};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;

/// La orden `actualizar --deshacer` en `dir`: el informe que sale.
pub(super) fn orden(g: &Git, dir: &Path) -> Informe {
    match leer(g, dir) {
        // Transitorio (TASK-200a): TASK-200b sigue aqui con la fase de refs.
        Ok((m, merge)) => Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "sin-implementar")
            .con("merge", merge.as_str())
            .diagnostico(
                Mensaje::nuevo(&txt::DESHACER_SIN_IMPLEMENTAR)
                    .con("merge", merge)
                    .con("rama", m.rama),
            ),
        Err(i) => i,
    }
}

/// La fase de lectura: el marcador de una migracion terminada y el merge
/// de su `actualizar/formato-2` en la rama base. El cerrojo del clon se
/// tiene hasta el final.
fn leer(g: &Git, dir: &Path) -> Result<(Marcador, String), Informe> {
    let (principal, comun, _cerrojo) = abrir_clon(g, dir)?;
    let sin_migracion = || {
        Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "sin-migracion")
            .diagnostico(
                Mensaje::nuevo(&txt::SIN_MIGRACION)
                    .con("ruta", marcador::ruta(&comun).display().to_string()),
            )
    };
    // Sin la punta de `actualizar/formato-2` no hay merge que buscar: un
    // marcador `completa` siempre la tiene (TASK-199).
    let m = match marcador::leer(&comun)? {
        Some(m) if m.completa && m.formato2.is_some() => m,
        _ => return Err(sin_migracion()),
    };
    let merge = localizar_merge(g, &principal, &m)?;
    Ok((m, merge))
}

/// El merge de la migracion de `m`: en `git log --first-parent --merges`
/// de `origin/<m.rama>` y despues de la `<m.rama>` local, acotado con
/// `^<m.sha>`, el primero cuyo segundo padre es `m.formato2`. `tc2` no hace
/// `fetch` (decision 2 de TASK-200). Sin el (aun sin merge, `origin`
/// desactualizado, squash o rebase): `rechazada motivo=sin-merge`.
fn localizar_merge(g: &Git, principal: &Path, m: &Marcador) -> Result<String, Informe> {
    let formato2 = m.formato2.as_deref().unwrap_or_default();
    // `^<m.sha>` solo acota el coste del recorrido: el merge de la
    // migracion es posterior a `m.sha`, asi que no cambia el resultado.
    let acotado = format!("^{}", m.sha);
    for punta in [
        format!("refs/remotes/origin/{}", m.rama),
        format!("refs/heads/{}", m.rama),
    ] {
        if git::commit_de(g, principal, NOMBRE, &punta)?.is_none() {
            continue;
        }
        let log = git::exigir(
            g,
            principal,
            NOMBRE,
            Subcomando::Log,
            &[
                "--first-parent",
                "--merges",
                "--format=%H %P",
                &punta,
                &acotado,
                "--",
            ],
        )?;
        let merge = log.lines().find_map(|l| {
            let mut campos = l.split_whitespace();
            let sha = campos.next()?;
            let _primero = campos.next()?;
            (campos.next()? == formato2).then(|| sha.to_owned())
        });
        if let Some(merge) = merge {
            return Ok(merge);
        }
    }
    Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "sin-merge")
        .con("rama", m.rama.as_str())
        .diagnostico(
            Mensaje::nuevo(&txt::SIN_MERGE)
                .con("rama", m.rama.as_str())
                .con("formato2", formato2),
        ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::git::prueba::sh;
    use crate::migrar::historia::tests::repo_016;

    /// C2 de TASK-200a: sin marcador, con uno que no dice `completa` o con
    /// uno `completa` sin la punta de `actualizar/formato-2`,
    /// `rechazada motivo=sin-migracion`, y refs, `status`, worktrees y
    /// marcador quedan como estaban (un marcador a medias no se deshace,
    /// como haria `--plan`).
    #[test]
    fn sin_marcador_completo_no_toca_nada() {
        let (d, g) = repo_016("deshacer-sin-marcador");
        let r = d.join("repo");
        let comun = r.join(".git");
        let base = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
        let foto = || {
            [
                sh(&d, &r, &["for-each-ref"]).unwrap(),
                sh(&d, &r, &["status", "--porcelain"]).unwrap(),
                sh(&d, &r, &["worktree", "list", "--porcelain"]).unwrap(),
            ]
        };
        let antes = foto();
        let motivo = |i: &Informe| {
            assert_eq!(i.resultado, Resultado::Rechazada, "{i:?}");
            i.valor("motivo").map(str::to_owned)
        };
        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
        assert_eq!(foto(), antes);
        assert_eq!(marcador::leer(&comun).unwrap(), None);

        // Una migracion a medias (sin `completa` y sin SHA): `--plan` la
        // desharia; `--deshacer` no la toca.
        let mut m = Marcador {
            version: marcador::VERSION,
            plan: "a".repeat(64),
            rama: "develop".into(),
            sha: base,
            exclude_tareas: true,
            formato2: None,
            estado: None,
            completa: false,
        };
        m.escribir(&comun).unwrap();
        let texto = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
        assert_eq!(foto(), antes);
        assert_eq!(
            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
            texto
        );

        // `completa` pero sin la punta de `actualizar/formato-2`, igual.
        m.completa = true;
        m.escribir(&comun).unwrap();
        let texto = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
        assert_eq!(foto(), antes);
        assert_eq!(
            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
            texto
        );

        // Con los SHA pero sin `completa`, igual.
        m.completa = false;
        m.formato2 = Some(m.sha.clone());
        m.estado = Some(m.sha.clone());
        m.escribir(&comun).unwrap();
        let texto = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
        assert_eq!(foto(), antes);
        assert_eq!(
            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
            texto
        );
    }
}
