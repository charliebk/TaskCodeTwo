//! `tc2 actualizar --plan <hash>` (F9-2, TASK-187b; ADR F1-12 punto 4):
//! aplica solo el plan que la persona simulo. En esta parte solo valida, sin
//! escribir nada; la escritura (marcador, historia, switch y montaje) llega
//! en las partes c, d y e de TASK-187, que leeran el marcador antes de
//! [`validar`] sin cambiar su firma.

use super::{Accion, NOMBRE, Plan};
use crate::contrato::{Informe, Resultado};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;

/// Por que no se aplica `plan` con el hash `esperado`, en este orden:
/// `plan-distinto` (el plan recalculado ya no es el simulado: las
/// precondiciones y los huecos estan dentro de el, asi que hay que volver a
/// simular), `precondicion` y `hueco-bloqueante`. Todos `Rechazada` (3),
/// con el hash recalculado en `plan` (ADR F1-12 punto 8, decision de
/// Carlos en TASK-064b). `Ok` si nada lo impide.
pub(super) fn validar(plan: &Plan, esperado: &str) -> Result<(), Informe> {
    let hash = plan.hash();
    let rechazo = |motivo: &str| {
        Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", motivo)
            .con("plan", hash.clone())
    };
    if hash != esperado {
        return Err(rechazo("plan-distinto")
            .con("esperado", esperado)
            .diagnostico(Mensaje::nuevo(&txt::PLAN_DISTINTO).con("esperado", esperado)));
    }
    if plan.precondiciones > 0 {
        let n = plan.precondiciones.to_string();
        return Err(rechazo("precondicion")
            .con("precondiciones", n.clone())
            .diagnostico(Mensaje::nuevo(&txt::PRECONDICIONES).con("n", n)));
    }
    let huecos = plan
        .hecho_a_mano
        .as_ref()
        .map_or(0, |t| t.huecos_bloqueantes);
    if huecos > 0 {
        let n = huecos.to_string();
        return Err(rechazo("hueco-bloqueante")
            .con("huecos-bloqueantes", n.clone())
            .diagnostico(Mensaje::nuevo(&txt::HUECOS_BLOQUEANTES).con("n", n)));
    }
    Ok(())
}

/// Las acciones que explican un rechazo de [`validar`]: las precondiciones
/// o los huecos que bloquean; ninguna con `plan-distinto`.
pub(super) fn causas<'a>(plan: &'a Plan, rechazo: &Informe) -> Vec<&'a Accion> {
    let es_causa = |a: &&Accion| match rechazo.valor("motivo") {
        Some("precondicion") => a.clase == "precondicion",
        Some("hueco-bloqueante") => a.decision == "hueco-bloqueante",
        _ => false,
    };
    plan.acciones.iter().filter(es_causa).collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::migrar::adopcion::Totales;

    fn plan(acciones: Vec<Accion>) -> Plan {
        Plan {
            acciones,
            ..Plan::default()
        }
    }

    /// El hash va antes que las precondiciones y estas antes que los
    /// huecos; con todo en orden, `Ok`.
    #[test]
    fn orden_de_los_rechazos() {
        let mut p = plan(vec![
            Accion::nueva("tareas/02-en-curso/TASK-001", "precondicion", "bloquea")
                .con("motivo", "tarea-a-medias"),
            Accion::nueva("CLAUDE.md#x", "hecho-a-mano", "hueco-bloqueante"),
        ]);
        p.precondiciones = 1;
        p.hecho_a_mano = Some(Totales {
            huecos_bloqueantes: 1,
            ..Totales::default()
        });
        let h = p.hash();
        let e = validar(&p, &"0".repeat(64)).unwrap_err();
        assert_eq!(e.resultado, Resultado::Rechazada);
        assert_eq!(e.valor("motivo"), Some("plan-distinto"));
        assert_eq!(e.valor("plan"), Some(h.as_str()));
        assert!(causas(&p, &e).is_empty());

        let e = validar(&p, &h).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("precondicion"));
        assert_eq!(e.valor("precondiciones"), Some("1"));
        let c = causas(&p, &e);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].clase, "precondicion");

        p.precondiciones = 0;
        let e = validar(&p, &h).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("hueco-bloqueante"));
        assert_eq!(causas(&p, &e)[0].decision, "hueco-bloqueante");

        p.hecho_a_mano = None;
        assert!(validar(&p, &h).is_ok());
    }
}
