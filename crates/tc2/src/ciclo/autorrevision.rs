//! `tc2 autorrevision TASK-NNN <linea>` como operacion de la rama de estado
//! (TASK-175): anade la linea de la autorrevision 4D a `## Autorrevision`,
//! la que `review` exige desde la 2.0.0 (TASK-170b), sin tocar `tareas/` a
//! mano.
//!
//! - Solo con la tarea `en-curso` o `en-revision` (las rondas siguientes
//!   anotan su `- 4D ronda K` ya en revision) y de quien la lanza.
//! - La linea tiene que leerse con la misma regla que `review`
//!   ([`crate::tarea::linea_4d`]); si no, `rechazada
//!   motivo=linea-4d-invalida`. Una linea por llamada: con un salto dentro,
//!   tambien.
//! - Va al final de la seccion, que se crea si falta. La misma linea ya
//!   anotada: `sin-cambios`. No es una fase: no anade fila de transicion.
//!   Exige red, como `resultado`.

use super::operacion::Lanzada;
use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::ciclo as txt;
use crate::identidad::Quien;
use crate::tarea::{AUTORREVISION, EN_CURSO, EN_REVISION, linea_4d};

/// Nombre de la orden y de la operacion.
pub const NOMBRE: &str = "autorrevision";

/// Anadir `linea` a `## Autorrevision` de la tarea.
#[derive(Debug)]
pub struct AnotarAutorrevision {
    pub(super) base: Lanzada,
    linea: String,
}

impl AnotarAutorrevision {
    /// `autorrevision` de la tarea `id` por `quien`, con la linea tal como
    /// llego (sin los espacios de alrededor).
    pub fn nueva(id: &str, quien: &Quien, linea: &str, ahora: u64) -> Self {
        Self {
            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
            linea: linea.trim().to_owned(),
        }
    }
}

impl Operacion for AnotarAutorrevision {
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
        // La linea no cabe en la anotacion: sin red falla, nunca queda
        // pendiente (como `resultado`).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let id = &self.base.id;
        let (t, mut c) = self.base.tarea(estado, NOMBRE)?;
        if t.estado != EN_CURSO && t.estado != EN_REVISION {
            return Err(por_estado(id, &t.estado, NOMBRE, &[EN_CURSO, EN_REVISION]));
        }
        if self.linea.contains('\n') || linea_4d(&self.linea).is_none() {
            return Err(Fallo::de_tarea(
                "linea-4d-invalida",
                Mensaje::nuevo(&txt::LINEA_4D_INVALIDA),
                id,
            ));
        }
        let previas: Vec<String> = c
            .seccion(AUTORREVISION)
            .map(|s| {
                s.texto
                    .lines()
                    .skip(1)
                    .map(str::trim_end)
                    .filter(|l| !l.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        if previas.iter().any(|l| l.trim() == self.linea) {
            return Ok(Vec::new());
        }
        let mut texto = format!("## {AUTORREVISION}\n\n");
        for l in previas.iter().chain(std::iter::once(&self.linea)) {
            texto.push_str(l);
            texto.push('\n');
        }
        texto.push('\n');
        c.poner_seccion(AUTORREVISION, texto);
        Ok(vec![Cambio::nuevo(
            format!("{id}/tarea.md"),
            t.escribir(&c),
        )])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{EnMemoria, ana};
    use crate::tarea::{Asignado, Cuerpo, Tarea};
    use std::collections::BTreeMap;

    const T0: u64 = 1_800_000_000;
    const L1: &str = "- 4D — e4dd026f: helper buscado; 2 tests mutados";
    const L2: &str = "- 4D ronda 2 — 0a1b2c3d: usos buscados, 1 test mutado";

    /// Una tarea `id` en `estado` de ana (o de otra persona), con el cuerpo
    /// de la plantilla.
    fn md(id: &str, estado: &str, de_ana: bool) -> String {
        let mut t = Tarea::nueva(id, "Uno", "2026-11-01");
        t.estado = estado.to_owned();
        t.asignado_a = Some(if de_ana {
            ana().asignado()
        } else {
            Asignado::Persona {
                id: 99,
                login: "otra".to_owned(),
            }
        });
        t.escribir(&Cuerpo::plantilla())
    }

    fn anotar(e: &EnMemoria, id: &str, linea: &str) -> Result<Vec<Cambio>, Fallo> {
        AnotarAutorrevision::nueva(id, &ana(), linea, T0).aplicar(e)
    }

    fn motivo(r: Result<Vec<Cambio>, Fallo>) -> String {
        match r {
            Err(Fallo::Rechazada { motivo, .. }) => motivo,
            otro => format!("{otro:?}"),
        }
    }

    fn una(id: &str, md: String) -> EnMemoria {
        EnMemoria(BTreeMap::from([(format!("{id}/tarea.md"), md)]))
    }

    /// C1 de TASK-175: en curso crea `## Autorrevision` antes de
    /// `## Transiciones` con la linea, que `review` lee como la ultima 4D;
    /// en revision anade la de la ronda siguiente detras sin tocar la
    /// primera; la misma linea otra vez, ningun cambio.
    #[test]
    fn anota_la_linea_en_curso_y_en_revision() -> Result<(), String> {
        let e = una("TASK-001", md("TASK-001", "en-curso", true));
        let c = anotar(&e, "TASK-001", &format!("  {L1} ")).map_err(|f| format!("{f:?}"))?;
        let texto = c.first().map(|c| c.contenido.clone()).unwrap_or_default();
        assert!(
            texto.contains(&format!("\n## {AUTORREVISION}\n\n{L1}\n\n## Transiciones")),
            "{texto}"
        );
        let leer = |s: &str| match crate::tarea::leer(s) {
            Ok(crate::tarea::Documento::Formato2(_, c)) => c.autorrevision_4d(),
            otro => Err(format!("{otro:?}")),
        };
        assert_eq!(leer(&texto)?.map(|a| a.mutados), Some(2));

        let en_rev = una("TASK-001", texto.replace("en-curso", "en-revision"));
        let c = anotar(&en_rev, "TASK-001", L2).map_err(|f| format!("{f:?}"))?;
        let segundo = c.first().map(|c| c.contenido.clone()).unwrap_or_default();
        assert!(
            segundo.contains(&format!("{L1}\n{L2}\n\n## Transiciones")),
            "{segundo}"
        );
        assert_eq!(leer(&segundo)?.and_then(|a| a.ronda), Some(2));
        assert_eq!(
            anotar(&una("TASK-001", segundo), "TASK-001", L1),
            Ok(Vec::new())
        );
        Ok(())
    }

    /// C1 de TASK-175: otro estado da `estado-no-valido`; una linea que no
    /// es 4D, sin `N tests mutados` o con un salto, `linea-4d-invalida`; la
    /// tarea de otra persona, `de-otra-persona`.
    #[test]
    fn estado_linea_o_persona_que_no_valen_se_rechazan() {
        let e = una("TASK-002", md("TASK-002", "en-diseno", true));
        assert_eq!(motivo(anotar(&e, "TASK-002", L1)), "estado-no-valido");
        let e = una("TASK-001", md("TASK-001", "en-curso", true));
        for mala in [
            "hecho",
            "- 4D — e4dd026f: helper buscado",
            "- 4D — NOHEX123: 1 test mutado",
            &format!("{L1}\n{L2}"),
        ] {
            assert_eq!(
                motivo(anotar(&e, "TASK-001", mala)),
                "linea-4d-invalida",
                "{mala}"
            );
        }
        let e = una("TASK-003", md("TASK-003", "en-curso", false));
        assert_eq!(motivo(anotar(&e, "TASK-003", L1)), "de-otra-persona");
    }
}
