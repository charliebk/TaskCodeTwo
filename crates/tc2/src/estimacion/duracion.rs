//! La seccion `## Duracion` de `tarea.md` (F8-7; ADR F1-9 y F1-17 D4a): el
//! error de la estimacion guardada frente al real, que `finish` escribe al
//! cerrar y que las metricas leen. Este modulo es el unico dueno del
//! formato:
//!
//! ```text
//! ## Duracion
//!
//! | fase | estimado_min | real_min | error_min | relativo | razon |
//! |---|---|---|---|---|---|
//! | implementacion | 52 | 40 | 12 | 0.30 | 1.30 |
//! | total | 96 | 70 | 26 | 0.37 | 1.37 |
//! | agente | 60 | 70 | 10 | 0.14 | 0.86 |
//! ```
//!
//! Sin cifras, `motivo: <sin-estimacion|sin-real:<causa>|...>` en vez de la
//! tabla (nunca ceros inventados); si el `git log` fallo, ademas
//! `historia: sin-log`.

use super::{ErrorFase, Medida, SIN_LOG, SinError, minutos};
use crate::tarea::Cuerpo;

/// Titulo de la seccion.
pub const SECCION: &str = "Duracion";

const CABECERA: &str = "| fase | estimado_min | real_min | error_min | relativo | razon |";
const SEPARADOR: &str = "|---|---|---|---|---|---|";
const MOTIVO: &str = "motivo: ";
const HISTORIA: &str = "historia: ";

/// Una fila de la tabla: minutos enteros y las dos razones con dos
/// decimales.
#[derive(Debug, Clone, PartialEq)]
pub struct FilaDuracion {
    /// `implementacion`, `rondas`, `cierre`, `total` o `agente`.
    pub fase: String,
    pub estimado: u64,
    pub real: u64,
    pub error: u64,
    /// |estimado - real| / real.
    pub relativo: f64,
    /// estimado / real.
    pub razon: f64,
}

/// Lo que dice `## Duracion`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Duracion {
    /// Las filas, en el orden escrito (vacias si hay motivo).
    pub filas: Vec<FilaDuracion>,
    /// Por que no hay cifras.
    pub motivo: Option<String>,
    /// El real se midio sin los commits de `develop`.
    pub sin_log: bool,
}

impl Duracion {
    /// La fila de `fase`.
    pub fn fila(&self, fase: &str) -> Option<&FilaDuracion> {
        self.filas.iter().find(|f| f.fase == fase)
    }
}

/// La fila de `x`: `error_min` es la diferencia de los minutos ya
/// redondeados (MEN-1 de la ronda 1: la resta de la fila cuadra); las razones
/// salen de las cifras sin redondear.
fn fila_de(x: &ErrorFase) -> String {
    format!(
        "| {} | {} | {} | {} | {:.2} | {:.2} |\n",
        x.fase,
        minutos(x.estimado),
        minutos(x.real),
        minutos(x.estimado).abs_diff(minutos(x.real)),
        x.relativo,
        x.razon
    )
}

/// La seccion entera (con su titulo y la linea en blanco final) de la
/// medida `m` de [`super::error_de_tarea`].
pub fn escribir(m: &Result<Medida, SinError>, sin_log: bool) -> String {
    let mut t = format!("## {SECCION}\n\n");
    match m {
        Ok(m) => {
            t.push_str(&format!("{CABECERA}\n{SEPARADOR}\n"));
            for x in m.errores.iter().chain(&m.agente) {
                t.push_str(&fila_de(x));
            }
        }
        Err(e) => t.push_str(&format!("{MOTIVO}{}\n", e.motivo())),
    }
    if sin_log {
        t.push_str(&format!("{HISTORIA}{SIN_LOG}\n"));
    }
    t.push('\n');
    t
}

fn leer_fila(linea: &str) -> Option<FilaDuracion> {
    let celdas: Vec<&str> = linea
        .trim()
        .strip_prefix('|')?
        .strip_suffix('|')?
        .split('|')
        .map(str::trim)
        .collect();
    let [fase, estimado, real, error, relativo, razon] = celdas.as_slice() else {
        return None;
    };
    Some(FilaDuracion {
        fase: (*fase).to_owned(),
        estimado: estimado.parse().ok()?,
        real: real.parse().ok()?,
        error: error.parse().ok()?,
        relativo: relativo.parse().ok()?,
        razon: razon.parse().ok()?,
    })
}

/// `## Duracion` de `c`, si la tiene. Las lineas que no son de la forma se
/// ignoran.
pub fn leer(c: &Cuerpo) -> Option<Duracion> {
    let s = c.seccion(SECCION)?;
    let mut d = Duracion::default();
    for linea in s.texto.lines() {
        let l = linea.trim();
        if let Some(m) = l.strip_prefix(MOTIVO) {
            d.motivo = Some(m.trim().to_owned());
        } else if l.strip_prefix(HISTORIA).map(str::trim) == Some(SIN_LOG) {
            d.sin_log = true;
        } else if l != CABECERA && l != SEPARADOR {
            d.filas.extend(leer_fila(l));
        }
    }
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estimacion::Descarte;
    use crate::estimacion::estimar::error_fase;

    fn con(texto: &str) -> Cuerpo {
        let mut c = Cuerpo::con_enunciado("Algo", &["a".to_owned()]);
        c.poner_seccion(SECCION, texto.to_owned());
        c
    }

    /// TASK-090a, criterio 2: lo que se escribe se lee igual (minutos
    /// enteros, razones con dos decimales, la fila del agente al final).
    #[test]
    fn escribir_y_leer_la_tabla() {
        let m = Medida {
            errores: vec![
                error_fase("implementacion", 52.0, 40.0),
                error_fase("total", 96.0, 70.0),
            ],
            agente: Some(error_fase("agente", 60.0, 70.0)),
        };
        let texto = escribir(&Ok(m), false);
        assert!(
            texto.contains("| implementacion | 52 | 40 | 12 | 0.30 | 1.30 |\n"),
            "{texto}"
        );
        let d = leer(&con(&texto)).unwrap_or_default();
        assert_eq!(d.motivo, None);
        assert!(!d.sin_log);
        let fases: Vec<&str> = d.filas.iter().map(|f| f.fase.as_str()).collect();
        assert_eq!(fases, ["implementacion", "total", "agente"]);
        assert_eq!(
            d.fila("total")
                .map(|f| (f.estimado, f.real, f.error, f.relativo)),
            Some((96, 70, 26, 0.37))
        );
    }

    /// MEN-1 de la ronda 1: con medios minutos, `error_min` es la resta de
    /// los minutos escritos (52 - 40), no el error redondeado aparte (11).
    #[test]
    fn el_error_de_la_fila_cuadra_con_sus_minutos() {
        let m = Medida {
            errores: vec![error_fase("total", 51.6, 40.4)],
            agente: None,
        };
        let texto = escribir(&Ok(m), false);
        let fila = "| total | 52 | 40 | 12 | 0.28 | 1.28 |\n";
        assert!(texto.contains(fila), "{texto}");
    }

    /// TASK-090a, criterio 3: sin cifras, el motivo y ninguna fila; sin el
    /// `git log`, `historia: sin-log`.
    #[test]
    fn sin_cifras_solo_el_motivo() {
        let texto = escribir(&Err(SinError::SinReal(Descarte::SinReview)), true);
        assert_eq!(
            texto,
            "## Duracion\n\nmotivo: sin-real:sin-review\nhistoria: sin-log\n\n"
        );
        let d = leer(&con(&texto)).unwrap_or_default();
        assert_eq!(d.motivo.as_deref(), Some("sin-real:sin-review"));
        assert!(d.sin_log && d.filas.is_empty());
        assert_eq!(leer(&Cuerpo::con_enunciado("x", &["a".to_owned()])), None);
    }
}
