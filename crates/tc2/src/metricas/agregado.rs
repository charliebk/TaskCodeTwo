//! Las filas agrupadas por la version de su cierre (F8-1), con las reglas
//! de `calcularPorVersion` de taskctl 0.16 (`src/core/versiones-metricas.ts`):
//!
//! - solo las tareas `terminada`; las de cada version, en orden semver
//!   ([`distribucion::comparar`]); las que no tienen version, en un
//!   grupo aparte al final (nunca se reparten por fecha);
//! - rondas medias con dos decimales, sobre las tareas con informes;
//! - tokens por fase: suma, cuantas tienen dato y media redondeada a la
//!   unidad (`None` sin ninguna: sin dato no es 0);
//! - y ademas (la tabla de EFECTO): la mediana de plan a finish de las que
//!   tienen ese dato.
//!
//! Puro.

use super::fila::Fila;
use crate::estimacion::mediana;
use crate::tarea::TERMINADA;

/// Tokens de una fase en un grupo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CifraTokens {
    /// Suma de las tareas con dato.
    pub suma: u64,
    /// Cuantas tienen dato.
    pub con_dato: usize,
    /// `suma / con_dato` redondeada; `None` si ninguna tiene dato.
    pub media: Option<f64>,
}

/// Un grupo de tareas terminadas con la misma version de cierre.
#[derive(Debug, Clone, PartialEq)]
pub struct GrupoVersion {
    /// La version; `None` en el grupo de las que no la tienen.
    pub version: Option<String>,
    /// Tareas del grupo.
    pub n: usize,
    /// Las que tienen plan a finish.
    pub con_total: usize,
    /// Mediana de plan a finish (min) de esas.
    pub mediana_total_min: Option<f64>,
    /// Las que tienen informes de revision.
    pub con_revision: usize,
    /// Media de sus rondas, con dos decimales.
    pub rondas_media: Option<f64>,
    /// Tokens por fase ([`super::fila::FASES_TOKENS`]).
    pub tokens: [CifraTokens; 5],
    /// Terminadas con revision que aprobaron en ronda 1.
    pub aprobadas_primera: usize,
    /// Porcentaje (un decimal) sobre [`Self::con_revision`]; `None` sin
    /// revisadas; `Some(0.0)` si ninguna aprobo a la primera.
    pub pct_aprobada_primera: Option<f64>,
    /// Con tabla de hallazgos en todos los informes.
    pub con_hallazgos: usize,
    /// Revisadas con algun informe sin tabla (sin dato, no cero).
    pub sin_tabla_hallazgos: usize,
    /// Suma de hallazgos por severidad de las tareas con tabla.
    pub hallazgos_por_severidad: [u32; 4],
}

/// `x` redondeado a `decimales` como `Math.round` de taskctl (a la mitad,
/// hacia arriba: las cifras son positivas).
pub(super) fn redondeo(x: f64, decimales: i32) -> f64 {
    let f = 10f64.powi(decimales);
    (x * f).round() / f
}

fn cifra(valores: impl Iterator<Item = Option<u64>>) -> CifraTokens {
    let con: Vec<u64> = valores.flatten().collect();
    let suma: u64 = con.iter().sum();
    CifraTokens {
        suma,
        con_dato: con.len(),
        media: (!con.is_empty()).then(|| redondeo(suma as f64 / con.len() as f64, 0)),
    }
}

/// El resumen de `filas` (ya del grupo) con su `version`.
fn resumen(version: Option<String>, filas: &[&Fila]) -> GrupoVersion {
    let totales: Vec<f64> = filas.iter().filter_map(|f| f.total_min).collect();
    let rondas: Vec<u32> = filas.iter().filter_map(|f| f.rondas).collect();
    let rondas_media = (!rondas.is_empty()).then(|| {
        redondeo(
            f64::from(rondas.iter().sum::<u32>()) / rondas.len() as f64,
            2,
        )
    });
    let tok = |i: usize| cifra(filas.iter().map(|f| f.tokens.get(i).copied().flatten()));
    let revisadas: Vec<&Fila> = filas
        .iter()
        .copied()
        .filter(|f| f.rondas.is_some())
        .collect();
    let con_tabla: Vec<&Fila> = revisadas
        .iter()
        .filter(|f| f.hallazgos.por_severidad.is_some())
        .copied()
        .collect();
    let aprobadas = revisadas.iter().filter(|f| f.a_la_primera).count();
    let pct_aprobada_primera = (!revisadas.is_empty())
        .then(|| redondeo(aprobadas as f64 / revisadas.len() as f64 * 100.0, 1));
    let mut hallazgos_por_severidad = [0u32; 4];
    for f in &con_tabla {
        if let Some(c) = f.hallazgos.por_severidad {
            for (i, v) in c.iter().enumerate() {
                hallazgos_por_severidad[i] = hallazgos_por_severidad[i].saturating_add(*v);
            }
        }
    }
    GrupoVersion {
        version,
        n: filas.len(),
        con_total: totales.len(),
        mediana_total_min: mediana(&totales),
        con_revision: revisadas.len(),
        rondas_media,
        tokens: [tok(0), tok(1), tok(2), tok(3), tok(4)],
        aprobadas_primera: aprobadas,
        pct_aprobada_primera,
        con_hallazgos: con_tabla.len(),
        sin_tabla_hallazgos: revisadas.len().saturating_sub(con_tabla.len()),
        hallazgos_por_severidad,
    }
}

/// Las terminadas de `filas` por version de cierre, en orden semver, y al
/// final el grupo sin version si tiene alguna.
pub fn por_version(filas: &[Fila]) -> Vec<GrupoVersion> {
    let terminadas: Vec<&Fila> = filas.iter().filter(|f| f.estado == TERMINADA).collect();
    let mut versiones: Vec<&str> = terminadas
        .iter()
        .filter_map(|f| f.version_cierre.as_deref())
        .collect();
    versiones.sort_by(|a, b| distribucion::comparar(a, b).unwrap_or(a.cmp(b)));
    versiones.dedup();
    let de = |v: Option<&str>| -> Vec<&Fila> {
        terminadas
            .iter()
            .filter(|f| f.version_cierre.as_deref() == v)
            .copied()
            .collect()
    };
    let mut grupos: Vec<GrupoVersion> = versiones
        .iter()
        .map(|v| resumen(Some((*v).to_owned()), &de(Some(v))))
        .collect();
    let sin = de(None);
    if !sin.is_empty() {
        grupos.push(resumen(None, &sin));
    }
    grupos
}

#[cfg(test)]
mod tests {
    use super::super::hallazgos::ResumenHallazgos;
    use super::*;

    fn f(version: Option<&str>, estado: &str, total: Option<f64>, rondas: Option<u32>) -> Fila {
        Fila {
            proyecto: "p".to_owned(),
            id: "TASK-001".to_owned(),
            estado: estado.to_owned(),
            version_cierre: version.map(str::to_owned),
            dia_cierre: None,
            total_min: total,
            diseno_min: None,
            curso_min: None,
            revision_min: None,
            rondas,
            tokens: [None, Some(3), None, None, None],
            hallazgos: ResumenHallazgos::default(),
            veredicto_ronda1: None,
            a_la_primera: false,
            carril: None,
            acierto: Default::default(),
        }
    }

    /// Orden semver (0.9 antes que 0.10, la prerelease antes), solo las
    /// terminadas, sin version al final, medias y mediana sobre las que
    /// tienen dato.
    #[test]
    fn grupos_en_orden_semver_y_sin_version_aparte() {
        let filas = vec![
            f(Some("0.10.0"), TERMINADA, Some(10.0), Some(1)),
            f(Some("0.9.0"), TERMINADA, Some(30.0), Some(2)),
            f(Some("0.10.0"), TERMINADA, None, Some(2)),
            f(Some("0.10.0"), TERMINADA, Some(20.0), None),
            f(Some("0.10.0-dev"), TERMINADA, None, None),
            f(Some("0.10.0"), "en-curso", Some(99.0), Some(9)),
            f(None, TERMINADA, Some(5.0), None),
        ];
        let g = por_version(&filas);
        let v: Vec<Option<&str>> = g.iter().map(|x| x.version.as_deref()).collect();
        assert_eq!(
            v,
            vec![Some("0.9.0"), Some("0.10.0-dev"), Some("0.10.0"), None]
        );
        let diez = &g[2];
        assert_eq!((diez.n, diez.con_total, diez.con_revision), (3, 2, 2));
        assert_eq!(diez.mediana_total_min, Some(15.0));
        assert_eq!(diez.rondas_media, Some(1.5));
        assert_eq!(
            diez.tokens[1],
            CifraTokens {
                suma: 9,
                con_dato: 3,
                media: Some(3.0)
            }
        );
        assert_eq!(diez.tokens[0].media, None);
        assert_eq!(g[1].rondas_media, None);
        assert_eq!(redondeo(2.0 / 3.0, 2), 0.67);
    }

    /// Criterio 1 / IMP-1: el % «a la primera» divide por `con_revision`,
    /// no por `n`. Mutacion: `aprobadas / filas.len()` → 33.3 en vez de 50.
    #[test]
    fn pct_a_la_primera_sobre_con_revision_no_n() {
        let mut a = f(Some("1.0.0"), TERMINADA, Some(10.0), Some(1));
        a.a_la_primera = true;
        let b = f(Some("1.0.0"), TERMINADA, Some(20.0), Some(2));
        let c = f(Some("1.0.0"), TERMINADA, Some(30.0), None);
        let g = &por_version(&[a, b, c])[0];
        assert_eq!((g.n, g.con_revision, g.aprobadas_primera), (3, 2, 1));
        assert_eq!(g.pct_aprobada_primera, Some(50.0));
        assert_ne!(g.pct_aprobada_primera, Some(redondeo(100.0 / 3.0, 1)));
    }

    /// La cifra de plan a finish es la mediana, no la media: con 10, 20 y
    /// 90 es 20 (la media seria 40).
    #[test]
    fn mediana_y_no_media() {
        let filas: Vec<Fila> = [10.0, 90.0, 20.0]
            .iter()
            .map(|t| f(Some("0.16.1"), TERMINADA, Some(*t), None))
            .collect();
        let g = por_version(&filas);
        assert_eq!(g.first().and_then(|x| x.mediana_total_min), Some(20.0));
    }

    /// La media de tokens se redondea a la unidad como `Math.round` de
    /// taskctl: [1, 2] da 2, no 1,5.
    #[test]
    fn media_de_tokens_redondeada_a_la_unidad() {
        let c = cifra([Some(1), None, Some(2)].into_iter());
        assert_eq!(
            c,
            CifraTokens {
                suma: 3,
                con_dato: 2,
                media: Some(2.0)
            }
        );
        assert_eq!(cifra([None].into_iter()).media, None);
    }
}
