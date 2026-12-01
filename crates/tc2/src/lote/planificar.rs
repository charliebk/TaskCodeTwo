//! Que tareas entran en un lote y en que orden (ADR F1-16, decision 1,
//! `planificar`): pura, sin E/S. Lo que no entra se dice con su motivo y el
//! resto sigue; lo que no entra arrastra a sus dependientes del lote.

use std::collections::{BTreeMap, BTreeSet};

use crate::carril::{self, Carril};
use crate::config::Config;
use crate::grafo::{self, Fase, Hitos, Nodo};
use crate::tarea::{EN_DISENO, PLANIFICADA, TERMINADA, Tarea};

/// El orden del lote y lo que no entra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// Las tareas que entran, en el orden en que se hacen.
    pub orden: Vec<String>,
    /// `(id, motivo)` de las que no entran (tabla de paradas de F1-16).
    pub fuera: Vec<(String, &'static str)>,
}

/// Por que no entra `t` en el lote de la rama `rama_lote` (o `None` si
/// entra por si misma; las dependencias se miran despues). `externas` es el
/// estado de las dependencias que no estan en el lote (`None`: no existe).
fn motivo(
    t: &Tarea,
    rama_lote: &str,
    pedidas: &BTreeSet<&str>,
    externas: &BTreeMap<String, Option<String>>,
    config: &Config,
) -> Option<&'static str> {
    if !crate::tarea::ABIERTOS.contains(&t.estado.as_str()) {
        return Some("cerrada");
    }
    match t.base.as_deref() {
        Some(b) if b != rama_lote => return Some("de-otro-lote"),
        // Sin `base:` y ya empezada: su rama salio de otra base.
        None if ![PLANIFICADA, EN_DISENO].contains(&t.estado.as_str()) => {
            return Some("empezada-fuera");
        }
        _ => {}
    }
    let carril = t
        .carril
        .as_deref()
        .and_then(Carril::desde)
        .unwrap_or_else(|| Carril::declarado(&t.tipo));
    let rama = t.rama.as_deref().unwrap_or("");
    let politica = match carril::politica(carril, &t.tipo, (rama_lote, rama), config) {
        Ok(p) => p,
        Err(m) => return Some(m),
    };
    // D7a de F1-16: lo que exige plan entra solo con el `approve` firmado.
    if politica.plan && !t.plan_aprobado {
        return Some("plan-sin-firmar");
    }
    // La regla de `start` (`grafo::dependencia_cumplida`): una que no existe
    // no bloquea; una descartada, si.
    let externa_pendiente = t.dependencias.iter().any(|d| {
        !pedidas.contains(d.as_str())
            && externas
                .get(d)
                .and_then(Option::as_deref)
                .is_some_and(|e| e != TERMINADA)
    });
    externa_pendiente.then_some("dependencia-externa-sin-terminar")
}

/// Los dependientes transitivos de `semilla` entre `pedidas`, en el orden
/// de `pedidas` y sin la semilla: lo que no entra en el lote
/// (`planificar`) o se aparta durante el lote (`tc2 lote`) los arrastra.
/// O(N²) con N <= [`super::MAX_TAREAS`].
pub(crate) fn arrastrar(pedidas: &[&Tarea], semilla: &BTreeSet<String>) -> Vec<String> {
    let mut fuera = semilla.clone();
    loop {
        let nuevas: Vec<String> = pedidas
            .iter()
            .filter(|t| !fuera.contains(&t.id))
            .filter(|t| t.dependencias.iter().any(|d| fuera.contains(d)))
            .map(|t| t.id.clone())
            .collect();
        if nuevas.is_empty() {
            break;
        }
        fuera.extend(nuevas);
    }
    // En el orden de `pedidas`, no en el de las vueltas.
    pedidas
        .iter()
        .filter(|t| fuera.contains(&t.id) && !semilla.contains(&t.id))
        .map(|t| t.id.clone())
        .collect()
}

/// El plan del lote de la rama `rama_lote` con las tareas `pedidas` (en el
/// orden pedido), el estado de sus dependencias de fuera y la
/// configuracion. El orden sale de [`grafo::orden_de_trabajo`] (empate por
/// ID: todas en el mismo hito); un ciclo no entra.
pub fn planificar(
    rama_lote: &str,
    pedidas: &[&Tarea],
    externas: &BTreeMap<String, Option<String>>,
    config: &Config,
) -> Plan {
    let ids: BTreeSet<&str> = pedidas.iter().map(|t| t.id.as_str()).collect();
    let mut fuera: BTreeMap<String, &'static str> = pedidas
        .iter()
        .filter_map(|t| Some((t.id.clone(), motivo(t, rama_lote, &ids, externas, config)?)))
        .collect();
    // Lo que no entra arrastra a sus dependientes del lote.
    let semilla: BTreeSet<String> = fuera.keys().cloned().collect();
    for id in arrastrar(pedidas, &semilla) {
        fuera.insert(id, "depende-de-fuera");
    }
    let nodos: Vec<Nodo> = pedidas
        .iter()
        .filter(|t| !fuera.contains_key(&t.id))
        .map(|t| Nodo {
            id: t.id.clone(),
            sprint: 0,
            fase: Fase::Viva(t.estado.clone()),
            dependencias: t
                .dependencias
                .iter()
                .filter(|d| ids.contains(d.as_str()))
                .cloned()
                .collect(),
        })
        .collect();
    let o = grafo::orden_de_trabajo(&nodos, &Hitos::default());
    for id in o.atascadas {
        fuera.insert(id, "ciclo");
    }
    Plan {
        orden: o.orden,
        fuera: fuera.into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tarea(id: &str, tipo: &str, deps: &[&str]) -> Tarea {
        let mut t = Tarea::nueva(id, "x", "2026-11-30");
        t.tipo = tipo.to_owned();
        t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
        t
    }

    /// Criterio 2 de TASK-086 (`planificar`, F1-16 decision 1): no entran
    /// una de riesgo alto (columna «Lote»), una funcionalidad sin firmar
    /// (D7a), un ciclo ni una con una dependencia de fuera sin terminar, y
    /// arrastran a sus dependientes; el orden respeta las dependencias y
    /// empata por ID.
    #[test]
    fn solo_entra_lo_admitido() {
        let config = Config::suelo();
        let mut alto = tarea("TASK-010", "fix", &[]);
        alto.carril = Some("riesgo-alto".to_owned());
        let sin_firmar = tarea("TASK-011", "feature", &[]);
        let mut firmada = tarea("TASK-012", "feature", &["TASK-014"]);
        firmada.plan_aprobado = true;
        let externa = tarea("TASK-013", "fix", &["TASK-900"]);
        let base = tarea("TASK-014", "fix", &[]);
        let ciclo_a = tarea("TASK-015", "fix", &["TASK-016"]);
        let ciclo_b = tarea("TASK-016", "fix", &["TASK-015"]);
        let arrastrada = tarea("TASK-017", "fix", &["TASK-010"]);
        let mut empezada = tarea("TASK-018", "fix", &[]);
        empezada.estado = "en-curso".to_owned();
        let mut otro = tarea("TASK-019", "fix", &[]);
        otro.base = Some("lote/otro".to_owned());
        let pedidas = [
            &alto,
            &sin_firmar,
            &firmada,
            &externa,
            &base,
            &ciclo_a,
            &ciclo_b,
            &arrastrada,
            &empezada,
            &otro,
        ];
        let externas = BTreeMap::from([("TASK-900".to_owned(), Some("en-curso".to_owned()))]);
        let p = planificar("lote/noche", &pedidas, &externas, &config);
        assert_eq!(p.orden, ["TASK-014", "TASK-012"]);
        let fuera: Vec<(&str, &str)> = p.fuera.iter().map(|(i, m)| (i.as_str(), *m)).collect();
        assert_eq!(
            fuera,
            [
                ("TASK-010", "carril-no-admitido"),
                ("TASK-011", "plan-sin-firmar"),
                ("TASK-013", "dependencia-externa-sin-terminar"),
                ("TASK-015", "ciclo"),
                ("TASK-016", "ciclo"),
                ("TASK-017", "depende-de-fuera"),
                ("TASK-018", "empezada-fuera"),
                ("TASK-019", "de-otro-lote"),
            ]
        );
        // Con la dependencia de fuera terminada, entra.
        let externas = BTreeMap::from([("TASK-900".to_owned(), Some(TERMINADA.to_owned()))]);
        let p = planificar("lote/noche", &[&externa], &externas, &config);
        assert_eq!(p.orden, ["TASK-013"]);
    }
}
