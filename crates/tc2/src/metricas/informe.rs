//! El informe de una version del metodo frente a la anterior (F8-3, RR-05,
//! P9 del plan): las cifras de [`por_version`] de las dos, lado a lado, y
//! si la version tiene su auditoria interna y, cuando sube el primer
//! componente semver, la externa sin contexto.
//!
//! - La version es la de cierre ([`Fila::version_cierre`]): la de la
//!   herramienta que hizo el ultimo `finish`, la del metodo; no el tag del
//!   proyecto (eso es `tc2 release`).
//! - «La anterior» es la version justo antes en orden semver de las que
//!   tienen tareas terminadas, prereleases incluidas; el grupo sin version
//!   nunca lo es.
//! - Una cifra sin dato en un lado es `None` (`—` al pintar), nunca 0.
//! - Las cifras salen de [`CIFRAS`]: añadir una (F8-6, F8-7) es añadir una
//!   fila a esa tabla.
//! - Auditorias, por nombre en `docs/auditoria/`: `AUDITORIA-vX.Y.Z.md` o
//!   `AUDITORIA-vX.Y.Z-AAAA-MM-DD.md` (y lo mismo con `AUDITORIA-EXTERNA-`).
//!   Solo se avisan; no bloquean.
//!
//! Puro: los nombres de fichero y la CI ya leida vienen de fuera.

use std::collections::BTreeSet;

use super::agregado::{GrupoVersion, por_version, redondeo};
use super::fila::Fila;
use crate::tarea::TERMINADA;

/// Una cifra de las dos versiones.
#[derive(Debug, Clone, PartialEq)]
pub struct Cifra {
    /// Nombre estable (sirve de clave en JSON y de fila en la tabla).
    pub nombre: String,
    /// En la version anterior; `None` sin dato o sin anterior.
    pub anterior: Option<f64>,
    /// En la version pedida; `None` sin dato.
    pub actual: Option<f64>,
}

impl Cifra {
    /// `actual - anterior` con dos decimales; `None` si falta un lado.
    pub fn delta(&self) -> Option<f64> {
        Some(redondeo(self.actual? - self.anterior?, 2))
    }
}

/// Si hay una auditoria para la version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Auditoria {
    /// El fichero que la contiene.
    Presente(String),
    /// Le toca y no esta.
    Pendiente,
    /// No le toca (la externa, si la version no es mayor).
    NoAplica,
}

impl Auditoria {
    /// El valor de la linea: `presente`, `pendiente` o `no-aplica`.
    pub fn clave(&self) -> &'static str {
        match self {
            Self::Presente(_) => "presente",
            Self::Pendiente => "pendiente",
            Self::NoAplica => "no-aplica",
        }
    }
}

/// Las dos auditorias de una version (P9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auditorias {
    /// Interna, una por version.
    pub interna: Auditoria,
    /// Externa sin contexto, solo por version mayor.
    pub externa: Auditoria,
}

/// El informe de una version frente a la anterior en un proyecto.
#[derive(Debug, Clone, PartialEq)]
pub struct InformeVersion {
    /// La version pedida.
    pub version: String,
    /// La anterior; `None` si es la primera con tareas.
    pub anterior: Option<String>,
    /// Las cifras, en el orden de [`CIFRAS`] y despues las de carril y CI.
    pub cifras: Vec<Cifra>,
    /// Sus auditorias.
    pub auditorias: Auditorias,
}

/// Una cifra de un grupo.
type Extractor = fn(&GrupoVersion) -> Option<f64>;

/// Hallazgos de la severidad `i` por tarea con tabla (dos decimales): las
/// versiones tienen tamanos distintos y un total no se compara.
fn severidad(g: &GrupoVersion, i: usize) -> Option<f64> {
    (g.con_hallazgos > 0).then(|| {
        redondeo(
            f64::from(g.hallazgos_por_severidad[i]) / g.con_hallazgos as f64,
            2,
        )
    })
}

fn tokens(g: &GrupoVersion, i: usize) -> Option<f64> {
    g.tokens[i].media
}

/// Las cifras de P9 que salen de un [`GrupoVersion`]. Las primeras dicen
/// sobre cuantas tareas se calcula el resto; los hallazgos van por tarea con
/// tabla; los tokens, en el orden de `FASES_TOKENS` (lo comprueba un test).
pub const CIFRAS: &[(&str, Extractor)] = &[
    ("tareas", |g| Some(g.n as f64)),
    ("tareas_con_tabla_hallazgos", |g| {
        Some(g.con_hallazgos as f64)
    }),
    ("plan_a_finish_mediana_min", |g| g.mediana_total_min),
    ("rondas_media", |g| g.rondas_media),
    ("pct_a_la_primera", |g| g.pct_aprobada_primera),
    ("hallazgos_critico_por_tarea", |g| severidad(g, 0)),
    ("hallazgos_importante_por_tarea", |g| severidad(g, 1)),
    ("hallazgos_menor_por_tarea", |g| severidad(g, 2)),
    ("tokens_diseno_media", |g| tokens(g, 0)),
    ("tokens_implementacion_media", |g| tokens(g, 1)),
    ("tokens_revision_media", |g| tokens(g, 2)),
    ("tokens_verificacion_media", |g| tokens(g, 3)),
    ("tokens_operaciones_git_media", |g| tokens(g, 4)),
    // Calibracion de la estimacion (F8-7; ADR F1-17, punto 4): del modelo
    // y del agente, cada una con su n delante.
    ("estimacion_n", |g| Some(g.calibracion_modelo.n as f64)),
    ("estimacion_error_medio_relativo", |g| {
        g.calibracion_modelo.media
    }),
    ("estimacion_error_mediana_relativo", |g| {
        g.calibracion_modelo.mediana
    }),
    ("estimacion_error_p80_relativo", |g| {
        g.calibracion_modelo.p80
    }),
    ("estimacion_error_p90_relativo", |g| {
        g.calibracion_modelo.p90
    }),
    ("estimacion_pct_dentro_50", |g| {
        g.calibracion_modelo.pct_dentro_50
    }),
    ("estimacion_agente_n", |g| {
        Some(g.calibracion_agente.n as f64)
    }),
    ("estimacion_agente_error_medio_relativo", |g| {
        g.calibracion_agente.media
    }),
    ("estimacion_agente_error_mediana_relativo", |g| {
        g.calibracion_agente.mediana
    }),
    ("estimacion_agente_error_p80_relativo", |g| {
        g.calibracion_agente.p80
    }),
    ("estimacion_agente_error_p90_relativo", |g| {
        g.calibracion_agente.p90
    }),
    ("estimacion_agente_pct_dentro_50", |g| {
        g.calibracion_agente.pct_dentro_50
    }),
];

/// El grupo de `version` y el anterior en `grupos` (en el orden de
/// [`por_version`], que deja el grupo sin version al final: nunca queda
/// justo antes de uno con version). `None` si no hay grupo de `version`.
pub fn frente_a_anterior<'a>(
    grupos: &'a [GrupoVersion],
    version: &str,
) -> Option<(&'a GrupoVersion, Option<&'a GrupoVersion>)> {
    let i = grupos
        .iter()
        .position(|g| g.version.as_deref() == Some(version))?;
    let anterior = i.checked_sub(1).and_then(|j| grupos.get(j));
    Some((&grupos[i], anterior))
}

/// `nombre` es `<prefijo><version>.md` o `<prefijo><version>-AAAA-MM-DD.md`.
fn es_de_version(nombre: &str, prefijo: &str, version: &str) -> bool {
    let Some(resto) = nombre
        .strip_prefix(prefijo)
        .and_then(|r| r.strip_prefix(version))
        .and_then(|r| r.strip_suffix(".md"))
    else {
        return false;
    };
    resto.is_empty()
        || resto.strip_prefix('-').is_some_and(|d| {
            d.len() == 10 && crate::fecha::ms_de_iso(d).is_some() && !d.contains('T')
        })
}

fn buscar(nombres: &[String], prefijo: &str, version: &str) -> Auditoria {
    nombres
        .iter()
        .find(|n| es_de_version(n, prefijo, version))
        .map_or(Auditoria::Pendiente, |n| Auditoria::Presente(n.clone()))
}

/// Las auditorias de `version` entre los `nombres` de `docs/auditoria/`.
/// La externa solo aplica si `version` sube el primer componente de
/// `anterior` (sin anterior, no aplica).
pub fn auditorias(version: &str, anterior: Option<&str>, nombres: &[String]) -> Auditorias {
    let v = format!("v{version}");
    let mayor = anterior.and_then(|a| distribucion::sube_mayor(a, version)) == Some(true);
    Auditorias {
        interna: buscar(nombres, "AUDITORIA-", &v),
        externa: if mayor {
            buscar(nombres, "AUDITORIA-EXTERNA-", &v)
        } else {
            Auditoria::NoAplica
        },
    }
}

/// La CI de una tarea ya leida: su PR y sus repetidas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiDeTarea {
    /// `TASK-NNN`.
    pub id: String,
    /// El PR de su rama; `None` sin PR o sin leer.
    pub pr: Option<u64>,
    /// Pares (arbol, perfil) repetidos en ese PR.
    pub repetidas: Option<u64>,
}

/// Verificaciones repetidas de las terminadas de `version`: suma por PR
/// distinto (las tareas de un lote comparten PR y cuentan una vez). `None`
/// si la lectura del proyecto fue parcial o si alguna terminada de la
/// version no tiene su PR leido (sin PR o sin leer): una suma que deja
/// tareas fuera no se da como cifra.
fn ci_de_version(filas: &[Fila], version: &str, ci: &[CiDeTarea], parcial: bool) -> Option<f64> {
    if parcial {
        return None;
    }
    let ids: BTreeSet<&str> = filas
        .iter()
        .filter(|f| f.estado == TERMINADA && f.version_cierre.as_deref() == Some(version))
        .map(|f| f.id.as_str())
        .collect();
    let mut prs: BTreeSet<u64> = BTreeSet::new();
    let mut suma = 0u64;
    for id in &ids {
        let c = ci.iter().find(|c| c.id == *id)?;
        let (pr, n) = (c.pr?, c.repetidas?);
        if prs.insert(pr) {
            suma = suma.saturating_add(n);
        }
    }
    (!ids.is_empty()).then_some(suma as f64)
}

/// La mediana de plan a finish de `version` y de `anterior` en las filas
/// de cada carril (las sin carril, en `sin_carril`).
fn por_carril(filas: &[Fila], version: &str, anterior: Option<&str>) -> Vec<Cifra> {
    let en = |v: Option<&str>, f: &Fila| v.is_some() && f.version_cierre.as_deref() == v;
    let etiqueta = |f: &Fila| f.carril.clone().unwrap_or_else(|| "sin_carril".to_owned());
    let carriles: BTreeSet<String> = filas
        .iter()
        .filter(|f| f.estado == TERMINADA && (en(Some(version), f) || en(anterior, f)))
        .map(etiqueta)
        .collect();
    carriles
        .into_iter()
        .map(|c| {
            let de: Vec<Fila> = filas.iter().filter(|f| etiqueta(f) == c).cloned().collect();
            let grupos = por_version(&de);
            let mediana = |v: Option<&str>| {
                grupos
                    .iter()
                    .find(|g| v.is_some() && g.version.as_deref() == v)
                    .and_then(|g| g.mediana_total_min)
            };
            Cifra {
                nombre: format!("plan_a_finish_mediana_min.carril={c}"),
                anterior: mediana(anterior),
                actual: mediana(Some(version)),
            }
        })
        .collect()
}

/// El informe de `version` con las `filas` de un proyecto, su CI leida
/// (`parcial` si alguna lectura fallo) y los `nombres` de
/// `docs/auditoria/`. `None` si `version` no tiene tareas terminadas.
pub fn informe(
    filas: &[Fila],
    version: &str,
    ci: &[CiDeTarea],
    parcial: bool,
    nombres: &[String],
) -> Option<InformeVersion> {
    let grupos = por_version(filas);
    let (actual, anterior) = frente_a_anterior(&grupos, version)?;
    let v_ant = anterior.and_then(|g| g.version.clone());
    let mut cifras: Vec<Cifra> = CIFRAS
        .iter()
        .map(|(nombre, f)| Cifra {
            nombre: (*nombre).to_owned(),
            anterior: anterior.and_then(f),
            actual: f(actual),
        })
        .collect();
    cifras.extend(por_carril(filas, version, v_ant.as_deref()));
    cifras.push(Cifra {
        nombre: "ci_repetidas".to_owned(),
        anterior: v_ant
            .as_deref()
            .and_then(|a| ci_de_version(filas, a, ci, parcial)),
        actual: ci_de_version(filas, version, ci, parcial),
    });
    Some(InformeVersion {
        version: version.to_owned(),
        auditorias: auditorias(version, v_ant.as_deref(), nombres),
        anterior: v_ant,
        cifras,
    })
}

#[cfg(test)]
mod tests {
    use super::super::fila::FASES_TOKENS;
    use super::super::fila::fila_vacia;
    use super::super::hallazgos::ResumenHallazgos;
    use super::*;

    /// [`CIFRAS`] nombra los tokens en el orden de [`FASES_TOKENS`].
    fn nombres_de_tokens() -> Vec<String> {
        FASES_TOKENS
            .iter()
            .map(|f| format!("tokens_{f}_media"))
            .collect()
    }

    fn f(id: &str, version: Option<&str>, total: Option<f64>, carril: Option<&str>) -> Fila {
        let mut x = fila_vacia("p", id, TERMINADA, [None; 5]);
        x.version_cierre = version.map(str::to_owned);
        x.total_min = total;
        x.carril = carril.map(str::to_owned);
        x
    }

    fn cifra<'a>(i: &'a InformeVersion, nombre: &str) -> Option<&'a Cifra> {
        i.cifras.iter().find(|c| c.nombre == nombre)
    }

    /// Criterio 2 (test 1): la anterior es la de justo antes en semver,
    /// prerelease incluida; la primera no tiene; el grupo sin version nunca
    /// es la anterior; sin dato en un lado no hay delta (no 0).
    /// Mutaciones: tomar `i + 1`, aceptar el grupo `None`, pintar 0.
    #[test]
    fn anterior_en_semver_y_sin_dato_no_es_cero() {
        let filas = vec![
            f("T-1", Some("0.9.0"), Some(30.0), None),
            f("T-2", Some("0.10.0-dev"), None, None),
            f("T-3", Some("0.10.0"), Some(10.0), None),
            f("T-4", None, Some(5.0), None),
        ];
        let g = por_version(&filas);
        let ant =
            |v: &str| frente_a_anterior(&g, v).map(|(_, a)| a.and_then(|x| x.version.clone()));
        assert_eq!(ant("0.10.0"), Some(Some("0.10.0-dev".to_owned())));
        assert_eq!(ant("0.10.0-dev"), Some(Some("0.9.0".to_owned())));
        assert_eq!(ant("0.9.0"), Some(None));
        assert_eq!(ant("1.0.0"), None);
        // El grupo sin version nunca es la anterior porque `por_version` lo
        // deja al final (su test lo comprueba); aqui no hay nada que filtrar.

        let i = informe(&filas, "0.10.0", &[], false, &[]);
        let m = i
            .as_ref()
            .and_then(|i| cifra(i, "plan_a_finish_mediana_min"));
        assert_eq!(
            m.map(|c| (c.anterior, c.actual, c.delta())),
            Some((None, Some(10.0), None))
        );
        let i9 = informe(&filas, "0.9.0", &[], false, &[]);
        assert_eq!(i9.as_ref().map(|i| i.anterior.clone()), Some(None));
        let c = Cifra {
            nombre: "x".into(),
            anterior: Some(30.0),
            actual: Some(10.5),
        };
        assert_eq!(c.delta(), Some(-19.5));
        // El delta se redondea, no se trunca (MEN-4 de la ronda 1).
        let c = Cifra {
            nombre: "x".into(),
            anterior: Some(0.0),
            actual: Some(1.006),
        };
        assert_eq!(c.delta(), Some(1.01));
        assert_eq!(
            nombres_de_tokens(),
            CIFRAS
                .iter()
                .filter(|(n, _)| n.starts_with("tokens_"))
                .map(|(n, _)| (*n).to_owned())
                .collect::<Vec<_>>()
        );
    }

    /// Criterio 2 (test 2): la mediana por carril es la de `por_version`
    /// sobre las filas de ese carril; la CI suma una vez por PR y queda en
    /// `None` con lectura parcial o sin PR. Mutaciones: sumar el lote dos
    /// veces, tratar `None` como 0.
    #[test]
    fn carril_y_ci_por_version() {
        let filas = vec![
            f("T-1", Some("1.0.0"), Some(10.0), Some("rapido")),
            f("T-2", Some("1.0.0"), Some(30.0), Some("rapido")),
            f("T-3", Some("1.0.0"), Some(90.0), Some("completo")),
            f("T-4", Some("1.1.0"), Some(20.0), Some("rapido")),
            f("T-5", Some("1.1.0"), Some(40.0), None),
            f("T-6", Some("1.1.0"), Some(50.0), None),
        ];
        let ci = vec![
            CiDeTarea {
                id: "T-4".into(),
                pr: Some(7),
                repetidas: Some(2),
            },
            CiDeTarea {
                id: "T-5".into(),
                pr: Some(7),
                repetidas: Some(2),
            },
            CiDeTarea {
                id: "T-6".into(),
                pr: Some(8),
                repetidas: Some(1),
            },
            CiDeTarea {
                id: "T-1".into(),
                pr: None,
                repetidas: None,
            },
        ];
        let i = informe(&filas, "1.1.0", &ci, false, &[]);
        let par = |n: &str| {
            i.as_ref()
                .and_then(|i| cifra(i, n))
                .map(|c| (c.anterior, c.actual))
        };
        assert_eq!(
            par("plan_a_finish_mediana_min.carril=rapido"),
            Some((Some(20.0), Some(20.0)))
        );
        assert_eq!(
            par("plan_a_finish_mediana_min.carril=completo"),
            Some((Some(90.0), None))
        );
        assert_eq!(
            par("plan_a_finish_mediana_min.carril=sin_carril"),
            Some((None, Some(45.0)))
        );
        assert_eq!(par("ci_repetidas"), Some((None, Some(3.0))));
        let parcial = informe(&filas, "1.1.0", &ci, true, &[]);
        let ci_p = parcial
            .as_ref()
            .and_then(|i| cifra(i, "ci_repetidas"))
            .map(|c| c.actual);
        assert_eq!(ci_p, Some(None));
        // IMP-1 de la ronda 1: una terminada sin PR leido deja la cifra de
        // su version en `None`, no una suma parcial. Mutacion: saltarla.
        let mut ci_mixta = ci.clone();
        ci_mixta[2].pr = None;
        let mixta = informe(&filas, "1.1.0", &ci_mixta, false, &[]);
        let ci_m = mixta
            .as_ref()
            .and_then(|i| cifra(i, "ci_repetidas"))
            .map(|c| c.actual);
        assert_eq!(ci_m, Some(None));
        ci_mixta.pop();
        ci_mixta[2].pr = Some(8);
        let falta = informe(&filas, "1.1.0", &ci_mixta, false, &[]);
        assert_eq!(
            falta
                .as_ref()
                .and_then(|i| cifra(i, "ci_repetidas"))
                .map(|c| c.actual),
            Some(Some(3.0))
        );
    }

    /// IMP-2 de la ronda 1: los hallazgos se comparan por tarea con tabla,
    /// no en total (versiones de tamano distinto), y el informe dice sobre
    /// cuantas tareas. Mutacion: volver a la suma.
    #[test]
    fn hallazgos_por_tarea_con_tabla() {
        let con = |id: &str, v: &str, imp: u32| {
            let mut x = f(id, Some(v), None, None);
            x.rondas = Some(1);
            x.hallazgos = ResumenHallazgos {
                por_severidad: Some([0, imp, 0, 0]),
                sin_tabla: false,
            };
            x
        };
        let filas = vec![
            con("T-1", "1.0.0", 1),
            con("T-2", "1.0.0", 2),
            con("T-3", "1.0.0", 0),
            con("T-4", "1.1.0", 1),
            f("T-5", Some("1.1.0"), None, None),
        ];
        let i = informe(&filas, "1.1.0", &[], false, &[]);
        let par = |n: &str| {
            i.as_ref()
                .and_then(|i| cifra(i, n))
                .map(|c| (c.anterior, c.actual))
        };
        assert_eq!(
            par("hallazgos_importante_por_tarea"),
            Some((Some(1.0), Some(1.0)))
        );
        assert_eq!(par("tareas"), Some((Some(3.0), Some(2.0))));
        assert_eq!(
            par("tareas_con_tabla_hallazgos"),
            Some((Some(3.0), Some(1.0)))
        );
        assert_eq!(
            par("hallazgos_critico_por_tarea"),
            Some((Some(0.0), Some(0.0)))
        );
    }

    /// Criterio 2 (test 3): la externa solo aplica si sube el primer
    /// componente; sin fichero, pendiente; el nombre lleva la version entera
    /// (`v2.0.0`, no `v2.0.00` ni `v2.0.0-rc.1`). Mutacion: mirar el segundo
    /// componente.
    #[test]
    fn auditorias_por_nombre_y_version_mayor() {
        let n = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let hay = n(&[
            "AUDITORIA-EXTERNA-v2.0.0.md",
            "AUDITORIA-v2.0.0-2026-12-04.md",
        ]);
        let a = auditorias("2.0.0", Some("1.4.0"), &hay);
        assert_eq!(
            a.externa,
            Auditoria::Presente("AUDITORIA-EXTERNA-v2.0.0.md".into())
        );
        assert_eq!(
            a.interna,
            Auditoria::Presente("AUDITORIA-v2.0.0-2026-12-04.md".into())
        );
        assert_eq!(
            auditorias("2.1.0", Some("2.0.0"), &hay).externa,
            Auditoria::NoAplica
        );
        assert_eq!(
            auditorias("0.20.0", Some("0.19.0"), &hay).externa,
            Auditoria::NoAplica
        );
        assert_eq!(auditorias("1.0.0", None, &hay).externa, Auditoria::NoAplica);
        let otras = n(&[
            "AUDITORIA-v2.0.00.md",
            "AUDITORIA-EXTERNA-v2.0.0-rc.1.md",
            "AUDITORIA-v2.0.0-x.md",
        ]);
        let b = auditorias("2.0.0", Some("1.9.9"), &otras);
        assert_eq!(
            (b.interna.clave(), b.externa.clave()),
            ("pendiente", "pendiente")
        );
    }

    /// La fila `id` de `version` con una `## Duracion` de filas `total` y
    /// `agente` con esos relativos (las que vienen), o solo con motivo.
    fn con_duracion(id: &str, version: &str, total: Option<f64>, agente: Option<f64>) -> Fila {
        use crate::estimacion::duracion::{Duracion, FilaDuracion};
        let fila_de = |fase: &str, relativo: f64| FilaDuracion {
            fase: fase.to_owned(),
            estimado: 0,
            real: 0,
            error: 0,
            relativo,
            razon: 0.0,
        };
        let mut x = f(id, Some(version), None, None);
        let filas: Vec<FilaDuracion> = [("total", total), ("agente", agente)]
            .into_iter()
            .filter_map(|(fase, r)| r.map(|r| fila_de(fase, r)))
            .collect();
        let motivo = filas.is_empty().then(|| "sin-real:sin-review".to_owned());
        x.duracion = Some(Duracion {
            filas,
            motivo,
            sin_log: false,
        });
        x
    }

    /// TASK-090b, criterio 2: la calibracion de la version, del modelo
    /// (fila `total`) y del agente; los relativos dan cifras distintas para
    /// media (0,57: dos decimales), mediana (0,5), p80 (0,55) y p90 (1,5); 0,5 cuenta dentro
    /// y 0,55 fuera (MEN-1 de la ronda 1: el borde por los dos lados); el p80 del agente (0,4) no es su p90 (0,9)
    /// de ±50 % (E3, inclusivo); una `## Duracion` con solo motivo no entra
    /// en n; el delta frente a la anterior.
    #[test]
    fn informe_calibracion_del_modelo_y_del_agente() {
        let filas = vec![
            con_duracion("TASK-001", "1.1.0", Some(0.1), Some(0.1)),
            con_duracion("TASK-002", "1.1.0", Some(0.2), Some(0.9)),
            con_duracion("TASK-003", "1.1.0", Some(0.5), Some(0.3)),
            con_duracion("TASK-004", "1.1.0", Some(0.55), Some(0.4)),
            con_duracion("TASK-005", "1.1.0", Some(1.5), Some(0.2)),
            con_duracion("TASK-006", "1.1.0", None, None),
            con_duracion("TASK-007", "1.0.0", Some(3.0), None),
        ];
        let i = informe(&filas, "1.1.0", &[], false, &[]);
        let i = i.as_ref();
        let v = |n: &str| i.and_then(|i| cifra(i, n)).and_then(|c| c.actual);
        assert_eq!(v("estimacion_n"), Some(5.0));
        assert_eq!(v("estimacion_error_medio_relativo"), Some(0.57));
        assert_eq!(v("estimacion_error_mediana_relativo"), Some(0.5));
        assert_eq!(v("estimacion_error_p80_relativo"), Some(0.55));
        assert_eq!(v("estimacion_error_p90_relativo"), Some(1.5));
        assert_eq!(v("estimacion_pct_dentro_50"), Some(60.0));
        assert_eq!(v("estimacion_agente_n"), Some(5.0));
        assert_eq!(v("estimacion_agente_error_medio_relativo"), Some(0.38));
        assert_eq!(v("estimacion_agente_error_p80_relativo"), Some(0.4));
        assert_eq!(v("estimacion_agente_error_p90_relativo"), Some(0.9));
        assert_eq!(v("estimacion_agente_pct_dentro_50"), Some(80.0));
        let delta = i
            .and_then(|i| cifra(i, "estimacion_error_medio_relativo"))
            .and_then(Cifra::delta);
        assert_eq!(delta, Some(-2.43));
    }

    /// TASK-090b, criterio 2: sin ninguna `## Duracion` con filas (una sin
    /// la seccion y otra con solo motivo), n 0 y las diez cifras `None`
    /// (`—` al pintar), nunca 0.
    #[test]
    fn informe_sin_duracion_es_guion() {
        let filas = vec![
            f("TASK-001", Some("1.1.0"), None, None),
            con_duracion("TASK-002", "1.1.0", None, None),
        ];
        let i = informe(&filas, "1.1.0", &[], false, &[]);
        let cifras: Vec<(String, Option<f64>)> = i
            .map(|i| i.cifras)
            .unwrap_or_default()
            .into_iter()
            .filter(|c| c.nombre.starts_with("estimacion_"))
            .map(|c| (c.nombre, c.actual))
            .collect();
        assert_eq!(cifras.len(), 12, "{cifras:?}");
        for (nombre, actual) in &cifras {
            let esperado = nombre.ends_with("_n").then_some(0.0);
            assert_eq!(*actual, esperado, "{nombre}");
        }
    }
}
