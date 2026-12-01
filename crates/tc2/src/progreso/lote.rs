//! El progreso de un lote (F4-9; ADR F1-17, punto 8, con la adenda de
//! TASK-088): `progreso/lote-<nombre>.json` en la misma carpeta que el de
//! las tareas, escrito por `tc2 lote` (que es quien conoce el orden, lo que
//! no entra y lo integrado) solo cuando cambian los recuentos, y borrado al
//! abrir el PR final o al parar.
//!
//! Es un fichero aparte y no un campo de [`super::Progreso`]: ese es por
//! tarea y lo escriben `refrescar` y `start`; con el lote dentro habria dos
//! escritores, y entre dos tareas no hay progreso de tarea.
//!
//! Lleva lo que la vista necesita sin recorrer el historico (L1): la tarea
//! actual y su posicion, cuantas faltan (las ni integradas ni apartadas, la
//! actual incluida), las apartadas, el total estimado de la actual y la suma
//! remuestreada de las siguientes ([`crate::estimacion::suma_remuestreada`]).
//! La hora de fin la pone la vista: ahora + lo que falta de la actual (de su
//! propio fichero, en vivo) + la suma de las siguientes, con el aviso de que
//! ese p80 queda corto.
//!
//! Lo leido es texto no confiable: se valida al leer y se sanea al pintar.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::fichero::{LIMITE, json_de, quitar_si_existe};
use super::linea::{SEP, con_antiguedad_de};
use crate::estimacion::{
    self, Historico, P80_CORTO, Rango, UMBRAL_MIN, VUELTAS, minutos, parecidas, suma_remuestreada,
};
use crate::lote::paso::Hechos;
use crate::tablero::sanear;
use crate::tarea::{Cuerpo, PREFIJO_LOTE, Tarea};

/// Version del formato del fichero.
pub const VERSION: u32 = 1;

/// Prefijo del fichero de un lote en la carpeta de progreso (un ID de tarea
/// nunca empieza asi: [`super::fichero::ids`] no lo confunde).
const PREFIJO: &str = "lote-";

/// Longitud maxima del nombre en la linea (la de `rama_de_lote_valida`).
const MAX_NOMBRE: usize = 64;

/// El progreso de un lote, tal como lo deja el ultimo paso que cambio sus
/// recuentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgresoLote {
    /// [`VERSION`].
    pub version: u32,
    /// `<nombre>` de `lote/<nombre>`.
    pub nombre: String,
    /// La primera ni integrada ni apartada del orden; `None` si no queda.
    pub actual: Option<String>,
    /// Posicion de la actual en el orden, desde 1 (0 sin actual).
    pub posicion: usize,
    /// Tareas que entran en el lote.
    pub total: usize,
    /// Las ni integradas ni apartadas, la actual incluida.
    pub faltan: usize,
    /// `(id, motivo)` de las que no entran y de las apartadas.
    pub apartadas: Vec<(String, String)>,
    /// Mediana y p80 de la suma remuestreada de las siguientes a la actual
    /// con estimacion; `None` si ninguna la tiene.
    pub pendientes: Option<Rango>,
    /// Total estimado de la actual (la cascada de `estimar`), para cuando no
    /// hay fichero de progreso de la tarea.
    pub actual_total: Option<Rango>,
    /// Siguientes a la actual sin estimacion (`sin-datos`).
    pub sin_estimar: usize,
    /// Instante del calculo (segundos desde 1970).
    pub calculada: u64,
}

/// Si `r` es un rango que se puede pintar.
fn rango_valido(r: &Rango) -> bool {
    [r.mediana, r.p80]
        .iter()
        .all(|x| x.is_finite() && *x >= 0.0)
}

/// Si `nombre` es el de una rama `lote/<nombre>` valida.
fn nombre_valido(nombre: &str) -> bool {
    crate::tarea::rama_de_lote_valida(&format!("{PREFIJO_LOTE}{nombre}"))
}

impl ProgresoLote {
    /// Si lo leido tiene la forma que escribe este `tc2`.
    pub fn valido(&self) -> bool {
        let max = crate::lote::MAX_TAREAS;
        self.version == VERSION
            && nombre_valido(&self.nombre)
            && self.actual.as_deref().is_none_or(crate::tarea::id_valido)
            && self.total <= max
            && self.posicion <= self.total
            && self.faltan <= self.total
            && self.sin_estimar <= self.total
            && self.apartadas.len() <= max
            && self
                .apartadas
                .iter()
                .all(|(id, _)| crate::tarea::id_valido(id))
            && self.pendientes.iter().all(rango_valido)
            && self.actual_total.iter().all(rango_valido)
    }

    /// El JSON del fichero.
    pub fn json(&self) -> Vec<u8> {
        json_de(self)
    }
}

/// `calcular(nombre, hechos, fuera, tareas, historico, ahora)` (puro): el
/// progreso del lote `nombre` con el orden, las integradas y las apartadas
/// de `hechos`, lo que no entra (`fuera`: el de `planificar` mas las
/// apartadas del diario) y las tareas con su cuerpo.
/// La distribucion de cada siguiente son los totales reales de sus
/// parecidas (la misma cascada de `estimar`).
pub fn calcular(
    nombre: &str,
    hechos: &Hechos<'_>,
    fuera: &[(String, &str)],
    tareas: &[(Tarea, Cuerpo)],
    h: &Historico,
    ahora: u64,
) -> ProgresoLote {
    let pendientes: Vec<&String> = hechos
        .orden
        .iter()
        .filter(|id| !hechos.integradas.contains(id) && !hechos.apartadas.contains(id))
        .collect();
    let actual = pendientes.first().map(|id| (*id).clone());
    let posicion = actual
        .as_ref()
        .and_then(|a| hechos.orden.iter().position(|x| x == a))
        .map_or(0, |i| i + 1);
    let objetivo = |id: &str| {
        tareas
            .iter()
            .find(|(t, _)| t.id == id)
            .map(|(t, c)| estimacion::objetivo(t, c))
    };
    let actual_total = actual
        .as_deref()
        .and_then(objetivo)
        .and_then(|o| estimacion::estimar(&o, &h.muestras, "").total);
    let mut listas: Vec<Vec<f64>> = Vec::new();
    let mut sin_estimar = 0;
    for id in pendientes.iter().skip(1) {
        match objetivo(id).and_then(|o| parecidas(&o, &h.muestras).map(|(_, ms)| ms)) {
            Some(ms) => listas.push(ms.iter().map(|m| m.real.total()).collect()),
            None => sin_estimar += 1,
        }
    }
    ProgresoLote {
        version: VERSION,
        nombre: nombre.to_owned(),
        actual,
        posicion,
        total: hechos.orden.len(),
        faltan: pendientes.len(),
        apartadas: fuera
            .iter()
            .map(|(id, m)| (id.clone(), (*m).to_owned()))
            .collect(),
        pendientes: suma_remuestreada(&listas, VUELTAS),
        actual_total,
        sin_estimar,
        calculada: ahora,
    }
}

/// `HH:MM` de `t` (UTC); si no es el dia de `ahora`, `MM-DD HH:MM`.
fn hora(ahora: u64, t: u64) -> String {
    let a = crate::fecha::instante(ahora);
    let b = crate::fecha::instante(t);
    let hm = b.get(11..16).unwrap_or_default();
    if a.get(..10) == b.get(..10) {
        hm.to_owned()
    } else {
        format!("{} {hm}", b.get(5..10).unwrap_or_default())
    }
}

/// Texto del motivo de una cota por la tarea en curso desbordada.
const DESBORDADA: &str = "tarea en curso por encima de sus parecidas";

/// La parte de la hora de fin. `actual` es lo que falta de la tarea en
/// curso y si es solo una cota (desbordada); sin el, su total estimado.
fn fin(p: &ProgresoLote, actual: Option<(Rango, bool)>, ahora: u64) -> String {
    let actual = actual.or_else(|| p.actual_total.map(|r| (r, false)));
    let sin = p.sin_estimar + usize::from(actual.is_none());
    let sumandos: Vec<Rango> = [actual.map(|(r, _)| r), p.pendientes]
        .into_iter()
        .flatten()
        .collect();
    if sumandos.is_empty() {
        return "fin: sin estimacion".to_owned();
    }
    let a = |m: f64| hora(ahora, ahora.saturating_add(minutos(m).saturating_mul(60)));
    let p50: f64 = sumandos.iter().map(|r| r.mediana).sum();
    let p80: f64 = sumandos.iter().map(|r| r.p80).sum();
    let mut motivos = Vec::new();
    if sin > 0 {
        motivos.push(format!("{sin} sin estimacion"));
    }
    if actual.is_some_and(|(_, cota)| cota) {
        motivos.push(DESBORDADA.to_owned());
    }
    if motivos.is_empty() {
        format!("fin ≈{} UTC (p80 {}, {P80_CORTO})", a(p50), a(p80))
    } else {
        format!("fin ≥{} UTC ({})", a(p50), motivos.join(", "))
    }
}

/// `tramo(progreso, restante_actual, ahora)` (puro): la parte del lote de
/// la linea. `restante_actual` es lo que falta de la tarea en curso segun su
/// fichero (y si es solo una cota); sin el se usa su total estimado. Pasados
/// 45 min desde el calculo y sin restante en vivo, con la antiguedad del
/// dato: con la tarea en curso viva, los recuentos valen hasta el siguiente
/// limite de tarea (el fichero solo cambia ahi) y el aviso enganaria.
pub fn tramo(p: &ProgresoLote, restante_actual: Option<(Rango, bool)>, ahora: u64) -> String {
    let nombre = sanear(&p.nombre, MAX_NOMBRE);
    let mut partes = Vec::new();
    if p.actual.is_some() {
        partes.push(format!(
            "lote {nombre}: tarea {} de {}",
            p.posicion, p.total
        ));
        partes.push(format!("faltan {}", p.faltan));
    } else {
        partes.push(format!(
            "lote {nombre}: {} de {} integradas",
            p.total.saturating_sub(p.faltan),
            p.total
        ));
    }
    if !p.apartadas.is_empty() {
        partes.push(format!("apartadas {}", p.apartadas.len()));
    }
    if p.actual.is_some() {
        partes.push(fin(p, restante_actual, ahora));
    }
    let l = partes.join(SEP);
    if restante_actual.is_none() && ahora.saturating_sub(p.calculada) as f64 / 60.0 > UMBRAL_MIN {
        con_antiguedad_de(&l, p.calculada, ahora)
    } else {
        l
    }
}

/// `lote-<nombre>.json` en `carpeta`.
pub fn ruta(carpeta: &Path, nombre: &str) -> PathBuf {
    carpeta.join(format!("{PREFIJO}{nombre}.json"))
}

/// El progreso del lote `nombre` en `carpeta`, si hay uno valido (con tope
/// de bytes; uno a medias, de otra version o de otro nombre no vale).
pub fn leer(carpeta: &Path, nombre: &str) -> Option<ProgresoLote> {
    if !nombre_valido(nombre) {
        return None;
    }
    let b = crate::lectura::con_tope(&ruta(carpeta, nombre), LIMITE).ok()??;
    let p: ProgresoLote = serde_json::from_slice(&b).ok()?;
    (p.valido() && p.nombre == nombre).then_some(p)
}

/// Escribe `p` en `carpeta`, de una vez (`crate::escritura::atomica`). Uno
/// que no es valido no se escribe.
pub fn escribir(carpeta: &Path, p: &ProgresoLote) -> std::io::Result<()> {
    if !p.valido() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    crate::escritura::atomica(&ruta(carpeta, &p.nombre), &p.json())
}

/// Borra el progreso del lote `nombre`. Que no exista no es un fallo.
pub fn borrar(carpeta: &Path, nombre: &str) -> std::io::Result<()> {
    quitar_si_existe(&ruta(carpeta, nombre))
}

/// El progreso de lote valido de calculo mas reciente en `carpeta` (en la
/// practica, uno: los lotes en paralelo son de F9-4).
pub fn mas_reciente(carpeta: &Path) -> Option<ProgresoLote> {
    std::fs::read_dir(carpeta)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().into_string().ok()?;
            let nombre = n.strip_prefix(PREFIJO)?.strip_suffix(".json")?;
            leer(carpeta, nombre)
        })
        .max_by_key(|p| p.calculada)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::calculo::tests::{T0, historico, tarea};
    use super::*;
    use crate::git::prueba::carpeta;
    use crate::tarea::PLANIFICADA;

    /// Un progreso de lote de ejemplo: `noche`, tarea 3 de 5, faltan 3, una
    /// apartada, sin estimaciones.
    pub(crate) fn ejemplo() -> ProgresoLote {
        ProgresoLote {
            version: VERSION,
            nombre: "noche".to_owned(),
            actual: Some("TASK-001".to_owned()),
            posicion: 3,
            total: 5,
            faltan: 3,
            apartadas: vec![("TASK-106".to_owned(), "plan-sin-firmar".to_owned())],
            pendientes: None,
            actual_total: None,
            sin_estimar: 2,
            calculada: 1_000,
        }
    }

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    /// T1 de TASK-088: un lote de 5 con 2 integradas, la 3.ª en curso y 1
    /// fuera, con un historico conocido (6 parecidas de 45 min en total) y
    /// el reloj fijo, da la linea exacta: tarea 3 de 5, faltan 3 (las no
    /// integradas, la actual incluida), apartadas 1 y la hora de fin con el
    /// aviso de que el p80 queda corto. Sin datos, la hora es una cota o no
    /// se da: nunca un numero inventado.
    #[test]
    fn t1_tarea_3_de_5_con_faltan_apartadas_y_fin() {
        let mut h = historico();
        for m in &mut h.muestras {
            m.real.implementacion = 30.0;
        }
        let tareas: Vec<(Tarea, Cuerpo)> = (101..=106)
            .map(|n| {
                let (mut t, c) = tarea(PLANIFICADA, &[]);
                t.id = format!("TASK-{n}");
                (t, c)
            })
            .collect();
        let orden = ids(&["TASK-101", "TASK-102", "TASK-103", "TASK-104", "TASK-105"]);
        let integradas = ids(&["TASK-101", "TASK-102"]);
        let hechos = Hechos {
            rama_creada: true,
            orden: &orden,
            integradas: &integradas,
            apartadas: &[],
            reservadas: &[],
            pr_final: None,
        };
        let fuera = [("TASK-106".to_owned(), "plan-sin-firmar")];
        let p = calcular("noche", &hechos, &fuera, &tareas, &h, T0);
        assert!(p.valido(), "{p:?}");
        assert_eq!(
            (p.actual.as_deref(), p.posicion, p.total, p.faltan),
            (Some("TASK-103"), 3, 5, 3)
        );
        let r45 = Rango {
            mediana: 45.0,
            p80: 45.0,
        };
        assert_eq!(p.actual_total, Some(r45));
        assert_eq!(
            p.pendientes,
            Some(Rango {
                mediana: 90.0,
                p80: 90.0
            })
        );
        // Sin fichero de la tarea en curso: su total (45) + 90 desde las
        // 10:00.
        assert_eq!(
            tramo(&p, None, T0),
            "lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≈12:15 UTC (p80 12:15, p80 corto)"
        );
        // Con lo que falta de la actual en vivo (20, p80 35).
        let vivo = Rango {
            mediana: 20.0,
            p80: 35.0,
        };
        assert_eq!(
            tramo(&p, Some((vivo, false)), T0),
            "lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≈11:50 UTC (p80 12:05, p80 corto)"
        );
        // Sin parecidas: sin hora, o una cota con las que no tienen.
        let s = calcular("noche", &hechos, &fuera, &tareas, &Historico::default(), T0);
        assert_eq!(
            (s.sin_estimar, s.pendientes, s.actual_total),
            (2, None, None)
        );
        assert!(tramo(&s, None, T0).ends_with(" · fin: sin estimacion"));
        assert!(
            tramo(&s, Some((vivo, true)), T0).ends_with(
                " · fin ≥10:20 UTC (2 sin estimacion, tarea en curso por encima de sus parecidas)"
            ),
            "{}",
            tramo(&s, Some((vivo, true)), T0)
        );
        // Todas integradas: sin hora; pasados 45 min, con la antiguedad.
        let todas = Hechos {
            integradas: &orden,
            ..hechos
        };
        let t = calcular("noche", &todas, &[], &tareas, &h, T0);
        assert_eq!(tramo(&t, None, T0), "lote noche: 5 de 5 integradas");
        assert_eq!(
            tramo(&t, None, T0 + 46 * 60),
            "lote noche: 5 de 5 integradas · (dato de hace 46 min)"
        );
        // MEN-2 de la ronda 1: con la tarea en curso viva, los recuentos
        // siguen valiendo y no hay aviso de antiguedad; sin ella, si.
        assert_eq!(
            tramo(&p, Some((vivo, false)), T0 + 46 * 60),
            "lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≈12:36 UTC (p80 12:51, p80 corto)"
        );
        assert!(
            tramo(&p, None, T0 + 46 * 60).ends_with(" · (dato de hace 46 min)"),
            "{}",
            tramo(&p, None, T0 + 46 * 60)
        );
        // Al dia siguiente, con la fecha.
        let largo = ProgresoLote {
            pendientes: Some(Rango {
                mediana: 900.0,
                p80: 1_000.0,
            }),
            ..p
        };
        assert!(
            tramo(&largo, None, T0).ends_with("fin ≈11-18 01:45 UTC (p80 11-18 03:25, p80 corto)"),
            "{}",
            tramo(&largo, None, T0)
        );
    }

    /// C4 de TASK-087b: una apartada no cuenta en `faltan` ni es la actual;
    /// sale entre las apartadas con su motivo.
    #[test]
    fn faltan_sin_apartadas() {
        let tareas: Vec<(Tarea, Cuerpo)> = (101..=103)
            .map(|n| {
                let (mut t, c) = tarea(PLANIFICADA, &[]);
                t.id = format!("TASK-{n}");
                (t, c)
            })
            .collect();
        let orden = ids(&["TASK-101", "TASK-102", "TASK-103"]);
        let apartadas = ids(&["TASK-101"]);
        let hechos = Hechos {
            rama_creada: true,
            orden: &orden,
            integradas: &[],
            apartadas: &apartadas,
            reservadas: &[],
            pr_final: None,
        };
        let fuera = [("TASK-101".to_owned(), "tope-con-bloqueantes")];
        let p = calcular("noche", &hechos, &fuera, &tareas, &Historico::default(), T0);
        assert!(p.valido(), "{p:?}");
        assert_eq!(
            (p.actual.as_deref(), p.posicion, p.total, p.faltan),
            (Some("TASK-102"), 2, 3, 2)
        );
        assert_eq!(
            p.apartadas,
            [("TASK-101".to_owned(), "tope-con-bloqueantes".to_owned())]
        );
    }

    /// T6 de TASK-088: lo que no tiene la forma de este `tc2` no da tramo
    /// (otra version, a medias, un nombre que no es el del fichero o con
    /// control, enorme); el tramo sale saneado aunque el nombre traiga ANSI
    /// o bidi.
    #[test]
    fn t6_leer_valida_y_tramo_sanea() -> std::io::Result<()> {
        let d = carpeta("progreso-lote-leer")?;
        assert_eq!(leer(&d, "noche"), None);
        let p = ejemplo();
        escribir(&d, &p)?;
        assert_eq!(leer(&d, "noche"), Some(p.clone()));
        assert_eq!(mas_reciente(&d), Some(p.clone()));
        let r = ruta(&d, "noche");
        let mut otra = p.clone();
        otra.version = 2;
        std::fs::write(&r, otra.json())?;
        assert_eq!(leer(&d, "noche"), None);
        let json = p.json();
        std::fs::write(&r, &json[..json.len() / 2])?;
        assert_eq!(leer(&d, "noche"), None);
        let mut malo = p.clone();
        malo.nombre = "noche\u{1b}[31m\u{202e}".to_owned();
        std::fs::write(&r, malo.json())?;
        assert_eq!(leer(&d, "noche"), None);
        assert!(escribir(&d, &malo).is_err());
        let mut otro = p.clone();
        otro.nombre = "dia".to_owned();
        std::fs::write(&r, otro.json())?;
        assert_eq!(leer(&d, "noche"), None);
        let mut cifras = p.clone();
        cifras.faltan = 9;
        std::fs::write(&r, cifras.json())?;
        assert_eq!(leer(&d, "noche"), None);
        std::fs::write(&r, vec![b' '; LIMITE as usize + 1])?;
        assert_eq!(leer(&d, "noche"), None);
        assert_eq!(mas_reciente(&d), None);
        let l = tramo(&malo, None, malo.calculada);
        assert!(
            !l.chars()
                .any(|c| c.is_control() || crate::dato::es_de_formato(c)),
            "{l:?}"
        );
        assert!(l.starts_with("lote noche [31m: tarea 3 de 5"), "{l}");
        borrar(&d, "noche")?;
        borrar(&d, "noche")?;
        assert!(!r.exists());
        Ok(())
    }
}
