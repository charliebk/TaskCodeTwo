//! Datos para medir el acierto de la eleccion de skills, agentes y modelo
//! (F8-6, RF-15; ADR F1-15 decision 12): que se eligio por rol, los
//! hallazgos unicos con su revisora, clase y ronda, los tokens de revision
//! por revisora y los escapados de puertas.
//!
//! Con eso, [`medir`] dice que valor rinde peor para su coste en cada
//! conjunto comparable (formula del plan de TASK-089, decidida por Carlos el
//! 2026-12-08): por grupo `(dimension, valor, rol, estrato)`, tokens medios
//! `T` y puntos medios `P` de los hallazgos (pesos [`PESO`]); indice
//! `T / (1 + P)` en la revision (mas hallazgos por token es mejor) y
//! `T × (1 + P)` en diseno e implementacion (con `P` de los defectos que
//! llegaron a la ronda 1). Mayor indice, peor.
//!
//! Puro: trabaja sobre lo que [`fila`](mod@super::fila) ya leyo.

use std::collections::{BTreeMap, BTreeSet};

use crate::hallazgos::Clase;
use crate::tarea::{Cuerpo, Documento, Rol};

use super::fila::Fila;
use super::hallazgos::HallazgoUnico;

/// Los roles, en el orden de [`DatosAcierto::eleccion`].
pub const ROLES: [&str; 3] = ["diseno", "implementacion", "revision"];

/// Agente de diseno que cubre la clase `puerta-seguridad` (F1-15, S03).
const AGENTE_RIESGOS: &str = "brainstorm-riesgos";

/// Aviso de la seleccion cuando `puertas-seguridad` no tiene revisora.
const AVISO_PUERTAS_SIN_REVISORA: &str = "dominio-sin-revisora:puertas-seguridad";

/// Lo elegido para un rol.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Eleccion {
    pub modelo: Option<String>,
    /// `modelo` es el usado (de `## Modelos`, TASK-185b) y no el anotado.
    pub modelo_usado: bool,
    pub agentes: Vec<String>,
    pub skills: Vec<String>,
    /// Ids de las filas de las tablas de F1-15 que se aplicaron (2.0).
    pub reglas: Vec<String>,
    pub avisos: Vec<String>,
    /// Con que tareas se compara: el `M0x` de `tabla-modelo` (2.0) o
    /// `016/<tipo>/<complejidad>` (0.16); `None` si no hay.
    pub estrato: Option<String>,
}

/// Lo que se cruza de una tarea para medir el acierto.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DatosAcierto {
    /// Por rol, en el orden de [`ROLES`].
    pub eleccion: [Eleccion; 3],
    /// Hallazgos unicos; `None` sin dato (sin informes o sin tabla).
    pub hallazgos: Option<Vec<HallazgoUnico>>,
    /// Tokens de las filas de revision de `## Coste`, por revisora.
    pub tokens_revisora: BTreeMap<String, u64>,
    /// Escapados de puertas (2.0); `None` en la 0.16, que no anota la
    /// eleccion de diseno ni los avisos.
    pub escapados: Option<u32>,
}

impl Eleccion {
    fn de_rol(r: &Rol) -> Self {
        // Revision: el agente singular de F1-9 tambien es un agente elegido.
        let mut agentes = r.agentes.clone();
        if let Some(a) = &r.agente
            && !agentes.contains(a)
        {
            agentes.push(a.clone());
        }
        Eleccion {
            modelo: r.modelo.clone(),
            modelo_usado: false,
            agentes,
            skills: r.skills.clone(),
            reglas: r.reglas.clone(),
            avisos: r.avisos.clone(),
            estrato: r.reglas.first().filter(|id| id.starts_with('M')).cloned(),
        }
    }
}

/// La eleccion por rol de `doc`: `roles` en el formato 2; en el 1,
/// `modelo_sugerido` para los tres roles, `skills_recomendados` en la
/// implementacion y `agente_revisor` en la revision.
///
/// El modelo de cada rol es el usado en su fase cuando `## Modelos` lo dice
/// ([`Cuerpo::modelo_usado_en`]); si no, el anotado (TASK-185b).
pub fn eleccion(doc: &Documento) -> [Eleccion; 3] {
    let (Documento::Formato2(_, cuerpo) | Documento::Formato1(_, cuerpo)) = doc;
    let mut e = anotada(doc);
    for (rol, e) in ROLES.iter().zip(e.iter_mut()) {
        if let Some(m) = cuerpo.modelo_usado_en(rol) {
            e.modelo = Some(m);
            e.modelo_usado = true;
        }
    }
    e
}

/// La eleccion anotada en el frontmatter.
fn anotada(doc: &Documento) -> [Eleccion; 3] {
    match doc {
        Documento::Formato2(t, _) => [
            Eleccion::de_rol(&t.roles.diseno),
            Eleccion::de_rol(&t.roles.implementacion),
            Eleccion::de_rol(&t.roles.revision),
        ],
        Documento::Formato1(t, _) => {
            let base = Eleccion {
                modelo: Some(t.modelo_sugerido.clone()).filter(|m| !m.is_empty()),
                estrato: Some(format!(
                    "016/{}/{}",
                    t.tipo,
                    t.complejidad.as_deref().unwrap_or("-")
                )),
                ..Eleccion::default()
            };
            let mut implementacion = base.clone();
            implementacion.skills.clone_from(&t.skills_recomendados);
            let mut revision = base.clone();
            revision.agentes = vec![t.agente_revisor.clone()]
                .into_iter()
                .filter(|a| !a.is_empty())
                .collect();
            [base, implementacion, revision]
        }
    }
}

/// Tokens de las filas `revision` de `## Coste` por revisora; las filas sin
/// revisora (`-`) o sin total entero no cuentan.
pub fn tokens_por_revisora(cuerpo: &Cuerpo) -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    for f in cuerpo.costes() {
        // La lectura de cifras es la unica (`FilaCoste::cifras`, Regla 4D):
        // una fila que la 0.16 no leeria no suma.
        if f.fase == "revision"
            && !f.revisor.is_empty()
            && f.revisor != "-"
            && let Some(c) = f.cifras()
        {
            let v: &mut u64 = m.entry(f.revisor.to_owned()).or_default();
            *v = v.saturating_add(c.total);
        }
    }
    m
}

/// Escapados (F1-15 decision 12): hallazgos IMPORTANTES o CRITICOS de clase
/// `puerta-seguridad` cuando el diseno no lanzo el rol de riesgos o la
/// revision avisa de que `puertas-seguridad` no tiene revisora. Las demas
/// clases no cuentan: el ADR solo fija su rol de diseno para puertas.
pub fn escapados(eleccion: &[Eleccion; 3], hallazgos: &[HallazgoUnico]) -> u32 {
    let [diseno, _, revision] = eleccion;
    let sin_riesgos = !diseno
        .agentes
        .iter()
        .any(|a| a.rsplit(':').next() == Some(AGENTE_RIESGOS));
    let sin_revisora = revision
        .avisos
        .iter()
        .any(|a| a == AVISO_PUERTAS_SIN_REVISORA);
    if !(sin_riesgos || sin_revisora) {
        return 0;
    }
    let n = hallazgos
        .iter()
        .filter(|h| h.clase == Some(Clase::PuertaSeguridad) && matches!(h.severidad, Some(0 | 1)))
        .count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Peso de cada severidad: CRITICO, IMPORTANTE, MENOR y desconocida (el
/// orden de [`super::SEVERIDADES`]).
pub const PESO: [u64; 4] = [5, 3, 1, 0];

/// Tareas con dato que necesita un grupo para entrar en la comparacion.
pub const N_MIN: usize = 3;

/// Cuantas veces el indice del mejor tiene que ser el del peor para que la
/// diferencia sea clara.
pub const UMBRAL_CLARO: f64 = 1.5;

/// Las dimensiones que se comparan, en el orden de la salida.
pub const DIMENSIONES: [&str; 4] = ["modelo", "agente", "skill", "revisora"];

/// Estrato de un rol sin estrato anotado.
const SIN_ESTRATO: &str = "-";

/// Un valor elegido y lo que costo y dio en sus tareas.
#[derive(Debug, Clone, PartialEq)]
pub struct Grupo {
    pub valor: String,
    /// Tareas con tokens y hallazgos.
    pub n: usize,
    /// De esas, en cuantas el modelo es el usado y no el anotado (solo en
    /// la dimension `modelo`; en las demas, 0).
    pub n_usado: usize,
    pub tokens_medios: f64,
    pub puntos_medios: f64,
    /// Coste por resultado: mayor, peor.
    pub indice: f64,
}

/// Lo que se concluye de un conjunto comparable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Veredicto {
    /// Un solo valor: no hay con que comparar.
    SinContraste,
    /// Menos de dos grupos con [`N_MIN`] tareas.
    SinDatosSuficientes,
    /// El de mayor indice no llega a [`UMBRAL_CLARO`] veces el del mejor.
    SinDiferenciaClara(String),
    /// El valor que rinde peor para su coste, con diferencia clara.
    Clara(String),
}

impl Veredicto {
    /// Como se escribe en la salida.
    pub fn texto(&self) -> &'static str {
        match self {
            Veredicto::SinContraste => "sin-contraste",
            Veredicto::SinDatosSuficientes => "sin-datos-suficientes",
            Veredicto::SinDiferenciaClara(_) => "sin-diferencia-clara",
            Veredicto::Clara(_) => "clara",
        }
    }

    /// El valor de mayor indice, si se llego a comparar.
    pub fn peor(&self) -> Option<&str> {
        match self {
            Veredicto::SinDiferenciaClara(v) | Veredicto::Clara(v) => Some(v),
            _ => None,
        }
    }
}

/// Los grupos de una `(dimension, rol, estrato)` y su veredicto.
#[derive(Debug, Clone, PartialEq)]
pub struct Conjunto {
    pub dimension: &'static str,
    pub rol: &'static str,
    pub estrato: String,
    /// Por valor, en orden.
    pub grupos: Vec<Grupo>,
    pub veredicto: Veredicto,
}

impl Conjunto {
    /// `dimension:valor:rol:estrato` del peor con diferencia clara.
    pub fn culpable(&self) -> Option<String> {
        match &self.veredicto {
            Veredicto::Clara(v) => Some(format!(
                "{}:{v}:{}:{}",
                self.dimension, self.rol, self.estrato
            )),
            _ => None,
        }
    }
}

fn puntos<'a>(hs: impl Iterator<Item = &'a HallazgoUnico>) -> u64 {
    hs.map(|h| PESO[h.severidad.unwrap_or(3).min(3)]).sum()
}

/// Muestras `(tokens, puntos, modelo usado)` por `(dimension, rol, estrato,
/// valor)`, en indices de [`DIMENSIONES`] y [`ROLES`].
type Muestras = BTreeMap<(usize, usize, String, String), Vec<(u64, u64, bool)>>;

fn muestras_de(f: &Fila, m: &mut Muestras) {
    let Some(hs) = f.acierto.hallazgos.as_deref() else {
        return;
    };
    for (r, e) in f.acierto.eleccion.iter().enumerate() {
        let estrato = e.estrato.clone().unwrap_or_else(|| SIN_ESTRATO.to_owned());
        if let Some(t) = f.tokens[r] {
            let p = if r == 2 {
                puntos(hs.iter())
            } else {
                puntos(hs.iter().filter(|h| h.primera_ronda == 1))
            };
            let valores: BTreeSet<(usize, &str)> = e
                .modelo
                .iter()
                .map(|v| (0, v.as_str()))
                .chain(e.agentes.iter().map(|v| (1, v.as_str())))
                .chain(e.skills.iter().map(|v| (2, v.as_str())))
                .collect();
            for (d, v) in valores {
                m.entry((d, r, estrato.clone(), v.to_owned()))
                    .or_default()
                    .push((t, p, d == 0 && e.modelo_usado));
            }
        }
        if r == 2 {
            let revisoras: BTreeSet<&str> = hs
                .iter()
                .map(|h| h.revisora.as_str())
                .chain(f.acierto.tokens_revisora.keys().map(String::as_str))
                .filter(|v| !v.is_empty())
                .collect();
            for rev in revisoras {
                if let Some(&t) = f.acierto.tokens_revisora.get(rev) {
                    let p = puntos(hs.iter().filter(|h| h.revisora == rev));
                    m.entry((3, 2, estrato.clone(), rev.to_owned()))
                        .or_default()
                        .push((t, p, false));
                }
            }
        }
    }
}

fn media(xs: impl Iterator<Item = u64>, n: usize) -> f64 {
    // Suma entera: el resultado no depende del orden de las tareas.
    let s: u128 = xs.map(u128::from).sum();
    s as f64 / n.max(1) as f64
}

fn veredicto(grupos: &[Grupo]) -> Veredicto {
    if grupos.len() < 2 {
        return Veredicto::SinContraste;
    }
    let mut elegibles: Vec<&Grupo> = grupos.iter().filter(|g| g.n >= N_MIN).collect();
    if elegibles.len() < 2 {
        return Veredicto::SinDatosSuficientes;
    }
    elegibles.sort_by(|a, b| {
        b.indice
            .total_cmp(&a.indice)
            .then(a.n.cmp(&b.n))
            .then(a.valor.cmp(&b.valor))
    });
    let peor = elegibles[0];
    let mejor = elegibles
        .iter()
        .map(|g| g.indice)
        .fold(f64::INFINITY, f64::min);
    if peor.indice > mejor && peor.indice >= UMBRAL_CLARO * mejor {
        Veredicto::Clara(peor.valor.clone())
    } else {
        Veredicto::SinDiferenciaClara(peor.valor.clone())
    }
}

/// Solo cuentan las terminadas: una tarea a medias tiene la revision
/// incompleta y contaria como «sin defectos» (IMP-1 de la ronda 1).
fn terminadas(filas: &[Fila]) -> impl Iterator<Item = &Fila> {
    filas.iter().filter(|f| f.estado == crate::tarea::TERMINADA)
}

/// Los conjuntos comparables de las tareas terminadas de `filas`, en orden
/// de dimension, rol, estrato y valor (no depende del orden de las filas).
pub fn medir(filas: &[Fila]) -> Vec<Conjunto> {
    let mut m = Muestras::new();
    for f in terminadas(filas) {
        muestras_de(f, &mut m);
    }
    let mut conjuntos: BTreeMap<(usize, usize, String), Vec<Grupo>> = BTreeMap::new();
    for ((d, r, estrato, valor), ms) in m {
        let n = ms.len();
        let n_usado = ms.iter().filter(|x| x.2).count();
        let tokens_medios = media(ms.iter().map(|x| x.0), n);
        let puntos_medios = media(ms.iter().map(|x| x.1), n);
        let indice = if r == 2 {
            tokens_medios / (1.0 + puntos_medios)
        } else {
            tokens_medios * (1.0 + puntos_medios)
        };
        conjuntos.entry((d, r, estrato)).or_default().push(Grupo {
            valor,
            n,
            n_usado,
            tokens_medios,
            puntos_medios,
            indice,
        });
    }
    conjuntos
        .into_iter()
        .map(|((d, r, estrato), grupos)| Conjunto {
            dimension: DIMENSIONES[d],
            rol: ROLES[r],
            estrato,
            veredicto: veredicto(&grupos),
            grupos,
        })
        .collect()
}

/// Los escapados de las tareas terminadas de `filas`: el total y las
/// tareas con alguno.
pub fn escapados_de(filas: &[Fila]) -> (u32, Vec<(&str, &str, u32)>) {
    let tareas: Vec<(&str, &str, u32)> = terminadas(filas)
        .filter_map(|f| {
            f.acierto
                .escapados
                .filter(|n| *n > 0)
                .map(|n| (f.proyecto.as_str(), f.id.as_str(), n))
        })
        .collect();
    (tareas.iter().map(|t| t.2).sum(), tareas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metricas::fila::fila_vacia;

    /// Una tarea con tokens de revision `t`, revisora `rev` con esos tokens
    /// y un hallazgo de severidad `sev` (o ninguno), en el estrato `M02`.
    fn tarea(id: &str, modelo: &str, t: u64, sev: Option<usize>) -> Fila {
        let mut f = fila_vacia("p", id, "terminada", [None, None, Some(t), None, None]);
        f.acierto.eleccion[2].modelo = Some(modelo.to_owned());
        f.acierto.eleccion[2].estrato = Some("M02".to_owned());
        f.acierto.hallazgos = Some(
            sev.map(|s| HallazgoUnico {
                revisora: "rev".to_owned(),
                id: "X-1".to_owned(),
                severidad: Some(s),
                clase: None,
                primera_ronda: 1,
            })
            .into_iter()
            .collect(),
        );
        f
    }

    fn revision_de_modelos(c: &[Conjunto]) -> &Conjunto {
        c.iter()
            .find(|c| c.dimension == "modelo" && c.rol == "revision")
            .unwrap_or_else(|| unreachable!("sin conjunto de modelos de revision"))
    }

    /// TASK-185b, criterio 2: con un modelo usado (opus, de `## Modelos`)
    /// distinto del anotado (sonnet), el rol de revision mide el usado y lo
    /// marca; los roles sin `## Modelos` siguen con el anotado; y el grupo
    /// cuenta en cuantas tareas el modelo es el usado.
    #[test]
    fn el_modelo_usado_gana_al_anotado() -> Result<(), Box<dyn std::error::Error>> {
        let md = crate::metricas::fila::tests::md_016(&[]).replace(
            "## Transiciones",
            "## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T10:00:00Z | revision | agente:r1 | 1 | 1 | 1 | 1 | - | 4 | 1 | rev |

## Modelos

| fuente | modelo |
|---|---|
| agente:r1 | opus |

## Transiciones",
        );
        let [d, i, r] = eleccion(&crate::tarea::leer(&md)?);
        assert_eq!((r.modelo.as_deref(), r.modelo_usado), (Some("opus"), true));
        assert_eq!(
            (i.modelo.as_deref(), i.modelo_usado),
            (Some("sonnet"), false)
        );
        assert_eq!(
            (d.modelo.as_deref(), d.modelo_usado),
            (Some("sonnet"), false)
        );

        let mut filas = vec![tarea("A", "opus", 10, None), tarea("B", "opus", 10, None)];
        filas[0].acierto.eleccion[2].modelo_usado = true;
        let c = medir(&filas);
        let g = &revision_de_modelos(&c).grupos[0];
        assert_eq!((g.valor.as_str(), g.n, g.n_usado), ("opus", 2, 1));
        Ok(())
    }

    /// TASK-089b, criterio 1: el peor es el de mayor indice, con diferencia
    /// clara, y el resultado no cambia al permutar las tareas.
    #[test]
    fn peor_es_el_de_mayor_indice_y_es_determinista() {
        let mut filas = Vec::new();
        for k in 0..3 {
            // opus: 300 tokens y un IMPORTANTE (indice 300 / 4 = 75).
            filas.push(tarea(&format!("A{k}"), "opus", 300, Some(1)));
            // haiku: 100 tokens y un MENOR (100 / 2 = 50).
            filas.push(tarea(&format!("B{k}"), "haiku", 100, Some(2)));
            // sonnet: 400 tokens sin hallazgos (400 / 1 = 400); el peor no
            // es el primero por orden alfabetico, que es el desempate.
            filas.push(tarea(&format!("C{k}"), "sonnet", 400, None));
        }
        let c = medir(&filas);
        let m = revision_de_modelos(&c);
        assert_eq!(m.veredicto, Veredicto::Clara("sonnet".to_owned()));
        assert_eq!(m.culpable().as_deref(), Some("modelo:sonnet:revision:M02"));
        let mut al_reves = filas.clone();
        al_reves.reverse();
        al_reves.swap(0, 4);
        assert_eq!(medir(&al_reves), c);
    }

    /// TASK-089b, criterio 1: con menos de `N_MIN` tareas por grupo, o con un
    /// solo valor, no se nombra culpable.
    #[test]
    fn bajo_n_min_no_se_nombra_culpable() {
        let dos: Vec<Fila> = (0..2)
            .flat_map(|k| {
                [
                    tarea(&format!("A{k}"), "opus", 900, None),
                    tarea(&format!("B{k}"), "sonnet", 10, Some(0)),
                ]
            })
            .collect();
        let c = medir(&dos);
        assert_eq!(
            revision_de_modelos(&c).veredicto,
            Veredicto::SinDatosSuficientes
        );
        assert_eq!(revision_de_modelos(&c).culpable(), None);
        let uno: Vec<Fila> = (0..5)
            .map(|k| tarea(&format!("A{k}"), "opus", 900, None))
            .collect();
        assert_eq!(
            revision_de_modelos(&medir(&uno)).veredicto,
            Veredicto::SinContraste
        );
    }

    /// TASK-089b, criterio 1 (IMP-2 y H1 a H4 de la ronda 1): las
    /// dimensiones agente y skill del rol, y revisora con sus propios tokens
    /// y solo sus hallazgos; sin estrato, `-`; severidad desconocida pesa 0;
    /// una revisora sin nombre no entra; las no terminadas no cuentan.
    #[test]
    fn dimensiones_agente_skill_y_revisora() {
        let hallazgo = |rev: &str, sev: Option<usize>| HallazgoUnico {
            revisora: rev.to_owned(),
            id: format!("{rev}-1"),
            severidad: sev,
            clase: None,
            primera_ronda: 1,
        };
        let una = |id: &str, estado: &str| {
            let mut f = fila_vacia("p", id, estado, [None, Some(50), None, None, None]);
            f.acierto.eleccion[1].agentes = vec!["ag".to_owned()];
            f.acierto.eleccion[1].skills = vec!["sk".to_owned()];
            f.acierto.tokens_revisora = [("ra", 300), ("rb", 100), ("", 7)]
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v))
                .collect();
            f.acierto.hallazgos = Some(vec![hallazgo("ra", Some(1)), hallazgo("rb", None)]);
            f
        };
        let mut filas: Vec<Fila> = (0..3).map(|k| una(&format!("T{k}"), "terminada")).collect();
        filas.push(una("C", "en-revision"));
        let c = medir(&filas);
        let grupo = |d: &str, rol: &str, v: &str| {
            c.iter()
                .filter(|c| c.dimension == d && c.rol == rol && c.estrato == "-")
                .flat_map(|c| c.grupos.iter())
                .find(|g| g.valor == v)
                .map(|g| (g.n, g.tokens_medios, g.puntos_medios))
        };
        // Implementacion: un IMPORTANTE de ronda 1 (3) y uno sin severidad (0).
        assert_eq!(
            grupo("agente", "implementacion", "ag"),
            Some((3, 50.0, 3.0))
        );
        assert_eq!(grupo("skill", "implementacion", "sk"), Some((3, 50.0, 3.0)));
        // Revisora: sus tokens y solo sus hallazgos.
        assert_eq!(grupo("revisora", "revision", "ra"), Some((3, 300.0, 3.0)));
        assert_eq!(grupo("revisora", "revision", "rb"), Some((3, 100.0, 0.0)));
        assert_eq!(grupo("revisora", "revision", ""), None);
        let revisoras = c.iter().find(|c| c.dimension == "revisora");
        // ra: 300 / 4 = 75; rb: 100 / 1 = 100, el peor, sin llegar a 1,5x.
        assert_eq!(
            revisoras.map(|c| &c.veredicto),
            Some(&Veredicto::SinDiferenciaClara("rb".to_owned()))
        );
    }

    /// H2 y H3 de la ronda 1: con indices empatados no hay diferencia clara,
    /// y el peor es el de menos tareas y, a igual `n`, el primero por nombre.
    #[test]
    fn empates_sin_diferencia_y_con_desempate() {
        let iguales = |nombres: &[(&str, usize)]| {
            let filas: Vec<Fila> = nombres
                .iter()
                .flat_map(|(m, n)| (0..*n).map(move |k| tarea(&format!("{m}{k}"), m, 100, None)))
                .collect();
            revision_de_modelos(&medir(&filas)).veredicto.clone()
        };
        assert_eq!(
            iguales(&[("opus", 3), ("sonnet", 4)]),
            Veredicto::SinDiferenciaClara("opus".to_owned())
        );
        assert_eq!(
            iguales(&[("sonnet", 4), ("opus", 5)]),
            Veredicto::SinDiferenciaClara("sonnet".to_owned())
        );
        assert_eq!(
            iguales(&[("opus", 3), ("haiku", 3)]),
            Veredicto::SinDiferenciaClara("haiku".to_owned())
        );
        // Todos a indice 0 (cero tokens): 0 >= 1,5 x 0, pero no hay peor.
        let ceros: Vec<Fila> = ["opus", "haiku"]
            .iter()
            .flat_map(|m| (0..3).map(move |k| tarea(&format!("{m}{k}"), m, 0, None)))
            .collect();
        assert_eq!(
            revision_de_modelos(&medir(&ceros)).veredicto,
            Veredicto::SinDiferenciaClara("haiku".to_owned())
        );
    }

    /// H4 de la ronda 1: una tarea con un escapado cuenta; con cero, no; una
    /// no terminada, tampoco.
    #[test]
    fn escapados_de_cuenta_desde_uno() {
        let con = |id: &str, estado: &str, n: Option<u32>| {
            let mut f = fila_vacia("p", id, estado, [None; 5]);
            f.acierto.escapados = n;
            f
        };
        let filas = [
            con("A", "terminada", Some(1)),
            con("B", "terminada", Some(0)),
            con("C", "terminada", None),
            con("D", "en-revision", Some(4)),
        ];
        assert_eq!(escapados_de(&filas), (1, vec![("p", "A", 1)]));
    }

    /// TASK-089b, criterio 2: pesos 5/3/1/0, `N_MIN = 3`, `UMBRAL_CLARO = 1.5`
    /// e indice exacto; la banda clara empieza justo en 1,5.
    #[test]
    fn formula_fija_pesos_y_umbrales() {
        assert_eq!(PESO, [5, 3, 1, 0]);
        assert_eq!(N_MIN, 3);
        assert!((UMBRAL_CLARO - 1.5).abs() < f64::EPSILON);
        // Un CRITICO (5 puntos) y 600 tokens: 600 / (1 + 5) = 100.
        let filas: Vec<Fila> = (0..3)
            .flat_map(|k| {
                [
                    tarea(&format!("A{k}"), "opus", 600, Some(0)),
                    // 150 / (1 + 0) = 150: justo 1,5 veces 100, clara.
                    tarea(&format!("B{k}"), "sonnet", 150, None),
                ]
            })
            .collect();
        let c = medir(&filas);
        let m = revision_de_modelos(&c);
        let indice = |v: &str| m.grupos.iter().find(|g| g.valor == v).map(|g| g.indice);
        assert_eq!(indice("opus"), Some(100.0));
        assert_eq!(indice("sonnet"), Some(150.0));
        assert_eq!(m.veredicto, Veredicto::Clara("sonnet".to_owned()));
        // 149 tokens: 1,49 veces, sin diferencia clara.
        let filas: Vec<Fila> = (0..3)
            .flat_map(|k| {
                [
                    tarea(&format!("A{k}"), "opus", 600, Some(0)),
                    tarea(&format!("B{k}"), "sonnet", 149, None),
                ]
            })
            .collect();
        let c = medir(&filas);
        assert_eq!(
            revision_de_modelos(&c).veredicto,
            Veredicto::SinDiferenciaClara("sonnet".to_owned())
        );
        // En diseno el indice multiplica: 100 tokens y un MENOR de ronda 1
        // dan 100 x (1 + 1) = 200; uno de ronda 2 no cuenta.
        let mut f = fila_vacia("p", "D", "terminada", [Some(100), None, None, None, None]);
        f.acierto.eleccion[0].modelo = Some("opus".to_owned());
        let menor = |ronda| HallazgoUnico {
            revisora: "rev".to_owned(),
            id: format!("M-{ronda}"),
            severidad: Some(2),
            clase: None,
            primera_ronda: ronda,
        };
        f.acierto.hallazgos = Some(vec![menor(1), menor(2)]);
        let c = medir(&[f]);
        let d = c
            .iter()
            .find(|c| c.dimension == "modelo" && c.rol == "diseno")
            .and_then(|c| c.grupos.first())
            .map(|g| g.indice);
        assert_eq!(d, Some(200.0));
    }

    fn h(id: &str, sev: usize, clase: Clase) -> HallazgoUnico {
        HallazgoUnico {
            revisora: "code-quality-reviewer".to_owned(),
            id: id.to_owned(),
            severidad: Some(sev),
            clase: Some(clase),
            primera_ronda: 1,
        }
    }

    fn roles(diseno: &[&str], avisos: &[&str]) -> [Eleccion; 3] {
        let mut e: [Eleccion; 3] = Default::default();
        e[0].agentes = crate::prueba::cadenas(diseno);
        e[2].avisos = crate::prueba::cadenas(avisos);
        e
    }

    /// TASK-089a, criterio 3: solo cuentan IMPORTANTES y CRITICOS de
    /// `puerta-seguridad`, y solo sin el rol de riesgos o con el aviso de
    /// dominio sin revisora.
    #[test]
    fn escapados_de_puertas() {
        let hs = [
            h("IMP-1", 1, Clase::PuertaSeguridad),
            h("CRI-1", 0, Clase::PuertaSeguridad),
            h("MEN-1", 2, Clase::PuertaSeguridad),
            h("IMP-2", 1, Clase::Correccion),
        ];
        let con_riesgos = [
            "taskcode-plugin:brainstorm-arquitectura",
            "taskcode-plugin:brainstorm-riesgos",
        ];
        assert_eq!(escapados(&roles(&con_riesgos, &[]), &hs), 0);
        assert_eq!(
            escapados(
                &roles(&["taskcode-plugin:brainstorm-arquitectura"], &[]),
                &hs
            ),
            2
        );
        assert_eq!(
            escapados(&roles(&con_riesgos, &[AVISO_PUERTAS_SIN_REVISORA]), &hs),
            2
        );
        assert_eq!(
            escapados(
                &roles(&con_riesgos, &["dominio-sin-revisora:rendimiento"]),
                &hs
            ),
            0
        );
        assert_eq!(escapados(&roles(&[], &[]), &hs[3..]), 0);
    }
}
