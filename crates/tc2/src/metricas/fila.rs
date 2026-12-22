//! La fila de metricas de una tarea (F8-1), con las reglas de
//! `calcularFila` de taskctl 0.16 (`src/core/metricas.ts`), que es lo que
//! midio `docs/auditoria/EFECTO-016-2026-11-13.md`:
//!
//! - version de cierre: la columna `version` del ultimo `finish` de
//!   `## Transiciones`, en el orden del fichero; si no es una version semver,
//!   ninguna (nunca se deduce por la fecha);
//! - duraciones de calendario, sin tope y sin las pausas
//!   ([`sin_pausas`] sobre [`ventanas_pausa`], la misma regla que la
//!   estimacion): diseno del primer `plan` al primer `start`, curso de ahi a
//!   la primera `review`, revision de ahi al ultimo `finish`, y total del
//!   primer `plan` al ultimo `finish`;
//! - rondas: el mayor N de `revision/informe-revision-N[-revisor].md` (0.16)
//!   o de `revision-ia-*.json` (2.0); ninguna sin informes (no es 0);
//! - tokens: los del frontmatter (`None` = sin registrar, no 0);
//! - hallazgos y «a la primera» (TASK-058b): [`super::hallazgos`].
//!
//! Una tarea con alguna fila de solo dia (`AAAA-MM-DD`, anteriores a
//! TASK-052 de la 0.16) no tiene duraciones: taskctl las daba en dias
//! enteros, una precision que no se suma a minutos. Las filas con una fecha
//! que no es ni dia ni instante no cuentan, como en taskctl.
//!
//! Puro: no lee git ni ficheros.

use crate::estimacion::duracion::{self, Duracion};
use crate::estimacion::real::{Paso, sin_pausas, ventanas_pausa};
use crate::hallazgos::InformeTarea;
use crate::tarea::{Cuerpo, Documento, FilaTransicion};

use super::acierto::{DatosAcierto, eleccion, escapados, tokens_por_revisora};
use super::coste::{Desglose, desglose_por_fase};
use super::hallazgos::{
    Informe016, ResumenHallazgos, VeredictoInforme, aprobada_a_la_primera_016,
    aprobada_a_la_primera_20, desglose_016, desglose_20, resumir_016, resumir_20,
    veredicto_ronda1_016, veredicto_ronda1_20,
};

/// Las fases de los tokens, en el orden de [`Fila::tokens`] (F8-2: cinco
/// fases; `operaciones_git` guarda bytes de salida de CLI, no usage de
/// asistente).
pub const FASES_TOKENS: [&str; 5] = [
    "diseno",
    "implementacion",
    "revision",
    "verificacion",
    "operaciones_git",
];

/// Lo que se mide de una tarea.
#[derive(Debug, Clone, PartialEq)]
pub struct Fila {
    /// Proyecto (la carpeta del repo): `TASK-NNN` se repite entre repos.
    pub proyecto: String,
    /// `TASK-NNN`.
    pub id: String,
    /// Estado del frontmatter (`terminada`...).
    pub estado: String,
    /// Version del ultimo `finish`, si es semver.
    pub version_cierre: Option<String>,
    /// Dia (`AAAA-MM-DD`) del ultimo `finish` en el tiempo.
    pub dia_cierre: Option<String>,
    /// Dia de alta (`creado` del frontmatter), tal cual se escribio.
    pub creado: Option<String>,
    /// Fecha del primer `start` en el tiempo, tal cual esta en
    /// `## Transiciones` (instante UTC `...Z`, o solo el dia en las filas
    /// anteriores a TASK-052 de la 0.16); `None` si no hay `start`.
    pub inicio: Option<String>,
    /// Fecha del ultimo `finish` en el tiempo, con la misma forma que
    /// [`Self::inicio`]; `dia_cierre` es sus diez primeros caracteres.
    pub cierre: Option<String>,
    /// Minutos del primer `plan` al ultimo `finish`, sin pausas.
    pub total_min: Option<f64>,
    /// Minutos del primer `plan` al primer `start`, sin pausas.
    pub diseno_min: Option<f64>,
    /// Minutos del primer `start` a la primera `review`, sin pausas.
    pub curso_min: Option<f64>,
    /// Minutos de la primera `review` al ultimo `finish`, sin pausas.
    pub revision_min: Option<f64>,
    /// Mayor N de los informes de revision.
    pub rondas: Option<u32>,
    /// Tokens (o bytes en `operaciones_git`) por fase ([`FASES_TOKENS`]).
    pub tokens: [Option<u64>; 5],
    /// Hallazgos sumados (una vez por revisor+id); ver [`ResumenHallazgos`].
    pub hallazgos: ResumenHallazgos,
    /// Veredicto de la ronda 1 (0.16); `None` sin informes de ronda 1.
    pub veredicto_ronda1: Option<VeredictoInforme>,
    /// Si cerro a la primera (una ronda y veredicto aprobada / verde).
    pub a_la_primera: bool,
    /// Carril del frontmatter (2.0); las de la 0.16 no lo tienen.
    pub carril: Option<String>,
    /// Lo que se cruza para medir el acierto de la eleccion (F8-6).
    pub acierto: DatosAcierto,
    /// `## Duracion` de la tarea (F8-7): la estimacion guardada frente al
    /// real al cerrar; `None` en formato 1 o sin la seccion.
    pub duracion: Option<Duracion>,
    /// Lo que suman las filas de `## Coste` por fase ([`FASES_TOKENS`]); es
    /// el reparto con el que `coste::de_tarea` valora (F11-3a, TASK-242).
    pub desglose: [Option<Desglose>; 5],
}

impl Fila {
    /// Los tokens de las fases sumados (las sin registrar no cuentan);
    /// `None` si no hay ninguna registrada.
    pub fn tokens_total(&self) -> Option<u64> {
        self.tokens
            .into_iter()
            .flatten()
            .reduce(u64::saturating_add)
    }
}

/// Una fila de transicion legible: instante (a medianoche si es de dia) y
/// si es de solo dia.
fn marca(f: &FilaTransicion<'_>) -> Option<(i64, bool)> {
    if let Some(ts) = f.fecha {
        return Some((ts, false));
    }
    let t = f.texto_fecha;
    let es_dia = t.len() == 10 && t.bytes().filter(|b| *b == b'-').count() == 2;
    es_dia
        .then(|| crate::fecha::ms_de_iso(t))
        .flatten()
        .map(|ms| (ms.div_euclid(1000), true))
}

/// La ronda de un nombre `informe-revision-N[-revisor].md` (revisor en
/// `[a-z0-9-]`, como `INFORME_REVISION_RE` de taskctl); otro nombre, `None`.
pub fn ronda_de_informe(nombre: &str) -> Option<u32> {
    revisor_de_informe(nombre).map(|(r, _)| r)
}

/// Ronda y revisor de `informe-revision-N[-revisor].md`; otro nombre, `None`.
pub fn revisor_de_informe(nombre: &str) -> Option<(u32, &str)> {
    let resto = nombre
        .strip_prefix("informe-revision-")?
        .strip_suffix(".md")?;
    let (num, revisor) = match resto.split_once('-') {
        Some((n, r)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => (n, Some(r)),
        None if resto.bytes().all(|b| b.is_ascii_digit()) => (resto, None),
        _ => return None,
    };
    let revisor_ok = revisor.is_none_or(|r| {
        !r.is_empty()
            && r.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    });
    if !revisor_ok || num.is_empty() {
        return None;
    }
    Some((num.parse().ok()?, revisor.unwrap_or("")))
}

fn es_revision_ia(nombre: &str) -> bool {
    nombre.starts_with("revision-ia-") && nombre.ends_with(".json")
}

/// La fila de `doc` en `proyecto`, con los nombres de los ficheros de su
/// carpeta `revision/` (`informes`).
pub fn fila(proyecto: &str, doc: &Documento, informes: &[&str]) -> Fila {
    let (id, estado, tokens, cuerpo, carril, creado) = match doc {
        // Formato 1 (0.16): solo tres fases; las dos de F8-2 quedan sin dato.
        Documento::Formato1(t, c) => (
            &t.id,
            &t.estado,
            [
                t.tokens_diseno,
                t.tokens_implementacion,
                t.tokens_revision,
                None,
                None,
            ],
            c,
            None,
            &t.creado,
        ),
        Documento::Formato2(t, c) => (
            &t.id,
            &t.estado,
            t.tokens_por_fase(),
            c,
            t.carril.clone(),
            &t.creado,
        ),
    };
    let mut f = fila_vacia(proyecto, id, estado, tokens);
    // `## Duracion` la escribe `finish` de la 2.0 (F8-7): en formato 1 no
    // hay, aunque un texto lo imite.
    if let Documento::Formato2(..) = doc {
        f.duracion = duracion::leer(cuerpo);
    }
    f.carril = carril;
    f.creado = Some(creado.clone()).filter(|c| !c.trim().is_empty());
    f.acierto.eleccion = eleccion(doc);
    f.acierto.tokens_revisora = tokens_por_revisora(cuerpo);
    f.desglose = desglose_por_fase(cuerpo);
    let solo_nombres: Vec<&str> = informes
        .iter()
        .filter(|n| ronda_de_informe(n).is_some() || es_revision_ia(n))
        .copied()
        .collect();
    f.rondas = rondas_de_nombres(&solo_nombres);
    duraciones(cuerpo, &mut f);
    f
}

pub(crate) fn fila_vacia(proyecto: &str, id: &str, estado: &str, tokens: [Option<u64>; 5]) -> Fila {
    Fila {
        proyecto: proyecto.to_owned(),
        id: id.to_owned(),
        estado: estado.to_owned(),
        version_cierre: None,
        dia_cierre: None,
        creado: None,
        inicio: None,
        cierre: None,
        total_min: None,
        diseno_min: None,
        curso_min: None,
        revision_min: None,
        rondas: None,
        tokens,
        hallazgos: ResumenHallazgos::default(),
        veredicto_ronda1: None,
        a_la_primera: false,
        carril: None,
        acierto: DatosAcierto::default(),
        duracion: None,
        desglose: [None; 5],
    }
}

fn rondas_de_nombres(informes: &[&str]) -> Option<u32> {
    informes
        .iter()
        .filter_map(|n| ronda_de_informe(n))
        .max()
        .filter(|n| *n > 0)
}

/// Completa hallazgos y rondas 2.0 desde los blobs de `revision/` ya leidos.
pub fn con_hallazgos(
    mut f: Fila,
    doc: &Documento,
    nombres: &[&str],
    contenidos: &[Option<String>],
) -> Fila {
    let mut md: Vec<Informe016<'_>> = Vec::new();
    let mut json: Vec<InformeTarea> = Vec::new();
    for (nombre, texto) in nombres.iter().zip(contenidos) {
        let Some(texto) = texto.as_deref() else {
            continue;
        };
        if let Some((ronda, revisor)) = revisor_de_informe(nombre) {
            md.push(Informe016 {
                fichero: nombre,
                ronda,
                revisor,
                texto,
            });
        } else if es_revision_ia(nombre)
            && let Ok(inf) = serde_json::from_str::<InformeTarea>(texto)
        {
            json.push(inf);
        }
    }
    match doc {
        Documento::Formato2(..) if !json.is_empty() => {
            f.rondas = json.iter().map(|i| i.ronda).max().filter(|n| *n > 0);
            let v1 = veredicto_ronda1_20(&json);
            f.hallazgos = resumir_20(&json);
            f.acierto.hallazgos = desglose_20(&json);
            f.veredicto_ronda1 = None;
            f.a_la_primera = aprobada_a_la_primera_20(f.rondas, v1);
        }
        _ => {
            f.hallazgos = resumir_016(&md);
            f.acierto.hallazgos = desglose_016(&md);
            f.veredicto_ronda1 = veredicto_ronda1_016(&md);
            if f.rondas.is_none() {
                f.rondas = rondas_de_nombres(nombres);
            }
            f.a_la_primera = aprobada_a_la_primera_016(f.rondas, f.veredicto_ronda1);
        }
    }
    if let (Documento::Formato2(..), Some(hs)) = (doc, &f.acierto.hallazgos) {
        f.acierto.escapados = Some(escapados(&f.acierto.eleccion, hs));
    }
    f
}

/// Version y dia de cierre y duraciones de `cuerpo`, en `f`.
fn duraciones(cuerpo: &Cuerpo, f: &mut Fila) {
    let filas: Vec<(FilaTransicion<'_>, (i64, bool))> = cuerpo
        .transiciones()
        .into_iter()
        .filter_map(|t| marca(&t).map(|m| (t, m)))
        .collect();
    let finishes = || filas.iter().filter(|(t, _)| t.fase == "finish");
    f.version_cierre = finishes()
        .next_back()
        .map(|(t, _)| t.version)
        .filter(|v| distribucion::version_valida(v))
        .map(str::to_owned);
    // El ultimo `finish` en el tiempo; a igual instante, el ultimo del
    // fichero. Y el primer `start`; a igual instante, el primero del fichero.
    // Los dos, antes del `return` de solo dia: la fecha no necesita minutos.
    f.cierre = finishes()
        .fold(None::<&(FilaTransicion<'_>, (i64, bool))>, |a, x| match a {
            Some(y) if y.1.0 > x.1.0 => Some(y),
            _ => Some(x),
        })
        .map(|(t, _)| t.texto_fecha.to_owned());
    f.dia_cierre = f
        .cierre
        .as_deref()
        .and_then(|c| c.get(..10))
        .map(str::to_owned);
    f.inicio = filas
        .iter()
        .filter(|(t, _)| t.fase == "start")
        .fold(None::<&(FilaTransicion<'_>, (i64, bool))>, |a, x| match a {
            Some(y) if y.1.0 <= x.1.0 => Some(y),
            _ => Some(x),
        })
        .map(|(t, _)| t.texto_fecha.to_owned());
    if filas.iter().any(|(_, (_, dia))| *dia) {
        return;
    }
    let pasos: Vec<Paso> = filas
        .iter()
        .map(|(t, (ts, _))| Paso {
            ts: *ts,
            fase: t.fase.to_owned(),
        })
        .collect();
    let de = |fase: &'static str| pasos.iter().filter(move |p| p.fase == fase).map(|p| p.ts);
    let (plan, start, review) = (de("plan").min(), de("start").min(), de("review").min());
    let finish = de("finish").max();
    let pausas = ventanas_pausa(&pasos);
    let entre = |a: Option<i64>, b: Option<i64>| sin_pausas(a?, b?, &pausas);
    f.diseno_min = entre(plan, start);
    f.curso_min = entre(start, review);
    f.revision_min = entre(review, finish);
    f.total_min = entre(plan, finish);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::tarea::ErrorTarea;

    /// Un `tarea.md` de la 0.16 con `filas` de `## Transiciones`
    /// (`fecha | fase | version`).
    pub(crate) fn md_016(filas: &[(&str, &str, &str)]) -> String {
        let mut t = String::from(
            "---\nid: TASK-001\ntitulo: \"Uno\"\ntipo: feature\nsprint: 1\netiquetas: []\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: terminada\nplan_aprobado: true\nrama: feature/task-001-uno\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: 1000\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: []\n---\n## Objetivo\n\nUno.\n\n## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n",
        );
        for (fecha, fase, version) in filas {
            t.push_str(&format!(
                "| {fecha} | {fase} | manual | persona | {version} |\n"
            ));
        }
        t
    }

    /// [`md_016`] leido.
    pub(crate) fn doc_016(filas: &[(&str, &str, &str)]) -> Result<Documento, ErrorTarea> {
        crate::tarea::leer(&md_016(filas))
    }

    /// TASK-090b, criterio 1: la fila lleva la `## Duracion` de una tarea
    /// 2.0; sin la seccion, `None`; en formato 1, `None` aunque la traiga.
    #[test]
    fn fila_lee_duracion_solo_en_formato_2() -> Result<(), Box<dyn std::error::Error>> {
        let seccion = "\n## Duracion\n\n| fase | estimado_min | real_min | error_min | relativo | razon |\n|---|---|---|---|---|---|\n| total | 96 | 70 | 26 | 0.37 | 1.37 |\n| agente | 60 | 70 | 10 | 0.14 | 0.86 |\n";
        let sin = crate::estado::prueba::md(
            "TASK-001",
            "terminada",
            None,
            crate::estado::prueba::Extra::default(),
        );
        let con = sin.replace("## Transiciones", &format!("{seccion}\n## Transiciones"));
        let f = fila("p", &crate::tarea::leer(&con)?, &[]);
        let d = f.duracion.ok_or("sin duracion")?;
        let fases: Vec<(&str, f64)> = d
            .filas
            .iter()
            .map(|x| (x.fase.as_str(), x.relativo))
            .collect();
        assert_eq!(fases, [("total", 0.37), ("agente", 0.14)]);
        assert_eq!(fila("p", &crate::tarea::leer(&sin)?, &[]).duracion, None);
        let v1 = md_016(&[]).replace("## Transiciones", &format!("{seccion}\n## Transiciones"));
        assert!(v1.contains("## Duracion"), "{v1}");
        assert_eq!(fila("p", &crate::tarea::leer(&v1)?, &[]).duracion, None);
        Ok(())
    }

    /// Criterio 1: un hueco de 3 h sin eventos con una pausa de 1 h dentro
    /// cuenta 120 min (calendario, sin el tope de 45 de la estimacion), mas
    /// el resto de tramos.
    #[test]
    fn plan_a_finish_sin_pausas_sin_tope() -> Result<(), ErrorTarea> {
        let d = doc_016(&[
            ("2026-11-01T09:00:00Z", "plan", "0.16.1"),
            ("2026-11-01T09:10:00Z", "start", "0.16.1"),
            ("2026-11-01T10:00:00Z", "pausa", "0.16.1"),
            ("2026-11-01T11:00:00Z", "review", "0.16.1"),
            ("2026-11-01T12:10:00Z", "review", "0.16.1"),
            ("2026-11-01T12:20:00Z", "finish", "0.16.1"),
        ])?;
        let f = fila("p", &d, &[]);
        assert_eq!(f.diseno_min, Some(10.0));
        assert_eq!(f.curso_min, Some(50.0));
        assert_eq!(f.revision_min, Some(80.0));
        assert_eq!(f.total_min, Some(140.0));
        assert_eq!(f.tokens, [None, Some(1000), None, None, None]);
        assert_eq!(f.tokens_total(), Some(1000));
        assert_eq!(f.rondas, None);
        let d = doc_016(&[
            ("2026-11-01T09:00:00Z", "plan", "0.16.1"),
            ("2026-11-01T09:30:00Z", "pausa", "0.16.1"),
            ("2026-11-01T10:30:00Z", "start", "0.16.1"),
            ("2026-11-01T12:00:00Z", "finish", "0.16.1"),
        ])?;
        // De 09:00 a 12:00 (3 h) sin la pausa de 1 h: 120.
        assert_eq!(fila("p", &d, &[]).total_min, Some(120.0));
        Ok(())
    }

    /// TASK-130 (C1): `creado`, `inicio` y `cierre` salen del primer `start`
    /// y del ultimo `finish` en el tiempo, tambien en una tarea con filas de
    /// solo dia (que no tiene minutos pero si fechas); sin `start` o sin
    /// `finish`, `None`, nunca una fecha inventada.
    #[test]
    fn fechas_de_alta_inicio_y_cierre_incluso_de_solo_dia() -> Result<(), ErrorTarea> {
        let d = doc_016(&[
            ("2026-11-01", "plan", "0.16.1"),
            ("2026-11-03", "start", "0.16.1"),
            ("2026-11-02", "start", "0.16.1"),
            ("2026-11-05", "finish", "0.16.1"),
            ("2026-11-04", "finish", "0.16.1"),
        ])?;
        let f = fila("p", &d, &[]);
        assert_eq!(f.total_min, None);
        assert_eq!(f.creado.as_deref(), Some("2026-11-01"));
        assert_eq!(f.inicio.as_deref(), Some("2026-11-02"));
        assert_eq!(f.cierre.as_deref(), Some("2026-11-05"));
        assert_eq!(f.dia_cierre.as_deref(), Some("2026-11-05"));
        let d = doc_016(&[
            ("2026-11-01T09:00:00Z", "plan", "0.16.1"),
            ("2026-11-01T09:10:00Z", "start", "0.16.1"),
        ])?;
        let f = fila("p", &d, &[]);
        assert_eq!(f.inicio.as_deref(), Some("2026-11-01T09:10:00Z"));
        assert_eq!((f.cierre, f.dia_cierre), (None, None));
        let f = fila("p", &doc_016(&[])?, &[]);
        assert_eq!((f.inicio, f.cierre), (None, None));
        Ok(())
    }

    /// TASK-130 (H5): con el mismo instante, `inicio` es el primer `start` del
    /// fichero (una fila de solo dia y otra a medianoche del mismo dia
    /// empatan, y cambia el texto que se publica).
    #[test]
    fn inicio_a_igual_instante_es_el_primero_del_fichero() -> Result<(), ErrorTarea> {
        let inicio = |a: &str, b: &str| -> Result<Option<String>, ErrorTarea> {
            let d = doc_016(&[(a, "start", "0.16.1"), (b, "start", "0.16.1")])?;
            Ok(fila("p", &d, &[]).inicio)
        };
        assert_eq!(
            inicio("2026-11-02", "2026-11-02T00:00:00Z")?.as_deref(),
            Some("2026-11-02")
        );
        assert_eq!(
            inicio("2026-11-02T00:00:00Z", "2026-11-02")?.as_deref(),
            Some("2026-11-02T00:00:00Z")
        );
        Ok(())
    }

    /// TASK-234: la fila `replanificar` (una fase que estas lecturas no
    /// conocen) no hace fallar la metrica ni cambia sus tiempos: se lee como
    /// las de `liberar` o `reasignar`.
    #[test]
    fn la_fila_replanificar_no_cambia_la_metrica() -> Result<(), ErrorTarea> {
        let filas = |con: bool| {
            let mut v = vec![
                ("2026-11-01T09:00:00Z", "plan", "0.16.1"),
                ("2026-11-01T09:10:00Z", "start", "0.16.1"),
            ];
            if con {
                v.push(("2026-11-01T09:40:00Z", "replanificar", "0.16.1"));
            }
            v.extend([
                ("2026-11-01T11:00:00Z", "review", "0.16.1"),
                ("2026-11-01T12:20:00Z", "finish", "0.16.1"),
            ]);
            v
        };
        let sin = fila("p", &doc_016(&filas(false))?, &[]);
        let con = fila("p", &doc_016(&filas(true))?, &[]);
        assert_eq!(con.total_min, Some(200.0));
        assert_eq!(
            (
                con.diseno_min,
                con.curso_min,
                con.revision_min,
                con.total_min
            ),
            (
                sin.diseno_min,
                sin.curso_min,
                sin.revision_min,
                sin.total_min
            )
        );
        Ok(())
    }

    /// La version es la del ultimo `finish` del fichero (una tarea
    /// reabierta se cierra con la version nueva), y solo si es semver; el
    /// dia de cierre, el del ultimo `finish` en el tiempo.
    #[test]
    fn version_del_ultimo_finish() -> Result<(), ErrorTarea> {
        let d = doc_016(&[
            ("2026-11-01T09:00:00Z", "plan", "0.14.0"),
            ("2026-11-01T10:00:00Z", "finish", "0.14.0"),
            ("2026-11-03T10:00:00Z", "finish", "0.16.1"),
        ])?;
        let f = fila("p", &d, &[]);
        assert_eq!(f.version_cierre.as_deref(), Some("0.16.1"));
        assert_eq!(f.dia_cierre.as_deref(), Some("2026-11-03"));
        let d = doc_016(&[("2026-11-01T10:00:00Z", "finish", "abc1234")])?;
        assert_eq!(fila("p", &d, &[]).version_cierre, None);
        Ok(())
    }

    /// Con una fila de solo dia no hay duraciones (ni se inventan), pero si
    /// version y dia de cierre.
    #[test]
    fn precision_de_dia_sin_duraciones() -> Result<(), ErrorTarea> {
        let d = doc_016(&[
            ("2026-10-01", "plan", ""),
            ("2026-10-01T10:00:00Z", "start", "0.12.0"),
            ("2026-10-02", "finish", "0.12.0"),
        ])?;
        let f = fila("p", &d, &[]);
        assert_eq!((f.total_min, f.diseno_min), (None, None));
        assert_eq!(f.version_cierre.as_deref(), Some("0.12.0"));
        assert_eq!(f.dia_cierre.as_deref(), Some("2026-10-02"));
        Ok(())
    }

    /// F8-2: las cinco fases del frontmatter 2 y el total.
    #[test]
    fn fila_cinco_fases_y_total() -> Result<(), ErrorTarea> {
        let mut t = "---\nformato: 2\nid: TASK-059\ntitulo: \"x\"\ntipo: feature\nsprint: 8\netiquetas: []\ncomplejidad: null\ncarril: null\nestado: terminada\nmotivo: null\nplan_aprobado: false\nrama: null\nasignado_a: null\nroles:\n  diseno: {modelo: null, skills: [], regla: null}\n  implementacion: {modelo: null, skills: [], regla: null}\n  revision: {agente: null, modelo: null, skills: [], regla: null}\nestimacion: null\ntokens_diseno: 10\ntokens_implementacion: 20\ntokens_revision: 30\ntokens_verificacion: 40\ntokens_operaciones_git: 50\ncreado: 2026-12-05\nactualizado: 2026-12-05\ndependencias: []\n---\n## Objetivo\n\nx.\n".to_owned();
        // Sin finish no hay version; basta el desglose.
        let d = crate::tarea::leer(&t)?;
        let f = fila("p", &d, &[]);
        assert_eq!(f.tokens, [Some(10), Some(20), Some(30), Some(40), Some(50)]);
        assert_eq!(f.tokens_total(), Some(150));
        // Mutacion: seguir en 3 fases dejaria total 60.
        assert_ne!(f.tokens_total(), Some(60));
        assert_eq!(f.carril, None);
        // TASK-060a: el carril del frontmatter llega a la fila (el informe
        // da el tiempo por carril). Mutacion: no copiarlo deja `None`.
        t = t.replace("carril: null", "carril: completo");
        let f = fila("p", &crate::tarea::leer(&t)?, &[]);
        assert_eq!(f.carril.as_deref(), Some("completo"));
        Ok(())
    }

    /// TASK-089a, criterio 2: la fila lleva la eleccion por rol (0.16:
    /// `modelo_sugerido` en los tres, skills en implementacion, revisora
    /// del frontmatter; 2.0: `roles`, con el `M0x` como estrato), los tokens
    /// de revision por revisora de `## Coste` y, en la 2.0, los escapados.
    #[test]
    fn fila_lleva_la_eleccion_y_los_escapados() -> Result<(), Box<dyn std::error::Error>> {
        let md = md_016(&[]).replace("skills_recomendados: []", "skills_recomendados: [rust-wasm-reviewer]")
            + "
## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
               | 2026-12-08T20:46:27Z | revision | agente:a | 1 | 1 | 1 | 1 | 1 | 100 | 1 | rust-wasm-reviewer |
               | 2026-12-08T21:46:27Z | revision | agente:b | 1 | 1 | 1 | 1 | 1 | 50 | 2 | rust-wasm-reviewer |
               | 2026-12-08T22:46:27Z | revision | manual | 1 | 1 | 1 | 1 | 1 | 7 | - | - |
";
        let f = fila("p", &crate::tarea::leer(&md)?, &[]);
        let [d, i, r] = &f.acierto.eleccion;
        assert_eq!(d.modelo.as_deref(), Some("sonnet"));
        assert_eq!(r.modelo.as_deref(), Some("sonnet"));
        assert_eq!(i.skills, ["rust-wasm-reviewer"]);
        assert_eq!(r.agentes, ["general-purpose"]);
        assert_eq!(d.estrato.as_deref(), Some("016/feature/media"));
        assert_eq!(
            f.acierto.tokens_revisora.get("rust-wasm-reviewer"),
            Some(&150)
        );
        assert_eq!(f.acierto.tokens_revisora.len(), 1);
        assert_eq!(f.acierto.escapados, None);
        // Con un informe 0.16 que trae un IMPORTANTE de puertas, la fila
        // lleva el desglose pero no escapados (la 0.16 no anota el diseno).
        let doc = crate::tarea::leer(&md)?;
        let nombre = "informe-revision-1-rust-wasm-reviewer.md";
        let texto = "## Hallazgos

| ID | Severidad | Estado | Clase |
|---|---|---|---|
| IMP-1 | IMPORTANTE | abierto | puerta-seguridad |
";
        let f = con_hallazgos(
            fila("p", &doc, &[nombre]),
            &doc,
            &[nombre],
            &[Some(texto.to_owned())],
        );
        let hs = f.acierto.hallazgos.as_deref().unwrap_or_default();
        assert_eq!(hs.len(), 1);
        assert_eq!(hs[0].revisora, "rust-wasm-reviewer");
        assert_eq!(f.acierto.escapados, None);

        let md2 = "---
formato: 2
id: TASK-090
titulo: \"x\"
tipo: feature
sprint: 8
etiquetas: []
complejidad: media
carril: completo
estado: terminada
motivo: null
plan_aprobado: true
rama: null
asignado_a: null
roles:
  diseno: {modelo: opus, skills: [], regla: null, agentes: [taskcode-plugin:brainstorm-arquitectura], reglas: [M02, S01]}
  implementacion: {modelo: sonnet, skills: [], regla: null, reglas: [M02]}
  revision: {agente: taskcode-plugin:code-quality-reviewer, modelo: sonnet, skills: [], regla: null, reglas: [S05, M02]}
estimacion: null
tokens_diseno: 10
tokens_implementacion: 20
tokens_revision: 30
tokens_verificacion: null
tokens_operaciones_git: null
creado: 2026-12-05
actualizado: 2026-12-05
dependencias: []
---
## Objetivo

x.
";
        let doc = crate::tarea::leer(md2)?;
        let aceptado: crate::hallazgos::AceptadoDe = serde_json::from_str(
            r#"{"revisora":"rev:a","hallazgo":{"id":"IMP-1","severidad":"IMPORTANTE","clase":"puerta-seguridad","fichero":"a.txt","linea":1,"descripcion":"d","evidencia":{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}},"ronda":1,"estado":"abierto"}"#,
        )?;
        let informe = InformeTarea::nuevo(
            "TASK-090",
            (1, &"c".repeat(40), 1),
            ("failure", crate::hallazgos::Dictamen::Rojo),
            "r",
            vec![aceptado],
        );
        let json = serde_json::to_string(&informe)?;
        let nombre = "revision-ia-cccccccccccc.json";
        let f = con_hallazgos(
            fila("p", &doc, &[nombre]),
            &doc,
            &[nombre],
            &[Some(json.to_owned())],
        );
        let [d, i, r] = &f.acierto.eleccion;
        assert_eq!(d.modelo.as_deref(), Some("opus"));
        assert_eq!(d.estrato.as_deref(), Some("M02"));
        assert_eq!(i.estrato.as_deref(), Some("M02"));
        // La primera regla de la revision no es de `tabla-modelo`: sin estrato.
        assert_eq!(r.estrato, None);
        assert_eq!(r.agentes, ["taskcode-plugin:code-quality-reviewer"]);
        assert_eq!(f.acierto.hallazgos.as_ref().map(Vec::len), Some(1));
        // Sin `brainstorm-riesgos` en el diseno, el IMPORTANTE de puertas escapa.
        assert_eq!(f.acierto.escapados, Some(1));
        Ok(())
    }

    #[test]
    fn rondas_por_el_mayor_informe() -> Result<(), ErrorTarea> {
        let d = doc_016(&[("2026-11-01T10:00:00Z", "finish", "0.16.1")])?;
        let f = fila(
            "p",
            &d,
            &[
                "informe-revision-1.md",
                "informe-revision-3-rust-wasm-reviewer.md",
                "peticion-revision-4.md",
                "informe-revision-9-X.md",
            ],
        );
        assert_eq!(f.rondas, Some(3));
        assert_eq!(ronda_de_informe("informe-revision-2-.md"), None);
        assert_eq!(ronda_de_informe("informe-revision-0.md"), Some(0));
        assert_eq!(fila("p", &d, &["informe-revision-0.md"]).rondas, None);
        Ok(())
    }
}
