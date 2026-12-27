//! `tc2 ronda-extra TASK-NNN "<motivo>"` como operacion de la rama de estado
//! (TASK-261, criterio 2): anade una ronda extra de revision a `## Rondas
//! extra` con quien la autoriza, sin tocar `tareas/` a mano.
//!
//! - Solo con la tarea `en-curso` o `en-revision` (los estados de
//!   `autorrevision`).
//! - El motivo, una linea con la regla de [`super::motivo_valido`]; si no,
//!   `rechazada motivo=motivo-invalido`.
//! - La linea es `- Ronda extra autorizada por @<login> el <AAAA-MM-DD> —
//!   <motivo>`: el login sale de quien la lanza (la persona por terminal o
//!   la confirmada), nunca de un argumento, y no lleva numero de ronda (D2
//!   del plan: [`crate::hallazgos::ronda::rondas_extra`] cuenta elementos).
//! - Se anade, no reemplaza ([`crate::tarea::Cuerpo::anadir_linea`]): detras
//!   de las anteriores en `## Rondas extra`; si solo hay `## Ronda extra` (en
//!   singular, escrita a mano), en esa; sin ninguna, crea `## Rondas extra`.
//! - Por `--confirmar so`, la version confirmada de la tarea con el motivo
//!   ([`super::operacion::exigir_version`]).
//!
//! No es una fase: sin fila de transicion. Commit normal (D4 del plan). Exige
//! red y nunca queda pendiente. Quien puede lanzarla (la persona) lo pide la
//! orden, no la operacion.

use super::operacion::{Lanzada, MOTIVO_MAX, exigir_version, motivo_valido};
use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado, tarea_de};
use crate::fecha::instante;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::ciclo as txt;
use crate::identidad::Quien;
use crate::tarea::{EN_CURSO, EN_REVISION, RONDA_EXTRA, RONDAS_EXTRA};

/// Nombre de la orden y de la operacion.
pub const NOMBRE: &str = "ronda-extra";

/// Anotar una ronda extra de revision en la tarea `id`.
#[derive(Debug)]
pub struct AnotarRondaExtra {
    pub(super) base: Lanzada,
    /// Login de quien la autoriza (el de quien la lanza).
    login: String,
    motivo: String,
    /// La version que confirmo la persona (`--confirmar so`); por terminal,
    /// ninguna.
    version: Option<String>,
}

impl AnotarRondaExtra {
    /// Ronda extra de la tarea `id` autorizada por `quien` en el instante
    /// `ahora` (segundos desde 1970, UTC), con `motivo` (sin los espacios de
    /// alrededor).
    pub fn nueva(id: &str, quien: &Quien, motivo: &str, ahora: u64) -> Self {
        Self {
            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
            login: quien.cuenta().login.clone(),
            motivo: motivo.trim().to_owned(),
            version: None,
        }
    }

    /// Solo se escribe si la version de la tarea con [`Self::confirmado`]
    /// es `version`, la que confirmo la persona.
    #[must_use]
    pub fn con_version(mut self, version: Option<&str>) -> Self {
        self.version = version.map(str::to_owned);
        self
    }

    /// Lo que se confirma por `--confirmar so`: el motivo (el login lo ata
    /// la propia confirmacion y la fecha, el reloj).
    pub fn confirmado(&self) -> &str {
        &self.motivo
    }

    /// La linea que se anade.
    fn linea(&self) -> String {
        let fecha = instante(self.base.ahora);
        format!(
            "- Ronda extra autorizada por @{} el {} — {}",
            self.login,
            fecha.get(..10).unwrap_or_default(),
            self.motivo
        )
    }
}

impl Operacion for AnotarRondaExtra {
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
        // El motivo no cabe en la anotacion: sin red falla, nunca queda
        // pendiente (como `autorrevision`).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let id = self.base.id.as_str();
        let (t, mut cuerpo) = tarea_de(estado, id)?;
        if t.estado != EN_CURSO && t.estado != EN_REVISION {
            return Err(por_estado(id, &t.estado, NOMBRE, &[EN_CURSO, EN_REVISION]));
        }
        if !motivo_valido(&self.motivo) {
            return Err(Fallo::de_tarea(
                "motivo-invalido",
                Mensaje::nuevo(&txt::MOTIVO_RONDA_INVALIDO).con("max", MOTIVO_MAX.to_string()),
                id,
            ));
        }
        exigir_version(estado, (id, NOMBRE), self.version.as_deref(), &self.motivo)?;
        let titulo =
            if cuerpo.seccion(RONDAS_EXTRA).is_none() && cuerpo.seccion(RONDA_EXTRA).is_some() {
                RONDA_EXTRA
            } else {
                RONDAS_EXTRA
            };
        cuerpo.anadir_linea(titulo, &self.linea());
        Ok(self.base.reescribir(t, &cuerpo))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{AHORA, EnMemoria, Extra, ana, cuenta, estado, md, motivo, texto};
    use crate::hallazgos::ronda::rondas_extra;
    use crate::tarea::{Cuerpo, Documento};

    const LINEA: &str = "- Ronda extra autorizada por @ana el 2026-11-17 — falta el caso CRLF";

    /// La TASK-001 en `est` con `seccion` (texto entero) antes de
    /// `## Transiciones`.
    fn con(est: &str, seccion: &str) -> EnMemoria {
        let base = md("TASK-001", est, Some(ana().asignado()), Extra::default());
        estado(&[(
            "TASK-001",
            base.replace("## Transiciones", &format!("{seccion}## Transiciones")),
        )])
    }

    fn anotar(e: &EnMemoria, quien: &Quien, m: &str) -> Result<Vec<Cambio>, Fallo> {
        AnotarRondaExtra::nueva("TASK-001", quien, m, AHORA).aplicar(e)
    }

    fn cuerpo_de(md: &str) -> Result<Cuerpo, String> {
        match crate::tarea::leer(md) {
            Ok(Documento::Formato2(_, c)) => Ok(c),
            otro => Err(format!("{otro:?}")),
        }
    }

    /// Criterio 2 de TASK-261: con `## Rondas extra` (CRLF) anade la linea
    /// detras de las anteriores sin borrarlas y `rondas_extra` sube en 1; sin
    /// seccion la crea antes de `## Transiciones`; con solo `## Ronda extra`
    /// anade en esa; el login es el de quien la lanza.
    #[test]
    fn anade_la_linea_con_quien_la_autoriza() -> Result<(), String> {
        let previa = "## Rondas extra\r\n\r\n- la de antes\r\n\r\n";
        let e = con("en-revision", previa);
        let antes = rondas_extra(&cuerpo_de(&e.0["TASK-001/tarea.md"])?);
        let nuevo = texto(&anotar(&e, &ana(), " falta el caso CRLF "));
        assert!(
            nuevo.contains(&format!(
                "## Rondas extra\r\n\r\n- la de antes\r\n{LINEA}\r\n\r\n## Transiciones"
            )),
            "{nuevo}"
        );
        assert_eq!(rondas_extra(&cuerpo_de(&nuevo)?), antes + 1);

        let nuevo = texto(&anotar(&con("en-curso", ""), &ana(), "falta el caso CRLF"));
        assert!(
            nuevo.contains(&format!("\n## Rondas extra\n\n{LINEA}\n\n## Transiciones")),
            "{nuevo}"
        );

        let singular = con("en-curso", "## Ronda extra\n\n- a mano\n\n");
        let nuevo = texto(&anotar(&singular, &ana(), "falta el caso CRLF"));
        assert!(
            nuevo.contains(&format!("## Ronda extra\n\n- a mano\n{LINEA}\n\n")),
            "{nuevo}"
        );
        assert!(!nuevo.contains("## Rondas extra"), "{nuevo}");

        let luis = Quien::Persona(cuenta(9, "luis"));
        let nuevo = texto(&anotar(&con("en-curso", ""), &luis, "otra"));
        assert!(
            nuevo.contains("- Ronda extra autorizada por @luis el 2026-11-17 — otra"),
            "{nuevo}"
        );
        Ok(())
    }

    /// Criterio 2 de TASK-261: fuera de `en-curso` y `en-revision`,
    /// `estado-no-valido`; un motivo vacio o con salto, `motivo-invalido`;
    /// con `--confirmar so`, la tarea o el motivo cambiados,
    /// `version-cambiada`; y exige red.
    #[test]
    fn rechaza_estado_motivo_y_version() {
        assert_eq!(
            motivo(&anotar(&con("planificada", ""), &ana(), "x")),
            Some("estado-no-valido")
        );
        let e = con("en-curso", "");
        for malo in ["", "   ", "uno\ndos", "tab\tdentro"] {
            assert_eq!(
                motivo(&anotar(&e, &ana(), malo)),
                Some("motivo-invalido"),
                "{malo:?}"
            );
        }
        let md = e.0["TASK-001/tarea.md"].clone();
        let op =
            |v: &str| AnotarRondaExtra::nueva("TASK-001", &ana(), "x", AHORA).con_version(Some(v));
        let buena = super::super::operacion::version_de_tarea(Some(&md), "x");
        assert!(op(&buena).aplicar(&e).is_ok_and(|c| c.len() == 1));
        for mala in [
            super::super::operacion::version_de_tarea(Some(&md), "y"),
            super::super::operacion::version_de_tarea(Some("otra"), "x"),
        ] {
            assert_eq!(motivo(&op(&mala).aplicar(&e)), Some("version-cambiada"));
        }
        assert!(AnotarRondaExtra::nueva("TASK-001", &ana(), "x", AHORA).exige_red());
    }
}
