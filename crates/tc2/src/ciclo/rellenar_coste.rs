//! `tc2 rellenar-coste [--simular]` como operacion de la rama de estado
//! (TASK-294): rellena el coste de las tareas terminadas sin el, con los
//! subagentes de sus transcripciones de Claude Code, como lo hace `finish`
//! desde TASK-262 ([`crate::transcripcion::agentes_de_tarea`] y
//! [`crate::tarea::anotar_agentes`]). No hay logica nueva de coste.
//!
//! - Candidata: `terminada`, con `tokens_diseno`, `tokens_implementacion` y
//!   `tokens_revision` a null (D3; verificacion y operaciones git no
//!   cuentan) y con una fila `finish` con instante ([`instante_de_cierre`]).
//! - Los subagentes se leen antes de la transaccion ([`leer`]), hasta el
//!   instante del ultimo `finish` de cada tarea (D4), y las filas de
//!   `## Coste` llevan esa fecha.
//! - Una sola operacion para todas, en un solo commit (D2), sin fila de
//!   transicion ni `actualizado` (D5, como `modelos`). En `aplicar` se
//!   vuelve a comprobar cada tarea sobre el estado fresco: la que cambio se
//!   salta y se nombra en `omitidas=`. Repetir no escribe nada.
//! - Una tarea sin subagentes legibles queda en null y se nombra en
//!   `sin-agentes=`: nunca se inventa una cifra. Exige red.

use std::cell::RefCell;
use std::path::Path;

use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, de_otra_persona};
use crate::fecha::instante;
use crate::i18n::catalogo::ciclo as txt;
use crate::tarea::{Asignado, Cuerpo, Documento, TERMINADA, Tarea, anotar_agentes};
use crate::transcripcion::{Agente, agentes_de_tarea};

use super::TERMINAR;

/// Nombre de la orden y de la operacion.
pub const NOMBRE: &str = "rellenar-coste";

/// Opcion que lee y cuenta sin escribir nada.
pub const OPCION_SIMULAR: &str = "--simular";

/// Motivo del rechazo de una tarea de otra persona.
const AJENA: (&str, &crate::i18n::Texto) = ("de-otra-persona", &txt::DE_OTRA_PERSONA);

/// Instante (segundos UTC) de la ultima fila `finish` con instante de
/// `## Transiciones`; `None` si no hay ninguna.
fn instante_de_cierre(cuerpo: &Cuerpo) -> Option<i64> {
    cuerpo
        .transiciones()
        .iter()
        .rev()
        .filter(|f| f.fase == TERMINAR)
        .find_map(|f| f.fecha)
}

/// Sin coste (D3): las tres primeras fases de tokens a null.
fn sin_coste(t: &Tarea) -> bool {
    t.tokens_por_fase()[..3].iter().all(Option::is_none)
}

/// El instante de cierre de `t` si es candidata: terminada, sin coste y
/// con un `finish` con instante.
fn cierre_de_candidata(t: &Tarea, cuerpo: &Cuerpo) -> Option<i64> {
    (t.estado == TERMINADA && sin_coste(t))
        .then(|| instante_de_cierre(cuerpo))
        .flatten()
}

/// Si la lleva otra persona que `quien` ([`de_otra_persona`]).
fn es_ajena(id: &str, t: &Tarea, quien: &Asignado) -> bool {
    de_otra_persona(id, t.asignado_a.as_ref(), quien, NOMBRE, AJENA).is_some()
}

/// Una tarea candidata con sus subagentes leidos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidata {
    /// Su ID (la carpeta de su `tarea.md`).
    pub id: String,
    /// Sus subagentes hasta el cierre; vacio si no se leyo ninguno.
    pub agentes: Vec<Agente>,
}

/// Lo leido antes de la transaccion.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Lectura {
    /// Las candidatas de quien la lanza, en orden de ID.
    pub candidatas: Vec<Candidata>,
    /// Las candidatas de otra persona, que no se tocan.
    pub ajenas: Vec<String>,
}

impl Lectura {
    /// Cuantas candidatas hay, tambien las ajenas.
    pub fn total(&self) -> usize {
        self.candidatas.len() + self.ajenas.len()
    }

    /// Las candidatas con algun subagente.
    pub fn con_agentes(&self) -> Vec<Candidata> {
        self.candidatas
            .iter()
            .filter(|c| !c.agentes.is_empty())
            .cloned()
            .collect()
    }

    /// Las candidatas sin ningun subagente legible.
    pub fn sin_agentes(&self) -> Vec<String> {
        self.candidatas
            .iter()
            .filter(|c| c.agentes.is_empty())
            .map(|c| c.id.clone())
            .collect()
    }
}

/// Las candidatas de `estado` ([`cierre_de_candidata`]) de `quien`, con sus
/// subagentes en `claude` (la carpeta de Claude Code; sin ella, ninguno)
/// arrancados dentro de `raiz` (el principal) hasta su cierre. Las de otra
/// persona van aparte; las de formato 1 o ilegibles no son candidatas.
pub fn leer(
    estado: &dyn Estado,
    quien: &Asignado,
    claude: Option<&Path>,
    raiz: &Path,
) -> Result<Lectura, Fallo> {
    let mut l = Lectura::default();
    for (ruta, leida) in crate::estado::tareas(estado, &estado.rutas())? {
        let Ok(Documento::Formato2(t, cuerpo)) = leida else {
            continue;
        };
        let Some(id) = ruta.split_once('/').map(|(id, _)| id.to_owned()) else {
            continue;
        };
        let Some(cierre) = cierre_de_candidata(&t, &cuerpo) else {
            continue;
        };
        if es_ajena(&id, &t, quien) {
            l.ajenas.push(id);
            continue;
        }
        let hasta_ms = cierre.saturating_mul(1000);
        let agentes = claude
            .map(|c| agentes_de_tarea(c, raiz, &id, &cuerpo, hasta_ms))
            .unwrap_or_default();
        l.candidatas.push(Candidata { id, agentes });
    }
    Ok(l)
}

/// Lo que hizo el ultimo intento de [`RellenarCoste::aplicar`].
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Hecho {
    /// Las tareas rellenadas, en orden.
    pub rellenadas: Vec<String>,
    /// Cuantas filas `agente:` se anotaron en total.
    pub agentes: usize,
    /// Las que se saltaron, `<id>:<motivo>`.
    pub omitidas: Vec<String>,
}

/// Rellenar el coste de las candidatas con sus subagentes.
#[derive(Debug)]
pub struct RellenarCoste {
    asignado: Asignado,
    tareas: Vec<Candidata>,
    hecho: RefCell<Hecho>,
}

impl RellenarCoste {
    /// Por `asignado` (quien la lanza), con las candidatas que tienen
    /// subagentes ([`Lectura::con_agentes`]).
    pub fn nueva(asignado: Asignado, tareas: Vec<Candidata>) -> Self {
        Self {
            asignado,
            tareas,
            hecho: RefCell::new(Hecho::default()),
        }
    }

    /// Lo que hizo el ultimo intento.
    pub fn hecho(&self) -> Hecho {
        self.hecho.borrow().clone()
    }

    /// El `tarea.md` de `c` con sus subagentes anotados, o el motivo por el
    /// que se salta; `Ok(None)` si ya estaban todos. Un fallo de git sale
    /// como [`Fallo::Error`].
    fn rellenar(
        &self,
        estado: &dyn Estado,
        c: &Candidata,
    ) -> Result<Result<Option<(Cambio, usize)>, String>, Fallo> {
        let (mut t, mut cuerpo) = match crate::estado::tarea_de(estado, &c.id) {
            Ok(x) => x,
            Err(Fallo::Rechazada { motivo, .. }) => return Ok(Err(motivo)),
            Err(e) => return Err(e),
        };
        let Some(cierre) = cierre_de_candidata(&t, &cuerpo) else {
            return Ok(Err("cambiada".to_owned()));
        };
        if es_ajena(&c.id, &t, &self.asignado) {
            return Ok(Err(AJENA.0.to_owned()));
        }
        let fecha = instante(u64::try_from(cierre).unwrap_or(0));
        match anotar_agentes(&mut t, &mut cuerpo, &fecha, &c.agentes) {
            Ok(0) => Ok(Ok(None)),
            Ok(n) => Ok(Ok(Some((
                Cambio::nuevo(format!("{}/tarea.md", c.id), t.escribir(&cuerpo)),
                n,
            )))),
            Err(m) => Ok(Err(m.to_owned())),
        }
    }
}

impl Operacion for RellenarCoste {
    fn nombre(&self) -> &str {
        NOMBRE
    }

    fn anotacion(&self) -> String {
        let ids: Vec<&str> = self.tareas.iter().map(|c| c.id.as_str()).collect();
        AnotacionConDueno {
            orden: NOMBRE,
            id: &ids.join(","),
            asignado: self.asignado.clone(),
            resto: None,
        }
        .escribir()
    }

    fn exige_red(&self) -> bool {
        // Los subagentes no caben en la anotacion: sin red falla, nunca
        // queda pendiente (como `modelos`).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let mut hecho = Hecho::default();
        let mut cambios = Vec::new();
        for c in &self.tareas {
            match self.rellenar(estado, c)? {
                Ok(Some((cambio, n))) => {
                    cambios.push(cambio);
                    hecho.rellenadas.push(c.id.clone());
                    hecho.agentes += n;
                }
                Ok(None) => {}
                Err(motivo) => hecho.omitidas.push(format!("{}:{motivo}", c.id)),
            }
        }
        *self.hecho.borrow_mut() = hecho;
        Ok(cambios)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{EnMemoria, Extra, ana, cuenta, estado, md};
    use crate::identidad::Quien;
    use crate::tarea::Uso;
    use crate::transcripcion::tests::subagente;

    const INICIO: &str = "2026-12-01T10:00:00Z";
    const CIERRE: &str = "2026-12-01T13:00:00Z";

    /// Un `tarea.md` con ese estado y asignado, un `start` en [`INICIO`],
    /// una `review` a las 12:00 y, si `cerrada`, un `finish` en [`CIERRE`].
    fn tarea(id: &str, estado_: &str, asignado: Option<Asignado>, cerrada: bool) -> String {
        let mut s = md(id, estado_, asignado, Extra::default());
        let fila =
            |fecha: &str, fase: &str| format!("| {fecha} | {fase} | manual | persona | 0.1 |\n");
        s += &fila(INICIO, "start");
        s += &fila("2026-12-01T12:00:00Z", "review");
        if cerrada {
            s += &fila(CIERRE, TERMINAR);
        }
        s
    }

    fn agente(id: &str, uso: [u64; 4]) -> Agente {
        Agente {
            id: id.to_owned(),
            fase: "revision",
            uso: Uso::de_campos(uso),
            modelo: Some("claude-opus-5-5".to_owned()),
        }
    }

    fn candidata(id: &str, agentes: &[Agente]) -> Candidata {
        Candidata {
            id: id.to_owned(),
            agentes: agentes.to_vec(),
        }
    }

    fn lee(texto: &str) -> Result<(Tarea, Cuerpo), String> {
        match crate::tarea::leer(texto).map_err(|e| format!("{e:?}"))? {
            Documento::Formato2(t, c) => Ok((t, c)),
            Documento::Formato1(..) => Err("formato 1".to_owned()),
        }
    }

    /// T1 de TASK-294 (criterio 1): de cuatro tareas, solo se rellena A
    /// (terminada y sin coste), con la fecha de su `finish`, sin fila de
    /// transicion ni `actualizado` nuevo; B (con `tokens_revision`) y C (en
    /// revision) no cambian; D (de otra persona) sale en `ajenas` al leer
    /// y, si se cuela, en `omitidas` al aplicar. Reaplicar no escribe nada.
    #[test]
    fn rellena_solo_terminadas_sin_coste_y_es_idempotente() -> Result<(), String> {
        let yo = ana().asignado();
        let beto = Asignado::persona(9, "beto");
        let b = tarea("TASK-002", TERMINADA, Some(yo.clone()), true).replacen(
            "tokens_revision: null",
            "tokens_revision: 5",
            1,
        );
        assert!(b.contains("tokens_revision: 5"), "{b}");
        let e = estado(&[
            (
                "TASK-001",
                tarea("TASK-001", TERMINADA, Some(yo.clone()), true),
            ),
            ("TASK-002", b.clone()),
            (
                "TASK-003",
                tarea("TASK-003", "en-revision", Some(yo.clone()), false),
            ),
            ("TASK-004", tarea("TASK-004", TERMINADA, beto, true)),
        ]);
        let l = leer(&e, &yo, None, Path::new(".")).map_err(|f| format!("{f:?}"))?;
        assert_eq!(l.candidatas, vec![candidata("TASK-001", &[])]);
        assert_eq!(l.ajenas, vec!["TASK-004".to_owned()]);
        assert_eq!(l.total(), 2);
        assert_eq!(l.sin_agentes(), vec!["TASK-001".to_owned()]);

        let a1 = agente("a1", [1, 2, 3, 4]);
        let todas: Vec<Candidata> = ["TASK-001", "TASK-002", "TASK-003", "TASK-004"]
            .iter()
            .map(|id| candidata(id, std::slice::from_ref(&a1)))
            .collect();
        let op = RellenarCoste::nueva(yo.clone(), todas.clone());
        let cambios = op.aplicar(&e).map_err(|f| format!("{f:?}"))?;
        assert_eq!(
            cambios.iter().map(|c| c.ruta.as_str()).collect::<Vec<_>>(),
            ["TASK-001/tarea.md"]
        );
        let hecho = op.hecho();
        assert_eq!(hecho.rellenadas, ["TASK-001"]);
        assert_eq!(hecho.agentes, 1);
        assert_eq!(
            hecho.omitidas,
            [
                "TASK-002:cambiada",
                "TASK-003:cambiada",
                "TASK-004:de-otra-persona"
            ]
        );
        let texto = cambios[0].contenido.clone();
        let (t, c) = lee(&texto)?;
        assert_eq!(t.tokens_revision, Some(10));
        assert_eq!(t.tokens_diseno, None);
        assert_eq!(t.actualizado, "2026-11-01");
        assert!(
            texto.contains(&format!(
                "| {CIERRE} | revision | agente:a1 | 1 | 2 | 3 | 4 | - | 10 | - | - |\n"
            )),
            "{texto}"
        );
        assert!(
            texto.contains("| agente:a1 | claude-opus-5-5 |\n"),
            "{texto}"
        );
        assert_eq!(c.transiciones().len(), 3);

        // Reaplicada sobre el resultado: A ya tiene coste.
        let mut tras = e.0.clone();
        tras.insert("TASK-001/tarea.md".to_owned(), texto);
        let otra = RellenarCoste::nueva(yo.clone(), todas);
        assert_eq!(
            otra.aplicar(&EnMemoria(tras.clone())).map(|c| c.len()),
            Ok(0)
        );
        let l = leer(&EnMemoria(tras), &yo, None, Path::new(".")).map_err(|f| format!("{f:?}"))?;
        assert!(l.candidatas.is_empty(), "{l:?}");
        // B sigue igual que antes.
        assert_eq!(e.0.get("TASK-002/tarea.md"), Some(&b));
        Ok(())
    }

    /// T2 de TASK-294 (D4): con transcripciones sinteticas, cuenta el
    /// subagente arrancado antes del `finish` y no el de despues; la tarea
    /// con tokens no es candidata y una terminada sin `finish` con instante
    /// tampoco.
    #[test]
    fn candidatas_y_agentes_hasta_el_cierre() -> Result<(), Box<dyn std::error::Error>> {
        let dir = crate::git::prueba::carpeta("t294-candidatas")?;
        let (config, raiz) = (dir.join("claude"), dir.join("repo"));
        std::fs::create_dir_all(&raiz)?;
        let opus = "claude-opus-5-5";
        subagente(
            &config,
            ("p", "antes"),
            Some("Revisar la TASK-001"),
            ("2026-12-01T12:30:00Z", &raiz),
            ([0, 0, 0, 7], opus),
        )?;
        subagente(
            &config,
            ("p", "despues"),
            Some("Revisar la TASK-001"),
            ("2026-12-01T13:00:01Z", &raiz),
            ([0, 0, 0, 900], opus),
        )?;
        subagente(
            &config,
            ("p", "otra"),
            Some("Revisar la TASK-002"),
            ("2026-12-01T12:30:00Z", &raiz),
            ([0, 0, 0, 50], opus),
        )?;
        let yo = Quien::Agente(cuenta(7, "ana")).asignado();
        let con_tokens = tarea("TASK-002", TERMINADA, Some(yo.clone()), true).replacen(
            "tokens_diseno: null",
            "tokens_diseno: 1",
            1,
        );
        let e = estado(&[
            (
                "TASK-001",
                tarea("TASK-001", TERMINADA, Some(yo.clone()), true),
            ),
            ("TASK-002", con_tokens),
            (
                "TASK-003",
                tarea("TASK-003", TERMINADA, Some(yo.clone()), false),
            ),
        ]);
        let l = leer(&e, &yo, Some(&config), &raiz).map_err(|f| format!("{f:?}"))?;
        let ids: Vec<(&str, Vec<&str>)> = l
            .candidatas
            .iter()
            .map(|c| {
                (
                    c.id.as_str(),
                    c.agentes.iter().map(|a| a.id.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(ids, vec![("TASK-001", vec!["antes"])]);
        assert_eq!(l.candidatas[0].agentes[0].fase, "revision");
        assert!(l.ajenas.is_empty());
        Ok(())
    }
}
