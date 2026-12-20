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
use crate::tarea::{AUTORREVISION, EN_CURSO, EN_REVISION, Parte4d, linea_4d};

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
        // Un salto dentro no es una sola linea: se cuenta como la cabecera.
        let parte = if self.linea.contains('\n') {
            Err(Parte4d::Cabecera)
        } else {
            linea_4d(&self.linea).map(|_| ())
        };
        if let Err(parte) = parte {
            return Err(Fallo::de_tarea(
                "linea-4d-invalida",
                Mensaje::nuevo(&txt::LINEA_4D_INVALIDA).con("parte", parte.nombre()),
                id,
            ));
        }
        // La seccion se conserva tal cual (lineas en blanco, notas libres y
        // finales de linea) y la linea va detras de su ultimo texto.
        let previo = c.seccion(AUTORREVISION).map(|s| s.texto.clone());
        if previo
            .as_deref()
            .is_some_and(|s| s.lines().any(|l| l.trim() == self.linea))
        {
            return Ok(Vec::new());
        }
        let texto = match previo {
            Some(s) => {
                let salto = if s.contains("\r\n") { "\r\n" } else { "\n" };
                let cuerpo = s.trim_end_matches(['\r', '\n']);
                format!("{cuerpo}{salto}{}{salto}{salto}", self.linea)
            }
            None => format!("## {AUTORREVISION}\n\n{}\n\n", self.linea),
        };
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
    use crate::estado::prueba::{AHORA, EnMemoria, Extra, ana, estado, md, motivo};
    use crate::tarea::Asignado;

    const L1: &str = "- 4D — e4dd026f: helper buscado; 2 tests mutados";
    const L2: &str = "- 4D ronda 2 — 0a1b2c3d: usos buscados, 1 test mutado";

    /// La tarea `id` en `estado`, de ana o de otra persona, sola en el estado.
    fn una(id: &str, estado_: &str, de_ana: bool) -> EnMemoria {
        let quien = if de_ana {
            ana().asignado()
        } else {
            Asignado::Persona {
                id: 99,
                login: "otra".to_owned(),
            }
        };
        estado(&[(id, md(id, estado_, Some(quien), Extra::default()))])
    }

    fn anotar(e: &EnMemoria, id: &str, linea: &str) -> Result<Vec<Cambio>, Fallo> {
        AnotarAutorrevision::nueva(id, &ana(), linea, AHORA).aplicar(e)
    }

    /// C1 de TASK-175: en curso crea `## Autorrevision` antes de
    /// `## Transiciones` con la linea, que `review` lee como la ultima 4D;
    /// en revision anade la de la ronda siguiente detras sin tocar la
    /// primera; la misma linea otra vez, ningun cambio.
    #[test]
    fn anota_la_linea_en_curso_y_en_revision() -> Result<(), String> {
        let e = una("TASK-001", "en-curso", true);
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

        let en_rev = estado(&[("TASK-001", texto.replace("en-curso", "en-revision"))]);
        let c = anotar(&en_rev, "TASK-001", L2).map_err(|f| format!("{f:?}"))?;
        let segundo = c.first().map(|c| c.contenido.clone()).unwrap_or_default();
        assert!(
            segundo.contains(&format!("{L1}\n{L2}\n\n## Transiciones")),
            "{segundo}"
        );
        assert_eq!(leer(&segundo)?.and_then(|a| a.ronda), Some(2));
        assert_eq!(
            anotar(&estado(&[("TASK-001", segundo)]), "TASK-001", L1),
            Ok(Vec::new())
        );
        Ok(())
    }

    /// MEN-3 (rust) de la ronda 1: la linea no cabe en la anotacion, asi
    /// que sin red la orden falla en vez de quedar pendiente.
    #[test]
    fn exige_red() {
        assert!(AnotarAutorrevision::nueva("TASK-001", &ana(), L1, AHORA).exige_red());
    }

    /// MEN-2 de la ronda 1: una seccion con notas libres, lineas en blanco
    /// y finales CRLF se conserva tal cual; la linea va detras, con CRLF.
    #[test]
    fn conserva_la_seccion_tal_cual() {
        let previa = "## Autorrevision\r\n\r\nnota libre\r\n\r\n- otra cosa\r\n\r\n";
        let base = md(
            "TASK-001",
            "en-curso",
            Some(ana().asignado()),
            Extra::default(),
        )
        .replace("## Transiciones", &format!("{previa}## Transiciones"));
        let r = anotar(&estado(&[("TASK-001", base)]), "TASK-001", L1);
        let texto = r
            .ok()
            .and_then(|c| c.first().map(|c| c.contenido.clone()))
            .unwrap_or_default();
        let esperada = "## Autorrevision\r\n\r\nnota libre\r\n\r\n- otra cosa\r\n";
        assert!(
            texto.contains(&format!("{esperada}{L1}\r\n\r\n## Transiciones")),
            "{texto}"
        );
    }

    /// Criterio 1 de TASK-232: el rechazo `linea-4d-invalida` dice la parte
    /// que falla y trae la forma con un ejemplo, en es y en en.
    #[test]
    fn la_linea_4d_invalida_dice_la_parte_y_el_ejemplo() {
        let e = una("TASK-001", "en-curso", true);
        for (mala, parte) in [
            ("hecho", "cabecera"),
            ("- 4D: e4dd026f: 1 test mutado", "raya"),
            ("- 4D — NOHEX123: 1 test mutado", "sha"),
            ("- 4D — e4dd026f: helper buscado", "tests-mutados"),
            ("- 4D — e4dd026f: x5 tests mutados", "numero"),
        ] {
            let Err(Fallo::Rechazada {
                motivo,
                diagnostico,
            }) = anotar(&e, "TASK-001", mala)
            else {
                unreachable!("{mala} deberia rechazarse")
            };
            assert_eq!(motivo, "linea-4d-invalida", "{mala}");
            for (idioma, dice) in [
                (crate::i18n::Idioma::Es, format!("la parte {parte})")),
                (crate::i18n::Idioma::En, format!("part {parte} fails")),
            ] {
                let t = diagnostico.texto(idioma);
                // La frase con la parte: el `<sha>` de la plantilla no cuenta.
                assert!(t.contains(&dice), "{mala}: {t}");
                assert!(t.contains("e4dd026f: usos buscados (helper X)"), "{t}");
            }
        }
    }

    /// C1 de TASK-175: otro estado da `estado-no-valido`; una linea que no
    /// es 4D, sin `N tests mutados` o con un salto, `linea-4d-invalida`; la
    /// tarea de otra persona, `de-otra-persona`.
    #[test]
    fn estado_linea_o_persona_que_no_valen_se_rechazan() {
        let e = una("TASK-002", "en-diseno", true);
        assert_eq!(
            motivo(&anotar(&e, "TASK-002", L1)),
            Some("estado-no-valido")
        );
        let e = una("TASK-001", "en-curso", true);
        for mala in [
            "hecho",
            "- 4D — e4dd026f: helper buscado",
            "- 4D — NOHEX123: 1 test mutado",
            &format!("{L1}\n{L2}"),
        ] {
            assert_eq!(
                motivo(&anotar(&e, "TASK-001", mala)),
                Some("linea-4d-invalida"),
                "{mala}"
            );
        }
        let e = una("TASK-003", "en-curso", false);
        assert_eq!(motivo(&anotar(&e, "TASK-003", L1)), Some("de-otra-persona"));
    }
}
