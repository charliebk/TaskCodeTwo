//! Reparto en cadenas por persona (ADR F11-2 pieza 6; algoritmo y regla de
//! zonas de F1-17, puntos 10 y 11; TASK-273): un calculo puro, junto a
//! [`crate::grafo`] y [`crate::estimacion`], que no lee git.
//!
//! [`proponer`] reparte las tareas vivas sin terminar entre N personas
//! anonimas (1..N) con listas y tiempo simulado: una tarea arranca cuando
//! sus dependencias han terminado, hay una persona libre y ninguna en
//! ejecucion choca con ella por sus zonas (sin zona, choca con todas: D4a de
//! F1-17). Lo consumen `tc2 next --personas N` y el campo `reparto` del
//! contrato del panel, los dos por [`crate::situacion::reparto`]: la misma
//! salida por construccion (criterio 3).

use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde::Serialize;

use crate::contrato::Informe;
use crate::glob::{self, Mayusculas};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::siguiente as txt;
use crate::plan::plantillas::ZONAS;
use crate::solape::zonas_solapan;
use crate::tablero::sanear;
use crate::tarea::Cuerpo;

/// Minutos de una tarea sin estimacion ni `Duracion estimada` en su plan
/// (PoC D de F1-17; D3 del plan de TASK-273).
pub const MINUTOS_POR_DEFECTO: u64 = 55;

/// Caracteres como mucho de un ID en el aviso (texto ajeno, saneado).
const MAX_ID: usize = 20;

/// Las zonas de la seccion `## Zonas` de un `plan-final.md`: una glob por
/// linea `- `glob``. Sin seccion, sin elementos o con una glob que no
/// compila, `None`: falla cerrado, la tarea choca con todas (como
/// [`glob::casa_alguno`] con un glob invalido). Lee con [`Cuerpo::leer`],
/// que respeta las cercas de codigo.
pub fn zonas_del_plan(plan: &str) -> Option<Vec<String>> {
    let cuerpo = Cuerpo::leer(plan);
    let seccion = cuerpo.seccion(ZONAS)?;
    let mut zonas = Vec::new();
    for linea in seccion.texto.lines().skip(1) {
        let Some((zona, _)) = linea
            .trim()
            .strip_prefix("- `")
            .and_then(|r| r.split_once('`'))
        else {
            continue;
        };
        if zona.trim().is_empty() || glob::compilar(zona, Mayusculas::SegunSistema).is_err() {
            return None;
        }
        zonas.push(zona.to_owned());
    }
    (!zonas.is_empty()).then_some(zonas)
}

/// Una tarea que entra en el reparto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pieza {
    /// `TASK-NNN`.
    pub id: String,
    /// Las dependencias sin cumplir que tambien estan en el reparto.
    pub dependencias: Vec<String>,
    /// Lo que dura (una en curso cuenta entera, D3).
    pub minutos: u64,
    /// Sus zonas; `None`, sin zona: choca con todas.
    pub zonas: Option<Vec<String>>,
    /// En diseno, en curso o en revision: arranca antes que las demas.
    pub en_marcha: bool,
}

/// La cadena de una persona.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cadena {
    /// De 1 a N.
    pub persona: usize,
    /// Sus tareas, en el orden en que arrancan.
    pub tareas: Vec<String>,
    /// La suma de sus minutos.
    pub minutos: u64,
}

/// Una tarea que espera a una dependencia de otra cadena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Espera {
    /// La que espera.
    pub tarea: String,
    /// Su persona.
    pub persona: usize,
    /// La dependencia a la que espera.
    pub espera_a: String,
    /// La persona de la dependencia.
    pub de: usize,
}

/// Dos tareas de cadenas distintas cuyas zonas solapan (no
/// [`crate::solape::Solape`], que es el de `start` por el diff).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SolapeDeZonas {
    /// Las dos tareas, en el orden de trabajo.
    pub tareas: [String; 2],
    /// Sus personas.
    pub personas: [usize; 2],
    /// Las zonas que participan, ordenadas.
    pub zonas: Vec<String>,
}

/// El reparto propuesto (campo `reparto` del contrato v1 del panel).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Reparto {
    /// N usado.
    pub personas: usize,
    /// Una cadena por persona, de la 1 a la N (vacia si no le toca nada).
    pub cadenas: Vec<Cadena>,
    /// Las dependencias entre cadenas distintas.
    pub esperas: Vec<Espera>,
    /// Los pares de cadenas distintas cuyas zonas solapan.
    pub solapes: Vec<SolapeDeZonas>,
    /// Las tareas sin zona, en el orden de trabajo.
    pub choca_con_todas: Vec<String>,
    /// Minutos hasta que termina la ultima.
    pub total_min: u64,
    /// Minutos del camino mas largo por dependencias.
    pub camino_critico_min: u64,
}

/// Si `a` y `b` no pueden correr a la vez: sus zonas solapan, o alguna no
/// tiene zona (F1-17, D4a).
fn chocan(a: &Pieza, b: &Pieza) -> bool {
    match (&a.zonas, &b.zonas) {
        (Some(x), Some(y)) => !zonas_solapan(x, y).is_empty(),
        _ => true,
    }
}

/// Lo que queda de trabajo desde cada pieza por el camino mas largo de sus
/// dependientes, en minutos (bottom-level). Con `piezas` en orden de trabajo
/// basta una pasada; las demas solo acotan un ciclo, que no llega aqui (las
/// atascadas quedan fuera).
fn restante(piezas: &[Pieza], dependientes: &[Vec<usize>]) -> Vec<u64> {
    let mut largo: Vec<u64> = piezas.iter().map(|p| p.minutos).collect();
    for _ in 0..=piezas.len() {
        let mut cambio = false;
        for i in (0..piezas.len()).rev() {
            let m =
                piezas[i].minutos + dependientes[i].iter().map(|&j| largo[j]).max().unwrap_or(0);
            if m > largo[i] {
                largo[i] = m;
                cambio = true;
            }
        }
        if !cambio {
            break;
        }
    }
    largo
}

/// Reparte `piezas` (en el orden de trabajo de [`crate::grafo`]) entre
/// `personas` (como minimo 1) con listas y tiempo simulado (F1-17, punto
/// 10). Prioridad: en marcha primero; despues mas trabajo restante por el
/// camino mas largo; a igualdad, el orden de trabajo. La persona es la que
/// termino su dependencia, si esta libre; si no, la que lleva mas tiempo
/// libre (a igualdad, la de numero menor). Con una persona el total es la
/// suma.
pub fn proponer(piezas: &[Pieza], personas: usize) -> Reparto {
    let n = personas.max(1);
    let len = piezas.len();
    let mut indice: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, p) in piezas.iter().enumerate() {
        indice.entry(p.id.as_str()).or_insert(i);
    }
    let deps: Vec<Vec<usize>> = piezas
        .iter()
        .enumerate()
        .map(|(i, p)| {
            p.dependencias
                .iter()
                .filter_map(|d| indice.get(d.as_str()).copied())
                .filter(|&d| d != i)
                .collect()
        })
        .collect();
    let mut dependientes = vec![Vec::new(); len];
    for (i, ds) in deps.iter().enumerate() {
        for &d in ds {
            dependientes[d].push(i);
        }
    }
    let largo = restante(piezas, &dependientes);
    // (persona, inicio, fin) de cada pieza ya arrancada.
    let mut hecha: Vec<Option<(usize, u64, u64)>> = vec![None; len];
    let mut arranque = Vec::new();
    let mut libre = vec![0_u64; n];
    let mut t = 0;
    loop {
        loop {
            let lista = (0..len)
                .filter(|&i| {
                    hecha[i].is_none()
                        && deps[i]
                            .iter()
                            .all(|&d| hecha[d].is_some_and(|(_, _, f)| f <= t))
                        && !(0..len).any(|j| {
                            hecha[j].is_some_and(|(_, ini, f)| ini <= t && t < f)
                                && chocan(&piezas[i], &piezas[j])
                        })
                })
                .min_by_key(|&i| (!piezas[i].en_marcha, Reverse(largo[i]), i));
            let Some(i) = lista else { break };
            // R1-I1: una cadena lineal sigue con quien termino su
            // dependencia (la que acabo mas tarde; a igualdad, la persona de
            // numero menor) si esta libre; si no, la que lleva mas tiempo
            // libre. Asi no salen esperas cruzadas que no hacen falta.
            let suya = deps[i]
                .iter()
                .filter_map(|&d| hecha[d])
                .filter(|&(p, _, _)| libre[p] <= t)
                .max_by_key(|&(p, _, f)| (f, Reverse(p)))
                .map(|(p, _, _)| p);
            let Some(p) = suya.or_else(|| {
                (0..n)
                    .filter(|&p| libre[p] <= t)
                    .min_by_key(|&p| (libre[p], p))
            }) else {
                break;
            };
            let fin = t + piezas[i].minutos;
            hecha[i] = Some((p, t, fin));
            libre[p] = fin;
            arranque.push(i);
        }
        let pendientes = hecha.iter().any(Option::is_none);
        match hecha
            .iter()
            .flatten()
            .map(|&(_, _, f)| f)
            .filter(|&f| f > t)
            .min()
        {
            Some(siguiente) if pendientes => t = siguiente,
            _ => break,
        }
    }
    let persona = |i: usize| hecha[i].map(|(p, _, _)| p + 1);
    let cadenas = (0..n)
        .map(|p| {
            let suyas: Vec<usize> = arranque
                .iter()
                .copied()
                .filter(|&i| persona(i) == Some(p + 1))
                .collect();
            Cadena {
                persona: p + 1,
                tareas: suyas.iter().map(|&i| piezas[i].id.clone()).collect(),
                minutos: suyas.iter().map(|&i| piezas[i].minutos).sum(),
            }
        })
        .collect();
    let mut esperas = Vec::new();
    for (i, ds) in deps.iter().enumerate() {
        for &d in ds {
            if let (Some(p), Some(q)) = (persona(i), persona(d))
                && p != q
            {
                esperas.push(Espera {
                    tarea: piezas[i].id.clone(),
                    persona: p,
                    espera_a: piezas[d].id.clone(),
                    de: q,
                });
            }
        }
    }
    let mut solapes = Vec::new();
    for i in 0..len {
        for j in i + 1..len {
            let (Some(p), Some(q)) = (persona(i), persona(j)) else {
                continue;
            };
            let (Some(a), Some(b)) = (&piezas[i].zonas, &piezas[j].zonas) else {
                continue;
            };
            let zonas = zonas_solapan(a, b);
            if p != q && !zonas.is_empty() {
                solapes.push(SolapeDeZonas {
                    tareas: [piezas[i].id.clone(), piezas[j].id.clone()],
                    personas: [p, q],
                    zonas,
                });
            }
        }
    }
    Reparto {
        personas: n,
        cadenas,
        esperas,
        solapes,
        choca_con_todas: piezas
            .iter()
            .filter(|p| p.zonas.is_none())
            .map(|p| p.id.clone())
            .collect(),
        total_min: hecha
            .iter()
            .flatten()
            .map(|&(_, _, f)| f)
            .max()
            .unwrap_or(0),
        camino_critico_min: largo.iter().copied().max().unwrap_or(0),
    }
}

impl Reparto {
    /// Las claves del reparto en la linea de `next --personas N`: siempre
    /// `personas`, `cadena-1`..`cadena-N`, `total-min` y
    /// `camino-critico-min`; `esperas` (`A>B`), `solapes` (`A:B`) y
    /// `choca-con-todas` solo si no estan vacias.
    pub fn con_claves(&self, mut i: Informe) -> Informe {
        i = i.con("personas", self.personas.to_string());
        for c in &self.cadenas {
            i = i.con_lista(&format!("cadena-{}", c.persona), c.tareas.clone());
        }
        i = i
            .con("total-min", self.total_min.to_string())
            .con("camino-critico-min", self.camino_critico_min.to_string());
        let esperas: Vec<String> = self
            .esperas
            .iter()
            .map(|e| format!("{}>{}", e.tarea, e.espera_a))
            .collect();
        let solapes: Vec<String> = self
            .solapes
            .iter()
            .map(|s| format!("{}:{}", s.tareas[0], s.tareas[1]))
            .collect();
        for (clave, v) in [
            ("esperas", esperas),
            ("solapes", solapes),
            ("choca-con-todas", self.choca_con_todas.clone()),
        ] {
            if !v.is_empty() {
                i = i.con_lista(clave, v);
            }
        }
        i
    }

    /// Lo que se dice a la persona (criterio 2): el aviso de que las tareas
    /// sin zonas chocan con todas, con los IDs saneados (texto ajeno, F1-17
    /// punto 8). Sin ninguna, vacio.
    pub fn avisos(&self) -> Vec<Mensaje> {
        if self.choca_con_todas.is_empty() {
            return Vec::new();
        }
        let tareas: Vec<String> = self
            .choca_con_todas
            .iter()
            .map(|id| sanear(id, MAX_ID))
            .collect();
        vec![Mensaje::nuevo(&txt::AVISO_CHOCA_CON_TODAS).con("tareas", tareas.join(", "))]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieza(id: &str, minutos: u64, deps: &[&str], zonas: Option<&[&str]>) -> Pieza {
        Pieza {
            id: id.to_owned(),
            dependencias: crate::prueba::cadenas(deps),
            minutos,
            zonas: zonas.map(crate::prueba::cadenas),
            en_marcha: false,
        }
    }

    fn cadena(persona: usize, tareas: &[&str], minutos: u64) -> Cadena {
        Cadena {
            persona,
            tareas: crate::prueba::cadenas(tareas),
            minutos,
        }
    }

    /// C1: B (larga, `web/**`) y A (`core/a/**`) arrancan a la vez; C
    /// espera a las dos y sigue con la persona de B, la que acabo mas tarde
    /// (R1-I1): espera cruzada a A. D (`**`, choca con todas las zonas) no
    /// corre a la vez que C aunque haya persona libre. A sale en `solapes`
    /// con C y con D, que estan en la otra cadena; ni D>B ni C>B (misma
    /// cadena) son esperas.
    #[test]
    fn esperas_cruzadas_y_solapes_por_zonas() {
        let piezas = [
            pieza("TASK-001", 90, &[], Some(&["core/a/**"])),
            pieza("TASK-002", 100, &[], Some(&["web/**"])),
            pieza(
                "TASK-003",
                20,
                &["TASK-001", "TASK-002"],
                Some(&["core/a/x/**"]),
            ),
            pieza("TASK-004", 10, &["TASK-002"], Some(&["**"])),
        ];
        let r = proponer(&piezas, 2);
        let solape = |a: &str, b: &str, zonas: &[&str]| SolapeDeZonas {
            tareas: [a.to_owned(), b.to_owned()],
            personas: [2, 1],
            zonas: crate::prueba::cadenas(zonas),
        };
        assert_eq!(
            r,
            Reparto {
                personas: 2,
                cadenas: vec![
                    cadena(1, &["TASK-002", "TASK-003", "TASK-004"], 130),
                    cadena(2, &["TASK-001"], 90),
                ],
                esperas: vec![Espera {
                    tarea: "TASK-003".to_owned(),
                    persona: 1,
                    espera_a: "TASK-001".to_owned(),
                    de: 2,
                }],
                solapes: vec![
                    solape("TASK-001", "TASK-003", &["core/a/**", "core/a/x/**"]),
                    solape("TASK-001", "TASK-004", &["**", "core/a/**"]),
                ],
                choca_con_todas: Vec::new(),
                total_min: 130,
                camino_critico_min: 120,
            }
        );
        let linea = r
            .con_claves(Informe::nuevo("next", crate::contrato::Resultado::Ok))
            .linea();
        assert_eq!(
            linea,
            "next ok personas=2 cadena-1=TASK-002,TASK-003,TASK-004 cadena-2=TASK-001 total-min=130 camino-critico-min=120 esperas=TASK-003>TASK-001 solapes=TASK-001:TASK-003,TASK-001:TASK-004"
        );
    }

    /// R1-I1: una cadena lineal sigue con la persona que termino la
    /// dependencia: una sola cadena, sin esperas, y el total es la suma.
    #[test]
    fn cadena_lineal_sin_esperas() {
        let piezas = [
            pieza("TASK-001", 10, &[], Some(&["a/**"])),
            pieza("TASK-002", 10, &["TASK-001"], Some(&["b/**"])),
            pieza("TASK-003", 10, &["TASK-002"], Some(&["c/**"])),
        ];
        let r = proponer(&piezas, 2);
        assert_eq!(
            r.cadenas,
            [
                cadena(1, &["TASK-001", "TASK-002", "TASK-003"], 30),
                cadena(2, &[], 0)
            ]
        );
        assert!(r.esperas.is_empty(), "{r:?}");
        assert_eq!((r.total_min, r.camino_critico_min), (30, 30));
    }

    /// R1-M1: las en marcha arrancan antes que las demas aunque les quede
    /// menos trabajo.
    #[test]
    fn en_marcha_primero() {
        let mut en_curso = pieza("TASK-002", 10, &[], None);
        en_curso.en_marcha = true;
        let piezas = [pieza("TASK-001", 50, &[], None), en_curso];
        let r = proponer(&piezas, 1);
        assert_eq!(r.cadenas, [cadena(1, &["TASK-002", "TASK-001"], 60)]);
    }

    /// C2: sin zonas, las tareas chocan con todas y van en serie con
    /// cualquier N (D4a de F1-17); una con zona y otra sin zona tampoco
    /// corren a la vez.
    #[test]
    fn sin_zonas_choca_con_todas_y_va_en_serie() {
        let piezas = [
            pieza("TASK-001", 10, &[], None),
            pieza("TASK-002", 20, &[], None),
            pieza("TASK-003", 30, &[], None),
        ];
        let r = proponer(&piezas, 3);
        assert_eq!(r.choca_con_todas, ["TASK-001", "TASK-002", "TASK-003"]);
        assert_eq!((r.total_min, r.camino_critico_min), (60, 30));
        assert!(r.solapes.is_empty() && r.esperas.is_empty(), "{r:?}");
        assert_eq!(r.cadenas.len(), 3);
        let r = proponer(
            &[
                pieza("TASK-001", 10, &[], Some(&["web/**"])),
                pieza("TASK-002", 10, &[], None),
            ],
            2,
        );
        assert_eq!((r.total_min, r.choca_con_todas.len()), (20, 1), "{r:?}");
        let avisos: Vec<String> = r
            .avisos()
            .iter()
            .map(|m| m.texto(crate::i18n::Idioma::Es))
            .collect();
        assert_eq!(avisos.len(), 1);
        assert!(avisos[0].contains("TASK-002"), "{avisos:?}");
    }

    /// C1: la seccion `## Zonas` se lee con el lector de secciones (no la
    /// de dentro de una cerca), solo los elementos entre comillas
    /// invertidas; sin seccion, vacia o con una glob invalida, `None`.
    #[test]
    fn zonas_del_plan_lee_la_seccion() {
        let plan = "# Plan\n\n## Zonas\n\n- `crates/tc2/src/reparto.rs`\n- `crates/tc2/src/panel/**`\n\nTexto suelto sin comillas.\n- sin comillas\n\n## Riesgos\n\n- `no/es/zona`\n";
        assert_eq!(
            zonas_del_plan(plan),
            Some(crate::prueba::cadenas(&[
                "crates/tc2/src/reparto.rs",
                "crates/tc2/src/panel/**"
            ]))
        );
        assert_eq!(zonas_del_plan("# Plan\n\n## Riesgos\n\n- `a/**`\n"), None);
        assert_eq!(zonas_del_plan("# Plan\n\n## Zonas\n\nNinguna.\n"), None);
        assert_eq!(
            zonas_del_plan("# Plan\n\n## Zonas\n\n- `src/**`\n- `src/[`\n"),
            None
        );
        let cercado = "# Plan\n\n```\n## Zonas\n\n- `a/**`\n```\n";
        assert_eq!(zonas_del_plan(cercado), None);
    }
}
