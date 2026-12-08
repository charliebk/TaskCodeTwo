//! Datos para medir el acierto de la eleccion de skills, agentes y modelo
//! (F8-6, RF-15; ADR F1-15 decision 12): que se eligio por rol, los
//! hallazgos unicos con su revisora, clase y ronda, los tokens de revision
//! por revisora y los escapados de puertas.
//!
//! Puro: trabaja sobre lo que [`super::fila`] ya leyo.

use std::collections::BTreeMap;

use crate::hallazgos::Clase;
use crate::tarea::{Cuerpo, Documento, Rol};

use super::hallazgos::HallazgoUnico;

/// Los roles, en el orden de [`DatosAcierto::eleccion`].
pub const ROLES: [&str; 3] = ["diseno", "implementacion", "revision"];

/// Agente de diseno que cubre la clase `puerta-seguridad` (F1-15, S03).
const AGENTE_RIESGOS: &str = "brainstorm-riesgos";

/// Aviso de la seleccion cuando `puertas-seguridad` no tiene revisora.
const AVISO_PUERTAS_SIN_REVISORA: &str = "dominio-sin-revisora:puertas-seguridad";

/// Lo elegido para un rol.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Eleccion {
    pub modelo: Option<String>,
    pub agentes: Vec<String>,
    pub skills: Vec<String>,
    /// Ids de las filas de las tablas de F1-15 que se aplicaron (2.0).
    pub reglas: Vec<String>,
    pub avisos: Vec<String>,
    /// Con que tareas se compara: el `M0x` de `tabla-modelo` (2.0) o
    /// `016/<tipo>/<complejidad>` (0.16); `None` si no hay.
    pub estrato: Option<String>,
}

/// Lo que se cruza de una tarea para medir el acierto.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DatosAcierto {
    /// Por rol, en el orden de [`ROLES`].
    pub eleccion: [Eleccion; 3],
    /// Hallazgos unicos; `None` sin dato (sin informes o sin tabla).
    pub hallazgos: Option<Vec<HallazgoUnico>>,
    /// Tokens de las filas de revision de `## Coste`, por revisora.
    pub tokens_revisora: BTreeMap<String, u64>,
    /// Escapados de puertas (2.0); `None` en la 0.16, que no anota la
    /// eleccion de diseno ni los avisos.
    pub escapados: Option<u32>,
}

impl Eleccion {
    fn de_rol(r: &Rol) -> Self {
        // Revision: el agente singular de F1-9 tambien es un agente elegido.
        let mut agentes = r.agentes.clone();
        if let Some(a) = &r.agente
            && !agentes.contains(a)
        {
            agentes.push(a.clone());
        }
        Eleccion {
            modelo: r.modelo.clone(),
            agentes,
            skills: r.skills.clone(),
            reglas: r.reglas.clone(),
            avisos: r.avisos.clone(),
            estrato: r.reglas.first().filter(|id| id.starts_with('M')).cloned(),
        }
    }
}

/// La eleccion por rol de `doc`: `roles` en el formato 2; en el 1,
/// `modelo_sugerido` para los tres roles, `skills_recomendados` en la
/// implementacion y `agente_revisor` en la revision.
pub fn eleccion(doc: &Documento) -> [Eleccion; 3] {
    match doc {
        Documento::Formato2(t, _) => [
            Eleccion::de_rol(&t.roles.diseno),
            Eleccion::de_rol(&t.roles.implementacion),
            Eleccion::de_rol(&t.roles.revision),
        ],
        Documento::Formato1(t, _) => {
            let base = Eleccion {
                modelo: Some(t.modelo_sugerido.clone()).filter(|m| !m.is_empty()),
                estrato: Some(format!(
                    "016/{}/{}",
                    t.tipo,
                    t.complejidad.as_deref().unwrap_or("-")
                )),
                ..Eleccion::default()
            };
            let mut implementacion = base.clone();
            implementacion.skills.clone_from(&t.skills_recomendados);
            let mut revision = base.clone();
            revision.agentes = vec![t.agente_revisor.clone()]
                .into_iter()
                .filter(|a| !a.is_empty())
                .collect();
            [base, implementacion, revision]
        }
    }
}

/// Tokens de las filas `revision` de `## Coste` por revisora; las filas sin
/// revisora (`-`) o sin total entero no cuentan.
pub fn tokens_por_revisora(cuerpo: &Cuerpo) -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    for f in cuerpo.costes() {
        let total = f.numeros[5].parse::<u64>();
        if f.fase == "revision"
            && !f.revisor.is_empty()
            && f.revisor != "-"
            && let Ok(n) = total
        {
            let v: &mut u64 = m.entry(f.revisor.to_owned()).or_default();
            *v = v.saturating_add(n);
        }
    }
    m
}

/// Escapados (F1-15 decision 12): hallazgos IMPORTANTES o CRITICOS de clase
/// `puerta-seguridad` cuando el diseno no lanzo el rol de riesgos o la
/// revision avisa de que `puertas-seguridad` no tiene revisora. Las demas
/// clases no cuentan: el ADR solo fija su rol de diseno para puertas.
pub fn escapados(eleccion: &[Eleccion; 3], hallazgos: &[HallazgoUnico]) -> u32 {
    let [diseno, _, revision] = eleccion;
    let sin_riesgos = !diseno
        .agentes
        .iter()
        .any(|a| a.rsplit(':').next() == Some(AGENTE_RIESGOS));
    let sin_revisora = revision
        .avisos
        .iter()
        .any(|a| a == AVISO_PUERTAS_SIN_REVISORA);
    if !(sin_riesgos || sin_revisora) {
        return 0;
    }
    let n = hallazgos
        .iter()
        .filter(|h| h.clase == Some(Clase::PuertaSeguridad) && matches!(h.severidad, Some(0 | 1)))
        .count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(id: &str, sev: usize, clase: Clase) -> HallazgoUnico {
        HallazgoUnico {
            revisora: "code-quality-reviewer".to_owned(),
            id: id.to_owned(),
            severidad: Some(sev),
            clase: Some(clase),
            primera_ronda: 1,
        }
    }

    fn roles(diseno: &[&str], avisos: &[&str]) -> [Eleccion; 3] {
        let mut e: [Eleccion; 3] = Default::default();
        e[0].agentes = diseno.iter().map(|s| (*s).to_owned()).collect();
        e[2].avisos = avisos.iter().map(|s| (*s).to_owned()).collect();
        e
    }

    /// TASK-089a, criterio 3: solo cuentan IMPORTANTES y CRITICOS de
    /// `puerta-seguridad`, y solo sin el rol de riesgos o con el aviso de
    /// dominio sin revisora.
    #[test]
    fn escapados_de_puertas() {
        let hs = [
            h("IMP-1", 1, Clase::PuertaSeguridad),
            h("CRI-1", 0, Clase::PuertaSeguridad),
            h("MEN-1", 2, Clase::PuertaSeguridad),
            h("IMP-2", 1, Clase::Correccion),
        ];
        let con_riesgos = [
            "taskcode-plugin:brainstorm-arquitectura",
            "taskcode-plugin:brainstorm-riesgos",
        ];
        assert_eq!(escapados(&roles(&con_riesgos, &[]), &hs), 0);
        assert_eq!(
            escapados(
                &roles(&["taskcode-plugin:brainstorm-arquitectura"], &[]),
                &hs
            ),
            2
        );
        assert_eq!(
            escapados(&roles(&con_riesgos, &[AVISO_PUERTAS_SIN_REVISORA]), &hs),
            2
        );
        assert_eq!(
            escapados(
                &roles(&con_riesgos, &["dominio-sin-revisora:rendimiento"]),
                &hs
            ),
            0
        );
        assert_eq!(escapados(&roles(&[], &[]), &hs[3..]), 0);
    }
}
