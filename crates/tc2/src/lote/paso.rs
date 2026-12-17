//! Que toca en un lote, deducido de los hechos (ADR F1-16, decision 3,
//! `siguiente_paso`): puro, sin E/S. Ningun paso se guarda como «actual»:
//! cada llamada lo vuelve a deducir de Git y del diario.
//!
//! [`tras_auto`] traduce la linea de `tc2 auto` de la tarea en curso
//! (divergencia 11 de F1-16): `merge-pr` con el PR en verde pasa a
//! `integrar`; `continuar` sigue (delegar, esperar el check); cualquier otra
//! parada (tope de rondas, subida de carril, vuelve a plan, un fallo del
//! entorno, una guarda) sale como `TrasAuto::Parar` y [`efecto`] decide si
//! aparta la tarea (y sus dependientes) o para el lote (D6 de TASK-087).

use crate::contrato::{Informe, Resultado};
use crate::git::es_sha;

use super::diario::Presupuesto;

/// Lo que toca en el lote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Paso {
    /// Crear `lote/<nombre>` desde `develop` y el diario (`lanzado`).
    CrearRama,
    /// Reservar la tarea para el lote (`base:` y `empezada`).
    Reservar(String),
    /// Un paso de `auto` sobre la tarea.
    Tarea(String),
    /// Todas integradas o apartadas, con al menos una integrada: abrir el PR
    /// del lote contra `develop`.
    Final,
    /// Todas apartadas, ninguna integrada: no hay PR que abrir.
    NadaQueIntegrar,
    /// PR final abierto: lo mergea la persona.
    Fin(u64),
}

/// Los hechos de una llamada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hechos<'a> {
    /// Si `lote/<nombre>` existe en `origin`.
    pub rama_creada: bool,
    /// El orden de `planificar`.
    pub orden: &'a [String],
    /// Las integradas en el primer padre de `lote/<nombre>`.
    pub integradas: &'a [String],
    /// Las apartadas segun el diario (con sus dependientes).
    pub apartadas: &'a [String],
    /// Las que ya tienen `base: lote/<nombre>`.
    pub reservadas: &'a [String],
    /// El PR final, si el diario lo anota.
    pub pr_final: Option<u64>,
}

/// El paso que toca: la primera del orden ni integrada ni apartada.
pub fn siguiente_paso(h: &Hechos<'_>) -> Paso {
    if let Some(pr) = h.pr_final {
        return Paso::Fin(pr);
    }
    if !h.rama_creada {
        return Paso::CrearRama;
    }
    match h
        .orden
        .iter()
        .find(|id| !h.integradas.contains(id) && !h.apartadas.contains(id))
    {
        Some(id) if !h.reservadas.contains(id) => Paso::Reservar(id.clone()),
        Some(id) => Paso::Tarea(id.clone()),
        None if h.integradas.is_empty() => Paso::NadaQueIntegrar,
        None => Paso::Final,
    }
}

/// Lo que hace una parada de una tarea del lote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Efecto {
    /// Apartar la tarea (y sus dependientes) con ese motivo y seguir.
    Apartar(&'static str),
    /// Parar el lote.
    Parar,
}

/// El efecto de la parada `motivo` de una tarea (D6 de TASK-087): lista
/// cerrada de los motivos que son de la tarea y no del entorno ni del lote;
/// cualquier otro, o uno desconocido, para el lote (lo seguro).
pub fn efecto(motivo: &str) -> Efecto {
    match motivo {
        "sin-verde" => Efecto::Apartar("verificacion-en-rojo"),
        "tope-de-rondas" => Efecto::Apartar("tope-con-bloqueantes"),
        "subida-de-carril" => Efecto::Apartar("carril-subio"),
        "vuelve-a-plan" => Efecto::Apartar("decide-durante-el-lote"),
        "interferida-rama" => Efecto::Apartar("interferida-rama"),
        "interferida-cas" => Efecto::Apartar("interferida-cas"),
        CORRECCION_SIN_COMMIT => Efecto::Apartar(CORRECCION_SIN_COMMIT),
        _ => Efecto::Parar,
    }
}

/// Lo gastado por el lote, o lo que gasta una tarea tipica (TASK-087d).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Gasto {
    /// Tokens.
    pub tokens: u64,
    /// Minutos.
    pub minutos: u64,
}

/// Si reservar otra tarea pasaria del presupuesto `limite` (TASK-087d): la
/// dimension (`tokens` o `tiempo`) en la que lo `gastado` mas una tarea
/// `tipica` supera el tope; igualarlo no lo supera. Sin tope, nunca.
pub fn sobre_presupuesto(
    limite: Presupuesto,
    gastado: Gasto,
    tipica: Gasto,
) -> Option<&'static str> {
    let pasa = |tope: Option<u64>, gastado: u64, tipica: u64| {
        tope.is_some_and(|t| gastado.saturating_add(tipica) > t)
    };
    if pasa(limite.tokens, gastado.tokens, tipica.tokens) {
        Some("tokens")
    } else if pasa(limite.minutos, gastado.minutos, tipica.minutos) {
        Some("tiempo")
    } else {
        None
    }
}

/// Lo que toca tras un paso de `auto` de la tarea en curso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrasAuto {
    /// PR en verde: `integrar-en-lote` del PR `pr` en el head revisado `sha`.
    Integrar {
        /// Numero del PR.
        pr: u64,
        /// Head revisado (40 hex).
        sha: String,
    },
    /// `auto` sigue (delega, ejecuta o espera el check): la linea pasa tal
    /// cual a quien llama.
    Seguir,
    /// Para el lote, con el motivo.
    Parar(String),
}

/// Traduce la linea `i` de `tc2 auto`. `merge-pr` solo integra con
/// `hallazgos=verde`, el PR y el sha completo: nunca se integra en rojo ni
/// sin saber que se reviso.
pub fn tras_auto(i: &Informe) -> TrasAuto {
    let motivo = i.valor("motivo").unwrap_or("fallo-del-paso");
    if i.valor("accion") == Some("continuar") {
        return TrasAuto::Seguir;
    }
    if i.resultado == Resultado::Esperando && motivo == "merge-pr" {
        let pr = i.valor("pr").and_then(|n| n.parse::<u64>().ok());
        let sha = i.valor("sha").filter(|s| es_sha(s));
        return match (i.valor("hallazgos"), pr, sha) {
            (Some("verde"), Some(pr), Some(sha)) => TrasAuto::Integrar {
                pr,
                sha: sha.to_owned(),
            },
            (Some("verde"), _, _) => TrasAuto::Parar("sin-sha-revisado".to_owned()),
            _ => TrasAuto::Parar("sin-verde".to_owned()),
        };
    }
    TrasAuto::Parar(motivo.to_owned())
}

/// Motivo de la parada de una tarea cuya correccion no dejo commit
/// (TASK-208); [`efecto`] la aparta.
pub const CORRECCION_SIN_COMMIT: &str = "correccion-sin-commit";

/// Si la linea `i` de `tc2 auto` vuelve a delegar una correccion sobre el
/// sha de la ultima correccion delegada de la tarea, `previa` (TASK-208): el
/// agente no dejo commit y repetirla seria un bucle sin fin. Una
/// `delegar=correccion` sin `sha` (o con uno que no es un sha) tambien lo
/// es: sin el no se sabe si hubo commit y se cierra en fallo.
pub fn correccion_sin_commit(i: &Informe, previa: Option<&str>) -> bool {
    if i.valor("delegar") != Some("correccion") {
        return false;
    }
    match i.valor("sha").filter(|s| es_sha(s)) {
        Some(sha) => previa == Some(sha),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auto(resultado: Resultado, accion: &str, motivo: &str) -> Informe {
        Informe::nuevo("auto", resultado)
            .con("id", "TASK-001")
            .con("accion", accion)
            .con("motivo", motivo)
    }

    /// Criterio 1 de TASK-086 (unitario): `merge-pr` en verde -> integrar;
    /// tope de rondas, subida de carril, vuelve a plan y un fallo del
    /// entorno -> parar; lo que sigue pasa; todas integradas -> final; con
    /// el PR final abierto -> fin.
    #[test]
    fn tabla_siguiente_paso() {
        let sha = "c".repeat(40);
        let verde = auto(Resultado::Esperando, "detener", "merge-pr")
            .con("pr", "12")
            .con("hallazgos", "verde")
            .con("sha", sha.as_str());
        assert_eq!(
            tras_auto(&verde),
            TrasAuto::Integrar {
                pr: 12,
                sha: sha.clone()
            }
        );
        let sin_sha = auto(Resultado::Esperando, "detener", "merge-pr")
            .con("pr", "12")
            .con("hallazgos", "verde");
        assert_eq!(
            tras_auto(&sin_sha),
            TrasAuto::Parar("sin-sha-revisado".to_owned())
        );
        let rojo = auto(Resultado::Esperando, "detener", "merge-pr")
            .con("pr", "12")
            .con("hallazgos", "rojo")
            .con("sha", sha.as_str());
        assert_eq!(tras_auto(&rojo), TrasAuto::Parar("sin-verde".to_owned()));
        for (r, accion, motivo) in [
            (Resultado::Esperando, "preguntar", "tope-de-rondas"),
            (Resultado::Esperando, "preguntar", "subida-de-carril"),
            (Resultado::Esperando, "detener", "vuelve-a-plan"),
            (Resultado::Sinred, "detener", "entorno-no-responde"),
            (Resultado::Rechazada, "detener", "sin-revisor"),
        ] {
            let i = auto(r, accion, motivo)
                .con("pr", "12")
                .con("hallazgos", "verde")
                .con("sha", sha.as_str());
            assert_eq!(
                tras_auto(&i),
                TrasAuto::Parar(motivo.to_owned()),
                "{motivo}"
            );
        }
        let sigue = auto(Resultado::Esperando, "continuar", "revision-ia-pendiente");
        assert_eq!(tras_auto(&sigue), TrasAuto::Seguir);

        let ids = crate::prueba::cadenas;
        let orden = ids(&["TASK-001", "TASK-002"]);
        let h = |creada, integradas: &[String], reservadas: &[String], pr| {
            siguiente_paso(&Hechos {
                rama_creada: creada,
                orden: &orden,
                integradas,
                apartadas: &[],
                reservadas,
                pr_final: pr,
            })
        };
        assert_eq!(h(false, &[], &[], None), Paso::CrearRama);
        let una = ids(&["TASK-001"]);
        let dos = ids(&["TASK-001", "TASK-002"]);
        assert_eq!(
            h(true, &[], &[], None),
            Paso::Reservar("TASK-001".to_owned())
        );
        assert_eq!(h(true, &[], &una, None), Paso::Tarea("TASK-001".to_owned()));
        assert_eq!(
            h(true, &una, &una, None),
            Paso::Reservar("TASK-002".to_owned())
        );
        assert_eq!(
            h(true, &una, &dos, None),
            Paso::Tarea("TASK-002".to_owned())
        );
        assert_eq!(h(true, &dos, &dos, None), Paso::Final);
        assert_eq!(h(true, &dos, &dos, Some(30)), Paso::Fin(30));
        // Con el PR final abierto, fin aunque la rama ya no este.
        assert_eq!(h(false, &[], &[], Some(30)), Paso::Fin(30));
    }

    /// C1 de TASK-087b: los seis motivos de tarea de la D6 apartan, cada uno
    /// con su nombre.
    #[test]
    fn efecto_de_cada_motivo() {
        for (motivo, apartada) in [
            ("sin-verde", "verificacion-en-rojo"),
            ("tope-de-rondas", "tope-con-bloqueantes"),
            ("subida-de-carril", "carril-subio"),
            ("vuelve-a-plan", "decide-durante-el-lote"),
            ("interferida-rama", "interferida-rama"),
            ("interferida-cas", "interferida-cas"),
        ] {
            assert_eq!(efecto(motivo), Efecto::Apartar(apartada), "{motivo}");
        }
    }

    /// Una linea de `auto` que delega `delegar`, con `sha` si lo hay.
    fn delega(delegar: &str, sha: Option<&str>) -> Informe {
        let i = auto(Resultado::Ok, "continuar", "").con("delegar", delegar);
        match sha {
            Some(sha) => i.con("sha", sha),
            None => i,
        }
    }

    /// TASK-208: una correccion delegada otra vez sobre el mismo sha es una
    /// correccion sin commit, y aparta la tarea; con otro sha, sin una
    /// previa o con otra delegacion, no.
    #[test]
    fn correccion_sin_commit_y_su_efecto() {
        let s = "c".repeat(40);
        let otro = "d".repeat(40);
        let corr = delega("correccion", Some(s.as_str()));
        assert!(
            correccion_sin_commit(&corr, Some(s.as_str())),
            "mismo sha: sin commit"
        );
        assert!(
            !correccion_sin_commit(&corr, Some(otro.as_str())),
            "otro sha: hubo commit"
        );
        assert!(
            !correccion_sin_commit(&corr, None),
            "sin previa: primera correccion"
        );
        let imp = delega("implementacion", Some(s.as_str()));
        assert!(
            !correccion_sin_commit(&imp, Some(s.as_str())),
            "implementacion no es correccion"
        );
        assert_eq!(
            efecto(CORRECCION_SIN_COMMIT),
            Efecto::Apartar("correccion-sin-commit")
        );
    }

    /// TASK-208 (decidido por la persona): una `delegar=correccion` sin sha,
    /// o con uno que no lo es, se cierra en fallo (correccion sin commit,
    /// aunque no haya previa); sin sha, otra delegacion no.
    #[test]
    fn correccion_sin_sha_cierra_en_fallo() {
        let s = "c".repeat(40);
        for sha in [None, Some("abc")] {
            for previa in [None, Some(s.as_str())] {
                assert!(
                    correccion_sin_commit(&delega("correccion", sha), previa),
                    "sin sha {sha:?}, previa {previa:?}: cierra en fallo"
                );
            }
        }
        assert!(
            !correccion_sin_commit(&delega("implementacion", None), None),
            "implementacion sin sha no es correccion"
        );
    }

    /// C2 de TASK-087b: lo del entorno, del lote o desconocido para el lote.
    #[test]
    fn lo_del_lote_para() {
        for motivo in [
            "entorno-no-responde",
            "sin-sha-revisado",
            "integrar-en-lote",
            "lote-con-commits-ajenos",
            "manifiesto-cambiado",
            "plataforma",
            "motivo-inventado",
        ] {
            assert_eq!(efecto(motivo), Efecto::Parar, "{motivo}");
        }
    }

    /// C2 de TASK-087d: reservar otra para si lo gastado mas una tarea
    /// tipica pasa del tope (igualarlo no), en la dimension que pasa; sin
    /// tope no para nunca.
    #[test]
    fn sobre_presupuesto() {
        let g = |tokens, minutos| Gasto { tokens, minutos };
        let tokens = Presupuesto {
            tokens: Some(1500),
            minutos: None,
        };
        assert_eq!(
            super::sobre_presupuesto(tokens, g(1000, 0), g(501, 0)),
            Some("tokens")
        );
        assert_eq!(
            super::sobre_presupuesto(tokens, g(1000, 0), g(500, 0)),
            None
        );
        // La tipica cuenta: sin ella no pasaria.
        assert_eq!(
            super::sobre_presupuesto(tokens, g(1000, 0), g(1000, 0)),
            Some("tokens")
        );
        // Sin tope de minutos, los minutos no paran.
        assert_eq!(
            super::sobre_presupuesto(tokens, g(0, u64::MAX), g(0, 9)),
            None
        );
        let tiempo = Presupuesto {
            tokens: None,
            minutos: Some(60),
        };
        assert_eq!(
            super::sobre_presupuesto(tiempo, g(50, 40), g(9, 21)),
            Some("tiempo")
        );
        assert_eq!(
            super::sobre_presupuesto(tiempo, g(u64::MAX, 40), g(9, 20)),
            None
        );
        // Cifras enormes no desbordan.
        assert_eq!(
            super::sobre_presupuesto(tiempo, g(0, u64::MAX), g(0, u64::MAX)),
            Some("tiempo")
        );
        let ambos = Presupuesto {
            tokens: Some(10),
            minutos: Some(10),
        };
        assert_eq!(
            super::sobre_presupuesto(ambos, g(5, 20), g(0, 0)),
            Some("tiempo")
        );
        assert_eq!(
            super::sobre_presupuesto(ambos, g(20, 20), g(0, 0)),
            Some("tokens")
        );
        assert_eq!(
            super::sobre_presupuesto(Presupuesto::default(), g(u64::MAX, u64::MAX), g(1, 1)),
            None
        );
    }

    /// C3 de TASK-087b: una apartada se salta; todas apartadas, nada que
    /// integrar; una integrada y el resto apartado, el PR final.
    #[test]
    fn siguiente_paso_salta_apartadas() {
        let ids = crate::prueba::cadenas;
        let orden = ids(&["TASK-001", "TASK-002", "TASK-003"]);
        let h = |integradas: &[String], apartadas: &[String]| {
            siguiente_paso(&Hechos {
                rama_creada: true,
                orden: &orden,
                integradas,
                apartadas,
                reservadas: &[],
                pr_final: None,
            })
        };
        assert_eq!(
            h(&[], &ids(&["TASK-001"])),
            Paso::Reservar("TASK-002".to_owned())
        );
        assert_eq!(h(&[], &orden), Paso::NadaQueIntegrar);
        assert_eq!(
            h(&ids(&["TASK-002"]), &ids(&["TASK-001", "TASK-003"])),
            Paso::Final
        );
    }
}
