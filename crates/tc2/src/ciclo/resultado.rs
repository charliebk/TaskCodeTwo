//! `tc2 resultado TASK-NNN <fichero>` como operacion de la rama de estado
//! (TASK-184): escribe la seccion `## Resultado` del `tarea.md`, la que
//! `finish` exige rellena, sin tocar `tareas/` a mano.
//!
//! - Solo con la tarea `en-revision` y de quien la lanza (la de otra persona
//!   se rechaza como en `pausa`).
//! - El texto: finales CRLF a LF y, si empieza por la linea `## Resultado`
//!   (quien copia la seccion entera), sin ella. Vacio despues, `rechazada
//!   motivo=resultado-vacio`; con otra linea `## ` (otra seccion, que
//!   partiria el `tarea.md`), `rechazada motivo=seccion-dentro`.
//! - El mismo texto ya publicado: `sin-cambios`. No es una fase: no anade
//!   fila de transicion. Exige red: el texto no cabe en la anotacion.

use super::operacion::Lanzada;
use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::ciclo as txt;
use crate::identidad::Quien;
use crate::tarea::EN_REVISION;

/// Nombre de la orden y de la operacion.
pub const NOMBRE: &str = "resultado";

/// Titulo de la seccion.
const SECCION: &str = "Resultado";

/// Escribir `texto` como `## Resultado` de la tarea.
#[derive(Debug)]
pub struct PonerResultado {
    pub(super) base: Lanzada,
    texto: String,
}

impl PonerResultado {
    /// `resultado` de la tarea `id` por `quien`, con el texto del fichero
    /// tal como se leyo.
    pub fn nueva(id: &str, quien: &Quien, texto: &str, ahora: u64) -> Self {
        Self {
            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
            texto: normalizar(texto),
        }
    }
}

/// CRLF a LF, sin la cabecera `## Resultado` si el texto empieza por ella y
/// sin lineas en blanco al principio ni al final.
fn normalizar(texto: &str) -> String {
    let t = texto.replace("\r\n", "\n");
    let t = t.trim_start_matches('\n');
    let sin_cabecera = match t.split_once('\n') {
        Some((primera, resto)) if primera.trim_end() == format!("## {SECCION}") => resto,
        None if t.trim_end() == format!("## {SECCION}") => "",
        _ => t,
    };
    sin_cabecera.trim_matches('\n').to_owned()
}

impl Operacion for PonerResultado {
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
        // El texto no cabe en la anotacion: sin red falla, nunca queda
        // pendiente (como `plan guardar`).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let id = &self.base.id;
        let (t, mut c) = self.base.tarea(estado, NOMBRE)?;
        if t.estado != EN_REVISION {
            return Err(por_estado(id, &t.estado, NOMBRE, &[EN_REVISION]));
        }
        if self.texto.trim().is_empty() {
            return Err(Fallo::de_tarea(
                "resultado-vacio",
                Mensaje::nuevo(&txt::RESULTADO_VACIO),
                id,
            ));
        }
        if self.texto.lines().any(|l| l.starts_with("## ")) {
            return Err(Fallo::de_tarea(
                "seccion-dentro",
                Mensaje::nuevo(&txt::SECCION_DENTRO),
                id,
            ));
        }
        let antes = t.escribir(&c);
        c.poner_seccion(SECCION, format!("## {SECCION}\n\n{}\n\n", self.texto));
        let despues = t.escribir(&c);
        if despues == antes {
            return Ok(Vec::new());
        }
        Ok(vec![Cambio::nuevo(format!("{id}/tarea.md"), despues)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{EnMemoria, ana};
    use crate::tarea::{Cuerpo, Tarea};
    use std::collections::BTreeMap;

    const T0: u64 = 1_800_000_000;

    /// Una tarea `id` en `estado` de ana, con el cuerpo de la plantilla.
    fn md(id: &str, estado: &str, asignada: bool) -> String {
        let mut t = Tarea::nueva(id, "Uno", "2026-11-01");
        t.estado = estado.to_owned();
        if asignada {
            t.asignado_a = Some(ana().asignado());
        }
        t.escribir(&Cuerpo::plantilla())
    }

    fn poner(e: &EnMemoria, id: &str, texto: &str) -> Result<Vec<Cambio>, Fallo> {
        PonerResultado::nueva(id, &ana(), texto, T0).aplicar(e)
    }

    fn motivo(r: Result<Vec<Cambio>, Fallo>) -> String {
        match r {
            Err(Fallo::Rechazada { motivo, .. }) => motivo,
            otro => format!("{otro:?}"),
        }
    }

    /// C1 de TASK-184: en `en-revision`, el `## Resultado` queda relleno con
    /// el texto (la regla de `finish`), una sola vez aunque el fichero traiga
    /// su cabecera y con CRLF; el resto del cuerpo, igual. Otro estado da
    /// `estado-no-valido`; el mismo texto, ningun cambio.
    #[test]
    fn pone_resultado_solo_en_revision() -> Result<(), String> {
        let e = EnMemoria(BTreeMap::from([
            (
                "TASK-001/tarea.md".to_owned(),
                md("TASK-001", "en-revision", true),
            ),
            (
                "TASK-002/tarea.md".to_owned(),
                md("TASK-002", "en-curso", true),
            ),
        ]));
        let cambios = poner(
            &e,
            "TASK-001",
            "## Resultado\r\n\r\nHecho: a.\r\nNo: b.\r\n",
        )
        .map_err(|f| format!("{f:?}"))?;
        assert_eq!(cambios.len(), 1);
        let texto = &cambios[0].contenido;
        let Ok(crate::tarea::Documento::Formato2(_, c)) = crate::tarea::leer(texto) else {
            return Err(format!("no es formato 2: {texto}"));
        };
        assert!(c.resultado_relleno(), "{texto}");
        assert!(
            texto.contains("\n## Resultado\n\nHecho: a.\nNo: b.\n\n"),
            "{texto}"
        );
        assert_eq!(texto.matches("## Resultado").count(), 1, "{texto}");
        assert!(!texto.contains('\r'), "{texto}");
        let original = md("TASK-001", "en-revision", true);
        let sin = |s: &str| {
            s.split("## Resultado")
                .next()
                .unwrap_or_default()
                .to_owned()
        };
        assert_eq!(sin(texto), sin(&original));
        assert!(texto.contains("\n## Transiciones"), "{texto}");
        assert_eq!(motivo(poner(&e, "TASK-002", "Hecho.")), "estado-no-valido");

        let ya = EnMemoria(BTreeMap::from([(
            "TASK-001/tarea.md".to_owned(),
            texto.clone(),
        )]));
        assert_eq!(
            poner(&ya, "TASK-001", "Hecho: a.\nNo: b.\n"),
            Ok(Vec::new())
        );
        Ok(())
    }

    /// C1 de TASK-184: vacio (o solo la cabecera) da `resultado-vacio`; con
    /// otra seccion dentro, `seccion-dentro`; la tarea de otra persona,
    /// `de-otra-persona`.
    #[test]
    fn texto_vacio_o_con_otra_seccion_se_rechaza() {
        let mut otra = Tarea::nueva("TASK-003", "Tres", "2026-11-01");
        otra.estado = "en-revision".to_owned();
        otra.asignado_a = Some(crate::tarea::Asignado::Persona {
            id: 99,
            login: "otra".to_owned(),
        });
        let e = EnMemoria(BTreeMap::from([
            (
                "TASK-001/tarea.md".to_owned(),
                md("TASK-001", "en-revision", true),
            ),
            (
                "TASK-003/tarea.md".to_owned(),
                otra.escribir(&Cuerpo::plantilla()),
            ),
        ]));
        assert_eq!(
            motivo(poner(&e, "TASK-001", "## Resultado\n\n")),
            "resultado-vacio"
        );
        assert_eq!(motivo(poner(&e, "TASK-001", " \n")), "resultado-vacio");
        assert_eq!(
            motivo(poner(&e, "TASK-001", "Hecho.\n\n## Otra\n\nx\n")),
            "seccion-dentro"
        );
        assert_eq!(motivo(poner(&e, "TASK-003", "Hecho.")), "de-otra-persona");
    }
}
