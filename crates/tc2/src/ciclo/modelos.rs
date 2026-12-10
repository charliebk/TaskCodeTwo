//! `tc2 modelos TASK-NNN` como operacion de la rama de estado (TASK-185a):
//! anota en `## Modelos` el modelo que uso cada fuente de `## Coste`
//! (`agente:<id>` o `sesion:<id>`), leido de su transcripcion de Claude
//! Code ([`crate::transcripcion::modelo_de`]).
//!
//! - Solo con la tarea abierta ([`ABIERTOS`]) y de quien la lanza.
//! - Las transcripciones se leen antes de la transaccion ([`leer_modelos`]);
//!   la operacion solo anade las filas de las fuentes que siguen en
//!   `## Coste` y aun no tienen modelo: repetir no escribe nada.
//! - Una fuente cuya transcripcion no esta (Claude Code borra las viejas) no
//!   se anota: la orden la nombra en `sin-modelo=`, nunca inventa el modelo.
//!   Exige red, como `resultado`.

use std::collections::BTreeMap;
use std::path::Path;

use super::operacion::Lanzada;
use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado};
use crate::identidad::Quien;
use crate::tarea::{ABIERTOS, Cuerpo, PREFIJO_AGENTE, PREFIJO_SESION};
use crate::transcripcion::{modelo_de, ruta_de_agente, ruta_de_sesion, sesion_valida};

/// Nombre de la orden y de la operacion.
pub const NOMBRE: &str = "modelos";

/// Los modelos de las fuentes de `## Coste` de `cuerpo` que aun no tienen
/// fila en `## Modelos`, leidos de sus transcripciones en `claude` (la
/// carpeta de Claude Code), y las fuentes cuyo modelo no se pudo leer.
pub fn leer_modelos(
    cuerpo: &Cuerpo,
    claude: Option<&Path>,
) -> (BTreeMap<String, String>, Vec<String>) {
    let ya = cuerpo.modelos();
    let mut hallados = BTreeMap::new();
    let mut faltan = Vec::new();
    for fuente in cuerpo.fuentes_de_coste() {
        if ya.contains_key(&fuente) {
            continue;
        }
        let ruta = claude.and_then(|c| {
            if let Some(id) = fuente.strip_prefix(PREFIJO_AGENTE) {
                ruta_de_agente(c, id).ok()
            } else {
                fuente
                    .strip_prefix(PREFIJO_SESION)
                    .filter(|id| sesion_valida(id))
                    .and_then(|id| ruta_de_sesion(c, id).ok())
            }
        });
        let modelo = ruta
            .and_then(|r| std::fs::read(r).ok())
            .and_then(|b| modelo_de(&String::from_utf8_lossy(&b)));
        match modelo {
            Some(m) => {
                hallados.insert(fuente, m);
            }
            None => faltan.push(fuente),
        }
    }
    (hallados, faltan)
}

/// Anadir a `## Modelos` los modelos leidos.
#[derive(Debug)]
pub struct AnotarModelos {
    pub(super) base: Lanzada,
    modelos: BTreeMap<String, String>,
}

impl AnotarModelos {
    /// `modelos` de la tarea `id` por `quien`, con lo leido de las
    /// transcripciones.
    pub fn nueva(id: &str, quien: &Quien, modelos: BTreeMap<String, String>, ahora: u64) -> Self {
        Self {
            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
            modelos,
        }
    }
}

impl Operacion for AnotarModelos {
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
        // Los modelos no caben en la anotacion: sin red falla, nunca queda
        // pendiente (como `resultado`).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let id = &self.base.id;
        let (t, mut c) = self.base.tarea(estado, NOMBRE)?;
        if !ABIERTOS.contains(&t.estado.as_str()) {
            return Err(por_estado(id, &t.estado, NOMBRE, &ABIERTOS));
        }
        // Solo fuentes que siguen en `## Coste` (la tarea pudo cambiar entre
        // la lectura de las transcripciones y la transaccion).
        let fuentes = c.fuentes_de_coste();
        let nuevos: BTreeMap<String, String> = self
            .modelos
            .iter()
            .filter(|(f, _)| fuentes.contains(f))
            .map(|(f, m)| (f.clone(), m.clone()))
            .collect();
        if c.anadir_modelos(&nuevos) == 0 {
            return Ok(Vec::new());
        }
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

    const COSTE: &str = "## Coste\n\n| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n|---|---|---|---|---|---|---|---|---|---|---|\n| 2026-12-10T10:00:00Z | revision | agente:a1 | 1 | 1 | 1 | 1 | - | 4 | 1 | - |\n| 2026-12-10T11:00:00Z | implementacion | sesion:s1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n| 2026-12-10T12:00:00Z | revision | agente:a2 | 1 | 1 | 1 | 1 | - | 4 | 1 | - |\n| 2026-12-10T13:00:00Z | implementacion | sesion:../p/s1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n";

    fn tarea(estado_: &str) -> String {
        let base = md(
            "TASK-001",
            estado_,
            Some(ana().asignado()),
            Extra::default(),
        );
        format!("{}\n{COSTE}", base.trim_end())
    }

    fn cuerpo_de(texto: &str) -> Result<Cuerpo, String> {
        match crate::tarea::leer(texto).map_err(|e| format!("{e:?}"))? {
            crate::tarea::Documento::Formato1(_, c) | crate::tarea::Documento::Formato2(_, c) => {
                Ok(c)
            }
        }
    }

    /// Una linea de asistente con modelo.
    fn linea(modelo: &str) -> String {
        format!(
            "{{\"type\":\"assistant\",\"message\":{{\"id\":\"x\",\"model\":\"{modelo}\",\"usage\":{{\"output_tokens\":3}}}}}}\n"
        )
    }

    /// C2 de TASK-185a: lee el modelo de un agente y de una sesion de sus
    /// transcripciones; la fuente sin transcripcion se nombra y no se
    /// inventa; una fuente que ya tiene fila no se vuelve a leer; sin
    /// carpeta de Claude Code, faltan todas.
    #[test]
    fn leer_modelos_de_las_transcripciones() -> Result<(), Box<dyn std::error::Error>> {
        let dir = crate::git::prueba::carpeta("modelos-leer")?;
        let sesion = dir.join("projects").join("p");
        let sub = sesion.join("s0").join("subagents");
        std::fs::create_dir_all(&sub)?;
        std::fs::write(sub.join("agent-a1.jsonl"), linea("claude-sonnet-5-5"))?;
        std::fs::write(sesion.join("s1.jsonl"), linea("claude-opus-5-5"))?;
        let c = cuerpo_de(&tarea("en-curso"))?;
        let (hallados, faltan) = leer_modelos(&c, Some(&dir));
        assert_eq!(
            hallados.into_iter().collect::<Vec<_>>(),
            vec![
                ("agente:a1".to_owned(), "claude-sonnet-5-5".to_owned()),
                ("sesion:s1".to_owned(), "claude-opus-5-5".to_owned()),
            ]
        );
        // MEN-2 de la ronda 1: un id de sesion con ruta no se compone (no
        // sale de `projects/<proyecto>/`): queda sin modelo.
        assert_eq!(
            faltan,
            vec!["agente:a2".to_owned(), "sesion:../p/s1".to_owned()]
        );
        let mut con = c.clone();
        con.anadir_modelos(&BTreeMap::from([(
            "agente:a1".to_owned(),
            "claude-haiku-5-5".to_owned(),
        )]));
        let (hallados, _) = leer_modelos(&con, Some(&dir));
        assert!(!hallados.contains_key("agente:a1"));
        let (hallados, faltan) = leer_modelos(&c, None);
        assert!(hallados.is_empty());
        assert_eq!(faltan.len(), 4);
        Ok(())
    }

    fn anotar(e: &EnMemoria, modelos: &[(&str, &str)]) -> Result<Vec<Cambio>, Fallo> {
        let m = modelos
            .iter()
            .map(|(f, x)| ((*f).to_owned(), (*x).to_owned()))
            .collect();
        AnotarModelos::nueva("TASK-001", &ana(), m, AHORA).aplicar(e)
    }

    /// C2 de TASK-185a: la operacion anade solo las fuentes de `## Coste`
    /// sin fila; repetir no cambia nada; una tarea cerrada se rechaza.
    #[test]
    fn la_operacion_es_idempotente_y_solo_en_abiertas() -> Result<(), String> {
        let e = estado(&[("TASK-001", tarea("en-revision"))]);
        let c = anotar(
            &e,
            &[("agente:a1", "claude-sonnet-5-5"), ("agente:zz", "x")],
        )
        .map_err(|f| format!("{f:?}"))?;
        let texto = c.first().map(|c| c.contenido.clone()).unwrap_or_default();
        let leido = cuerpo_de(&texto)?.modelos();
        assert_eq!(
            leido.into_iter().collect::<Vec<_>>(),
            vec![("agente:a1".to_owned(), "claude-sonnet-5-5".to_owned())]
        );
        let otra = estado(&[("TASK-001", texto)]);
        assert_eq!(
            anotar(&otra, &[("agente:a1", "claude-sonnet-5-5")]).map(|c| c.len()),
            Ok(0)
        );
        let cerrada = estado(&[("TASK-001", tarea("terminada"))]);
        assert_eq!(
            motivo(&anotar(&cerrada, &[("agente:a1", "m")])),
            Some("terminada")
        );
        Ok(())
    }
}
