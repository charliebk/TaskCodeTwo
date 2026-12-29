//! `tc2 criterios TASK-NNN --criterio "<texto>"...` como operacion de la
//! rama de estado (TASK-261, criterio 1): reescribe `## Criterios de
//! aceptacion` de una tarea que aun no ha empezado sin tocar `tareas/` a
//! mano.
//!
//! Todo se decide en [`Operacion::aplicar`] sobre el estado fresco (un
//! reintento del CAS lo vuelve a comprobar):
//!
//! - La tarea, `planificada` o `en-diseno` (otro estado, `por_estado`) y sin
//!   `plan_aprobado` (`rechazada motivo=plan-aprobado`, la decision de
//!   `dependencias`). En diseno, con una ronda de brainstorm abierta
//!   ([`crate::plan::operacion::ronda_mayor`] sin `cambios-pedidos-<n>.md`),
//!   `rechazada motivo=ronda-abierta`: el plan que saliera seria de los
//!   criterios viejos (D1 del plan).
//! - Los criterios, con la regla de `new` ([`crate::alta::criterios_listos`],
//!   con el objetivo de la tarea): el rechazo lleva por `motivo=` la misma
//!   `causa=` que `new` (`criterio-repetido`, `caracter-de-control`...). Sin
//!   saltos de linea y con cada uno detras de `- [ ] `, un criterio no puede
//!   abrir otra seccion.
//! - Por `--confirmar so`, la version confirmada
//!   ([`super::operacion::exigir_version`]).
//!
//! Reescribe solo `## Criterios de aceptacion` (el resto del cuerpo, byte a
//! byte) y `actualizado`; los mismos criterios, `sin-cambios`. Sin fila en
//! `## Transiciones`, como `dependencias`. El commit va firmado
//! ([`Sello::Firmado`] sin trailers, el de `approve --pedir-cambios`; D3) y
//! exige red: nunca queda pendiente ni se reconstruye desde su anotacion.
//! Quien puede lanzarla (la persona) lo pide la orden, no la operacion.

use super::operacion::{Lanzada, exigir_version};
use crate::estado::{
    AnotacionConDueno, Cambio, Estado, Fallo, Operacion, Sello, por_estado, tarea_de,
};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::{ciclo as txt, plan};
use crate::identidad::Quien;
use crate::tarea::{CRITERIOS, EN_DISENO, PLANIFICADA, lista_de_criterios};

/// Nombre de la orden y de la operacion.
pub const NOMBRE: &str = "criterios";

/// Motivo del rechazo con una ronda de diseno abierta.
pub const RONDA_ABIERTA: &str = "ronda-abierta";

/// Reescribir los criterios de aceptacion de la tarea `id`.
#[derive(Debug)]
pub struct CambiarCriterios {
    pub(super) base: Lanzada,
    criterios: Vec<String>,
    /// La version que confirmo la persona (`--confirmar so`); por terminal,
    /// ninguna.
    version: Option<String>,
}

impl CambiarCriterios {
    /// `criterios` de la tarea `id` por `quien` en el instante `ahora`
    /// (segundos desde 1970, UTC).
    pub fn nueva(id: &str, quien: &Quien, criterios: &[String], ahora: u64) -> Self {
        Self {
            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
            criterios: criterios.to_vec(),
            version: None,
        }
    }

    /// Solo se escribe si la version de la tarea con [`Self::lista`] es
    /// `version`, la que confirmo la persona.
    #[must_use]
    pub fn con_version(mut self, version: Option<&str>) -> Self {
        self.version = version.map(str::to_owned);
        self
    }

    /// El texto nuevo de la seccion, sin titulo: lo que se confirma.
    pub fn lista(&self) -> String {
        lista_de_criterios(&self.criterios)
    }
}

impl Operacion for CambiarCriterios {
    fn nombre(&self) -> &str {
        NOMBRE
    }

    fn anotacion(&self) -> String {
        AnotacionConDueno {
            orden: NOMBRE,
            id: &self.base.id,
            asignado: self.base.asignado.clone(),
            resto: None,
        }
        .escribir()
    }

    fn exige_red(&self) -> bool {
        // Los criterios no caben en la anotacion y la firma es de ahora: sin
        // red falla, nunca queda pendiente (como `autorrevision`).
        true
    }

    fn sello(&self) -> Sello {
        Sello::Firmado {
            trailers: Vec::new(),
            fijos: Vec::new(),
        }
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let id = self.base.id.as_str();
        let (t, mut cuerpo) = tarea_de(estado, id)?;
        let admitidos = [PLANIFICADA, EN_DISENO];
        if !admitidos.contains(&t.estado.as_str()) {
            return Err(por_estado(id, &t.estado, NOMBRE, &admitidos));
        }
        if t.plan_aprobado {
            return Err(Fallo::de_tarea(
                "plan-aprobado",
                Mensaje::nuevo(&plan::PLAN_APROBADO),
                id,
            ));
        }
        if t.estado == EN_DISENO {
            let (ronda, _, cerrada) = crate::plan::operacion::ronda_mayor(&estado.rutas(), id);
            if ronda > 0 && !cerrada {
                return Err(Fallo::de_tarea(
                    RONDA_ABIERTA,
                    Mensaje::nuevo(&txt::RONDA_ABIERTA).con("ronda", ronda.to_string()),
                    id,
                ));
            }
        }
        let objetivo = crate::plan::heuristica::Enunciado::de(&cuerpo).objetivo;
        if let Err(no) = crate::alta::criterios_listos(&objetivo, &self.criterios) {
            return Err(Fallo::de_tarea(
                no.causa(),
                Mensaje::nuevo(&txt::CRITERIOS_NO_LISTOS).con_mensaje("causa", no.mensaje()),
                id,
            ));
        }
        let lista = self.lista();
        exigir_version(estado, (id, NOMBRE), self.version.as_deref(), &lista)?;
        let texto = format!("## {CRITERIOS}\n\n{lista}\n\n");
        if cuerpo.seccion(CRITERIOS).is_some_and(|s| s.texto == texto) {
            return Ok(Vec::new());
        }
        cuerpo.poner_seccion(CRITERIOS, texto);
        Ok(self.base.reescribir(t, &cuerpo))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{EnMemoria, ana, motivo};
    use crate::tarea::{Cuerpo, Tarea};

    const T0: u64 = 1_800_000_000;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|c| (*c).to_owned()).collect()
    }

    /// El `tarea.md` de TASK-010 en `est`, con objetivo y dos criterios.
    fn md(est: &str, aprobado: bool) -> String {
        let mut t = Tarea::nueva("TASK-010", "Diez", "2026-11-01");
        t.estado = est.to_owned();
        t.plan_aprobado = aprobado;
        t.escribir(&Cuerpo::con_enunciado(
            "Que se quiere\n## no es seccion",
            &s(&["viejo uno", "viejo dos"]),
        ))
    }

    /// Estado con la TASK-010 y los ficheros de planificacion `extra`.
    fn con(est: &str, aprobado: bool, extra: &[&str]) -> EnMemoria {
        let mut v = vec![("TASK-010/tarea.md", md(est, aprobado))];
        for r in extra {
            v.push((r, String::new()));
        }
        EnMemoria::de_rutas(&v)
    }

    fn aplicar(e: &EnMemoria, criterios: &[&str]) -> Result<Vec<Cambio>, Fallo> {
        CambiarCriterios::nueva("TASK-010", &ana(), &s(criterios), T0).aplicar(e)
    }

    /// Criterio 1 de TASK-261: en `planificada` reescribe solo `## Criterios
    /// de aceptacion` y `actualizado` (el resto, byte a byte); en
    /// `en-diseno` sin ronda o con la ronda cerrada tambien; con la ronda
    /// abierta, el plan aprobado o en curso se rechaza; un criterio repetido
    /// o con salto, con el motivo de `new`; y el commit va firmado.
    #[test]
    fn reescribe_solo_los_criterios_y_rechaza_lo_que_no_vale() -> Result<(), String> {
        let e = con("planificada", false, &[]);
        let antes = e.0["TASK-010/tarea.md"].clone();
        let r = aplicar(&e, &["nuevo uno", " nuevo dos "]);
        let cambios = r.map_err(|f| format!("{f:?}"))?;
        assert_eq!(cambios.len(), 1);
        let nuevo = &cambios[0].contenido;
        let esperado = antes
            .replace(
                "- [ ] viejo uno\n- [ ] viejo dos",
                "- [ ] nuevo uno\n- [ ] nuevo dos",
            )
            .replace("actualizado: \"2026-11-01\"", "actualizado: \"2027-01-15\"");
        assert_eq!(*nuevo, esperado);
        // Los mismos criterios otra vez: sin cambios.
        let e2 = EnMemoria::de_rutas(&[("TASK-010/tarea.md", nuevo.clone())]);
        assert_eq!(aplicar(&e2, &["nuevo uno", "nuevo dos"]), Ok(Vec::new()));

        use crate::plan::plantillas as p;
        let unificador = p::ruta_brainstorm("TASK-010", &p::nombre_peticion_unificador(1));
        let cerrada = p::ruta_brainstorm("TASK-010", &p::nombre_cambios_pedidos(1));
        for (est, extra, esperado) in [
            ("en-diseno", vec![], None),
            (
                "en-diseno",
                vec![unificador.as_str(), cerrada.as_str()],
                None,
            ),
            ("en-diseno", vec![unificador.as_str()], Some(RONDA_ABIERTA)),
            ("en-curso", vec![], Some("estado-no-valido")),
        ] {
            let r = aplicar(&con(est, false, &extra), &["nuevo"]);
            assert_eq!(motivo(&r), esperado, "{est} {extra:?}: {r:?}");
        }
        let r = aplicar(&con("planificada", true, &[]), &["nuevo"]);
        assert_eq!(motivo(&r), Some("plan-aprobado"));
        for (malos, causa) in [
            (&["a", "A"][..], "criterio-repetido"),
            (&["a\n## Resultado"][..], "caracter-de-control"),
            (&[][..], "sin-criterios"),
        ] {
            assert_eq!(motivo(&aplicar(&e, malos)), Some(causa), "{malos:?}");
        }
        let op = CambiarCriterios::nueva("TASK-010", &ana(), &s(&["x"]), T0);
        assert_eq!(
            op.sello(),
            Sello::Firmado {
                trailers: Vec::new(),
                fijos: Vec::new()
            }
        );
        assert!(op.exige_red());
        Ok(())
    }

    /// Criterio 1 de TASK-261, `--confirmar so`: solo se escribe con la
    /// version de la tarea de ahora y la lista nueva; con la tarea cambiada
    /// o con otra lista, `version-cambiada`.
    #[test]
    fn con_version_solo_escribe_lo_confirmado() {
        let e = con("planificada", false, &[]);
        let md = e.0["TASK-010/tarea.md"].clone();
        let op = |v: &str| {
            CambiarCriterios::nueva("TASK-010", &ana(), &s(&["nuevo"]), T0).con_version(Some(v))
        };
        let buena = super::super::operacion::version_de_tarea(Some(&md), "- [ ] nuevo");
        assert!(op(&buena).aplicar(&e).is_ok_and(|c| c.len() == 1));
        let otra_tarea = super::super::operacion::version_de_tarea(Some("otra"), "- [ ] nuevo");
        let otra_lista = super::super::operacion::version_de_tarea(Some(&md), "- [ ] otro");
        for mala in [otra_tarea, otra_lista] {
            assert_eq!(motivo(&op(&mala).aplicar(&e)), Some("version-cambiada"));
        }
    }
}
