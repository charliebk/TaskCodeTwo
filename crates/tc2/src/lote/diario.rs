//! Diario `lotes/<nombre>.yml` de un lote en la rama de estado (ADR F1-16,
//! decision 12; F4-7 escribe `lanzado`, `empezada`, `integrada`, `parada`
//! y `pr-final`, y F4-8 `apartada`). Se escribe por el punto unico de escritura
//! ([`crate::estado::transaccion`]) con su CAS: un segundo lanzamiento con
//! el mismo nombre y otras tareas se rechaza.
//!
//! Forma: `nombre`, `desde` (el commit de `develop` del que salio la rama del
//! lote), `tareas` (el orden de `planificar`) y `eventos`, una lista de
//! mapas en flujo (JSON, que tambien es YAML). Se lee con el YAML estricto
//! del proyecto; un diario que no se entiende falla cerrado.
//!
//! [`Anotar`] con `empezada` reserva ademas la tarea para el lote: escribe
//! `base: lote/<nombre>` en su `tarea.md` (D2a de TASK-086), de donde la
//! leen `start`, `review`, `auto` y `actualizar-rama`.

use serde::{Deserialize, Serialize};

use crate::estado::{Cambio, Estado, Fallo, Operacion};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::lote as txt;
use crate::tarea::{self, EN_DISENO, PLANIFICADA};

/// Ruta del diario del lote `nombre` en la rama de estado.
pub fn ruta(nombre: &str) -> String {
    format!("lotes/{nombre}.yml")
}

/// Un evento del diario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evento {
    /// `lanzado`, `empezada`, `integrada`, `parada`, `apartada` o `pr-final`.
    pub evento: String,
    /// Instante ISO.
    pub fecha: String,
    /// La tarea, si es de una.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// El head revisado que se integro (`integrada`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha: Option<String>,
    /// El PR (`integrada`, `pr-final`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr: Option<u64>,
    /// Por que paro (`parada`) o se aparto (`apartada`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo: Option<String>,
}

impl Evento {
    /// Evento `evento` en `ahora` (segundos desde 1970).
    pub fn nuevo(evento: &str, ahora: u64) -> Self {
        Self {
            evento: evento.to_owned(),
            fecha: crate::fecha::instante(ahora),
            id: None,
            sha: None,
            pr: None,
            motivo: None,
        }
    }

    /// Con la tarea `id`.
    pub fn de(mut self, id: &str) -> Self {
        self.id = Some(id.to_owned());
        self
    }

    /// Lo que lo identifica, sin la fecha: dos iguales no se repiten.
    fn clave(&self) -> (&str, Option<&str>, Option<&str>, Option<u64>, Option<&str>) {
        (
            &self.evento,
            self.id.as_deref(),
            self.sha.as_deref(),
            self.pr,
            self.motivo.as_deref(),
        )
    }
}

/// El diario leido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diario {
    /// Nombre del lote.
    pub nombre: String,
    /// Commit de `origin/develop` del que salio `lote/<nombre>`.
    pub desde: String,
    /// Las tareas del lote en su orden.
    pub tareas: Vec<String>,
    /// Los eventos, del mas antiguo al mas nuevo.
    pub eventos: Vec<Evento>,
}

impl Diario {
    /// Lee el diario de su texto; `None` si no se entiende (falla cerrado).
    pub fn de_texto(texto: &str) -> Option<Self> {
        serde_saphyr::from_str_with_options(texto, crate::yaml::opciones()).ok()
    }

    /// El texto del diario (una linea por evento).
    pub fn texto(&self) -> String {
        let mut s = format!(
            "# Diario del lote {} (tc2 lote, F4-7)\nnombre: {}\ndesde: {}\ntareas: {}\neventos:\n",
            self.nombre,
            json(&self.nombre),
            json(&self.desde),
            json(&self.tareas),
        );
        for e in &self.eventos {
            s.push_str("  - ");
            s.push_str(&json(e));
            s.push('\n');
        }
        s
    }

    /// `(id, dato)` de los eventos `clase` que tienen ambos, en orden.
    fn de_clase<'d>(
        &'d self,
        clase: &str,
        dato: fn(&Evento) -> Option<&str>,
    ) -> Vec<(&'d str, &'d str)> {
        self.eventos
            .iter()
            .filter(|e| e.evento == clase)
            .filter_map(|e| Some((e.id.as_deref()?, dato(e)?)))
            .collect()
    }

    /// Los IDs de `pares`, en orden.
    fn ids(pares: &[(&str, &str)]) -> Vec<String> {
        pares.iter().map(|(id, _)| (*id).to_owned()).collect()
    }

    /// Las tareas integradas segun el diario, con su sha, en orden.
    pub fn integradas(&self) -> Vec<(&str, &str)> {
        self.de_clase(INTEGRADA, |e| e.sha.as_deref())
    }

    /// Los IDs de las integradas segun el diario, en orden.
    pub fn ids_integradas(&self) -> Vec<String> {
        Self::ids(&self.integradas())
    }

    /// Las tareas apartadas segun el diario, con su motivo, en orden.
    pub fn apartadas(&self) -> Vec<(&str, &str)> {
        self.de_clase(APARTADA, |e| e.motivo.as_deref())
    }

    /// Los IDs de las apartadas segun el diario, en orden.
    pub fn ids_apartadas(&self) -> Vec<String> {
        Self::ids(&self.apartadas())
    }

    /// El PR final, si se abrio.
    pub fn pr_final(&self) -> Option<u64> {
        self.eventos
            .iter()
            .rev()
            .find(|e| e.evento == PR_FINAL)
            .and_then(|e| e.pr)
    }
}

/// `v` en una linea JSON (que tambien es YAML). Cadenas, numeros, listas y
/// mapas de cadena: no falla; si fallara, `null` y la lectura lo rechaza.
fn json<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "null".to_owned())
}

/// Evento del lanzamiento.
pub const LANZADO: &str = "lanzado";
/// Evento de la reserva de una tarea para el lote.
pub const EMPEZADA: &str = "empezada";
/// Evento del merge de una tarea en `lote/<nombre>`.
pub const INTEGRADA: &str = "integrada";
/// Evento de una parada del lote.
pub const PARADA: &str = "parada";
/// Evento de una tarea apartada del lote (con `motivo`; sus dependientes,
/// con `depende-de-apartada`).
pub const APARTADA: &str = "apartada";
/// Evento del PR final contra `develop`.
pub const PR_FINAL: &str = "pr-final";

/// El diario del lote `nombre` de `estado`: `Ok(None)` si no existe; un
/// texto que no se entiende es un rechazo (no se adivina).
pub fn leer(estado: &dyn Estado, nombre: &str) -> Result<Option<Diario>, Fallo> {
    let Some(texto) = estado.leer(&ruta(nombre))? else {
        return Ok(None);
    };
    match Diario::de_texto(&texto) {
        Some(d) if d.nombre == nombre => Ok(Some(d)),
        _ => Err(Fallo::rechazada(
            "diario-ilegible",
            Mensaje::nuevo(&txt::DIARIO_ILEGIBLE).con("ruta", ruta(nombre)),
        )),
    }
}

/// Las tareas que el diario de `base` (una rama `lote/<nombre>`) da por
/// integradas: para `start` (F3-6), una dependencia integrada en el lote de
/// la tarea esta cumplida, como si estuviera terminada (la tarea sale de la
/// rama del lote, que ya la tiene). Sin lote, ninguna.
pub fn integradas_en(estado: &dyn Estado, base: Option<&str>) -> Result<Vec<String>, Fallo> {
    let Some(nombre) = base.and_then(|b| b.strip_prefix(tarea::PREFIJO_LOTE)) else {
        return Ok(Vec::new());
    };
    Ok(leer(estado, nombre)?
        .map(|d| d.ids_integradas())
        .unwrap_or_default())
}

/// Nombre de las operaciones del diario en la rama de estado.
pub const OPERACION: &str = "lote";

/// Lanza el lote: crea su diario con el evento `lanzado`. Si ya existe con
/// las mismas tareas y `desde`, nada que hacer (repetir converge); con
/// otras, `rechazada motivo=lote-ya-existe` (la reserva del nombre, CAS).
pub struct Lanzar {
    /// El diario nuevo.
    pub diario: Diario,
}

impl Lanzar {
    /// El lanzamiento de `nombre` desde `desde` con `tareas`, en `ahora`.
    pub fn nuevo(nombre: &str, desde: &str, tareas: &[String], ahora: u64) -> Self {
        Self {
            diario: Diario {
                nombre: nombre.to_owned(),
                desde: desde.to_owned(),
                tareas: tareas.to_vec(),
                eventos: vec![Evento::nuevo(LANZADO, ahora)],
            },
        }
    }
}

impl Operacion for Lanzar {
    fn nombre(&self) -> &str {
        OPERACION
    }

    fn anotacion(&self) -> String {
        format!("{OPERACION}|{}|{LANZADO}", self.diario.nombre)
    }

    fn exige_red(&self) -> bool {
        // Reserva el nombre del lote: sin red falla (D2b de F1-2).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let d = &self.diario;
        match leer(estado, &d.nombre)? {
            Some(previo) if previo.tareas == d.tareas && previo.desde == d.desde => Ok(Vec::new()),
            Some(_) => Err(Fallo::rechazada(
                "lote-ya-existe",
                Mensaje::nuevo(&txt::LOTE_YA_EXISTE).con("nombre", d.nombre.as_str()),
            )),
            None => Ok(vec![Cambio::nuevo(ruta(&d.nombre), d.texto())]),
        }
    }
}

/// Anade eventos al diario del lote en una sola transaccion (una cascada de
/// `apartada` no queda a medias), sin repetir uno igual. Con `empezada`,
/// reserva la tarea: `base: lote/<nombre>` en su `tarea.md`, solo si aun no
/// tiene rama de trabajo (`planificada` o `en-diseno`) y no es de otro lote.
pub struct Anotar {
    /// Nombre del lote.
    pub nombre: String,
    /// Los eventos, en el orden en que se anotan.
    pub eventos: Vec<Evento>,
}

impl Operacion for Anotar {
    fn nombre(&self) -> &str {
        OPERACION
    }

    fn anotacion(&self) -> String {
        let mut s = format!("{OPERACION}|{}", self.nombre);
        for e in &self.eventos {
            s.push_str(&format!("|{}|{}", e.evento, e.id.as_deref().unwrap_or("-")));
        }
        s
    }

    fn exige_red(&self) -> bool {
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let Some(mut d) = leer(estado, &self.nombre)? else {
            return Err(Fallo::rechazada(
                "sin-diario",
                Mensaje::nuevo(&txt::SIN_DIARIO).con("nombre", self.nombre.as_str()),
            ));
        };
        let mut cambios = Vec::new();
        let mut nuevos = false;
        let rama = format!("{}{}", tarea::PREFIJO_LOTE, d.nombre);
        for evento in &self.eventos {
            if evento.evento == EMPEZADA
                && let Some(id) = evento.id.as_deref()
                && let Some(c) = reservar(estado, id, &rama)?
            {
                cambios.push(c);
            }
            // Un evento igual al ultimo de su clase no se repite (repetir la
            // orden converge).
            let repetido = d
                .eventos
                .iter()
                .rev()
                .find(|e| e.evento == evento.evento && e.id == evento.id)
                .is_some_and(|e| e.clave() == evento.clave());
            if !repetido {
                d.eventos.push(evento.clone());
                nuevos = true;
            }
        }
        if nuevos {
            cambios.push(Cambio::nuevo(ruta(&d.nombre), d.texto()));
        }
        Ok(cambios)
    }
}

/// `base: <rama>` en el `tarea.md` de `id`, o nada si ya la tiene.
fn reservar(estado: &dyn Estado, id: &str, rama: &str) -> Result<Option<Cambio>, Fallo> {
    let (mut t, cuerpo) = crate::estado::tarea_de(estado, id)?;
    match t.base.as_deref() {
        Some(b) if b == rama => return Ok(None),
        Some(_) => {
            return Err(Fallo::de_tarea(
                "de-otro-lote",
                Mensaje::nuevo(&txt::DE_OTRO_LOTE),
                id,
            ));
        }
        None => {}
    }
    if ![PLANIFICADA, EN_DISENO].contains(&t.estado.as_str()) {
        return Err(Fallo::de_tarea(
            "empezada-fuera",
            Mensaje::nuevo(&txt::EMPEZADA_FUERA),
            id,
        ));
    }
    t.base = Some(rama.to_owned());
    Ok(Some(Cambio::nuevo(
        format!("{id}/tarea.md"),
        t.escribir(&cuerpo),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// El diario se escribe en una linea por evento y se vuelve a leer igual.
    #[test]
    fn ida_y_vuelta() {
        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &["TASK-001".to_owned()], 0).diario;
        let mut e = Evento::nuevo(INTEGRADA, 60).de("TASK-001");
        e.sha = Some("b".repeat(40));
        e.pr = Some(12);
        d.eventos.push(e);
        let texto = d.texto();
        assert!(texto.contains("\n  - {\"evento\":\"integrada\""), "{texto}");
        assert_eq!(Diario::de_texto(&texto), Some(d.clone()));
        assert_eq!(d.integradas(), [("TASK-001", "b".repeat(40).as_str())]);
        assert_eq!(Diario::de_texto("nombre: [\n"), None);
    }
}
