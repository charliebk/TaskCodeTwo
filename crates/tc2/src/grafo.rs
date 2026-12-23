//! Nucleo puro del orden de trabajo (F3-3; lo reutiliza `roadmap`, F3-4).
//!
//! El oraculo es `orden_de_trabajo` de `scripts/grafo-tareas.py` de ToolsaWeb
//! (D1 de TASK-030): Kahn con prioridad sobre todas las tareas no
//! descartadas, terminadas incluidas, de modo que una dependencia terminada
//! de un hito posterior retrasa a quien depende de ella. A igualdad, primero
//! la del hito anterior (por la posicion de su titulo `### Hn — titulo`, no
//! por su numero; D2) y luego la de numero y sufijo menores (D4: no hay
//! campo `prioridad`).
//!
//! - Lista para empezar: `planificada` con todas sus dependencias existentes
//!   `terminada`. Una dependencia inexistente no bloquea (aviso); una
//!   descartada sale del orden pero bloquea (D3, aviso); una ilegible
//!   tambien bloquea (no se sabe si esta terminada).
//! - Ciclo: sus tareas, y las que dependen de ellas, quedan `atascadas`,
//!   fuera del orden y de las listas.
//!
//! Hoja pura: no lee git ni la rama de estado.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use crate::roadmap::zona;
use crate::tarea::{
    DESCARTADA, Documento, EN_CURSO, EN_DISENO, EN_REVISION, PLANIFICADA, TERMINADA,
};

/// Estados de las tareas que alguien lleva entre manos.
pub const EN_MARCHA: [&str; 3] = [EN_DISENO, EN_CURSO, EN_REVISION];

/// Si una tarea cuenta para el orden, esta descartada o no se pudo leer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fase {
    /// No descartada, con su `estado`.
    Viva(String),
    /// Descartada: fuera del orden, pero bloquea a quien dependa de ella.
    Descartada,
    /// Su `tarea.md` no se entiende: fuera del orden y, como no se sabe si
    /// esta terminada, bloquea a quien dependa de ella (quien la lee la
    /// avisa aparte).
    Ilegible,
}

/// Lo minimo de una tarea para ordenarla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nodo {
    /// `TASK-NNN` o `TASK-NNNa`.
    pub id: String,
    /// Hito (`sprint` del frontmatter).
    pub sprint: u32,
    /// Viva con su estado, o descartada.
    pub fase: Fase,
    /// IDs de los que depende, tal como estan en el frontmatter.
    pub dependencias: Vec<String>,
}

impl Nodo {
    /// Proyecta un `tarea.md` leido. En formato 1 (0.16) se descarta con la
    /// etiqueta `descartada`; en formato 2, con el estado `descartada`.
    pub fn de(doc: &Documento) -> Self {
        match doc {
            Documento::Formato1(t, _) => Self {
                id: t.id.clone(),
                sprint: t.sprint,
                fase: if t.etiquetas.iter().any(|e| e == DESCARTADA) {
                    Fase::Descartada
                } else {
                    Fase::Viva(t.estado.clone())
                },
                dependencias: t.dependencias.clone(),
            },
            Documento::Formato2(t, _) => Self {
                id: t.id.clone(),
                sprint: t.sprint,
                fase: if t.estado == DESCARTADA {
                    Fase::Descartada
                } else {
                    Fase::Viva(t.estado.clone())
                },
                dependencias: t.dependencias.clone(),
            },
        }
    }

    /// Nodo de un `tarea.md` ilegible de la carpeta `id`: sin hito ni
    /// dependencias conocidos.
    pub fn ilegible(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            sprint: 0,
            fase: Fase::Ilegible,
            dependencias: Vec::new(),
        }
    }

    /// Estado si esta viva.
    pub fn estado(&self) -> Option<&str> {
        match &self.fase {
            Fase::Viva(e) => Some(e),
            Fase::Descartada | Fase::Ilegible => None,
        }
    }
}

/// Orden de los hitos: la posicion de su titulo `### Hn — titulo` (D2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hitos {
    posicion: BTreeMap<u32, usize>,
    titulos: BTreeMap<u32, String>,
}

impl Hitos {
    /// Hitos de las lineas `### Hn — titulo` de `texto`, en su orden; si un
    /// hito sale dos veces vale su primera posicion (como el oraculo).
    pub fn de_titulos(texto: &str) -> Self {
        let mut posicion = BTreeMap::new();
        let mut titulos = BTreeMap::new();
        for (h, titulo) in texto.lines().filter_map(hito_de_linea) {
            let n = posicion.len();
            posicion.entry(h).or_insert(n);
            titulos.entry(h).or_insert_with(|| titulo.to_owned());
        }
        Self { posicion, titulos }
    }

    /// Hitos de la zona manual (`<!-- manual:inicio ... -->` hasta
    /// `<!-- manual:fin -->`) de un `ROADMAP.md`, con la lectura tolerante de
    /// [`zona::interior_tolerante`]: un fin suelto no corta y una segunda
    /// zona se suma (un hito repetido vale por su primera posicion). Sin
    /// zona, ninguno.
    pub fn del_roadmap(texto: &str) -> Self {
        Self::de_titulos(&zona::interior_tolerante(texto))
    }

    /// Titulo del hito `h`, si lo tiene (el de su primera linea).
    pub fn titulo(&self, h: u32) -> Option<&str> {
        self.titulos.get(&h).map(String::as_str)
    }

    /// Si no hay ningun titulo.
    pub fn es_vacio(&self) -> bool {
        self.posicion.is_empty()
    }

    /// Los hitos con titulo, en su orden (el de la zona manual).
    pub fn numeros(&self) -> Vec<u32> {
        let mut v: Vec<(usize, u32)> = self.posicion.iter().map(|(h, p)| (*p, *h)).collect();
        v.sort_unstable();
        v.into_iter().map(|(_, h)| h).collect()
    }

    /// Si el hito `h` tiene titulo.
    pub fn tiene(&self, h: u32) -> bool {
        self.posicion.contains_key(&h)
    }

    /// Rango del hito `h`: su posicion si tiene titulo; si no, detras de
    /// todos por su numero; sin titulos, su numero.
    pub fn rango(&self, h: u32) -> u64 {
        match self.posicion.get(&h) {
            Some(p) => u64::try_from(*p).unwrap_or(u64::MAX),
            None if self.posicion.is_empty() => u64::from(h),
            None => 1_000_000 + u64::from(h),
        }
    }
}

/// `### H<n> — <titulo>` (raya U+2014 entre espacios, titulo no vacio):
/// el hito y su titulo sin espacios al final.
fn hito_de_linea(l: &str) -> Option<(u32, &str)> {
    let resto = l.strip_prefix("### H")?;
    let fin = resto
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(resto.len());
    let (cifras, titulo) = resto.split_at(fin);
    let titulo = titulo.strip_prefix(" \u{2014} ")?;
    if cifras.is_empty() || titulo.trim_end_matches('\r').is_empty() {
        return None;
    }
    Some((cifras.parse().ok()?, titulo.trim_end()))
}

/// Avisos del calculo: no frenan, pero se dicen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Avisos {
    /// `TASK-A>TASK-B`: A depende de B, que no existe (no bloquea).
    pub dependencias_inexistentes: Vec<String>,
    /// `TASK-A>TASK-B`: A depende de B, descartada (bloquea, D3).
    pub depende_de_descartada: Vec<String>,
    /// Hitos con tareas en el orden y sin titulo `### Hn — titulo`.
    pub hitos_sin_titulo: Vec<u32>,
    /// IDs que salen en mas de un nodo: cuenta el primero y el resto no se
    /// ignora en silencio.
    pub duplicadas: Vec<String>,
}

/// Resultado del orden de trabajo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Orden {
    /// Tareas no descartadas en el orden en que se hacen.
    pub orden: Vec<String>,
    /// Las que un ciclo deja sin orden (las del ciclo y las que dependen de
    /// ellas), por prioridad.
    pub atascadas: Vec<String>,
    /// Avisos.
    pub avisos: Avisos,
}

/// Clave de prioridad: (rango del hito, numero, sufijo, ID).
type Clave = (u64, u64, String, String);

/// Numero y sufijo de `TASK-NNNa`; sin cifras, al final.
pub(crate) fn numero_y_sufijo(id: &str) -> (u64, String) {
    let resto = id.strip_prefix("TASK-").unwrap_or(id);
    let fin = resto
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(resto.len());
    let (cifras, sufijo) = resto.split_at(fin);
    (cifras.parse().unwrap_or(u64::MAX), sufijo.to_owned())
}

/// Indice por ID (si un ID se repite vale el primero).
fn indice(nodos: &[Nodo]) -> BTreeMap<&str, &Nodo> {
    let mut idx = BTreeMap::new();
    for n in nodos {
        idx.entry(n.id.as_str()).or_insert(n);
    }
    idx
}

/// Orden de trabajo de `nodos` con el orden de `hitos` (Kahn con montículo,
/// O((n+e) log n)).
pub fn orden_de_trabajo(nodos: &[Nodo], hitos: &Hitos) -> Orden {
    let idx = indice(nodos);
    let clave = |n: &Nodo| -> Clave {
        let (num, suf) = numero_y_sufijo(&n.id);
        (hitos.rango(n.sprint), num, suf, n.id.clone())
    };
    let vivas: BTreeMap<&str, &Nodo> = idx
        .iter()
        .filter(|(_, n)| matches!(n.fase, Fase::Viva(_)))
        .map(|(k, n)| (*k, *n))
        .collect();
    let mut avisos = Avisos::default();
    let mut vistos = BTreeSet::new();
    let duplicadas: BTreeSet<&str> = nodos
        .iter()
        .map(|n| n.id.as_str())
        .filter(|id| !vistos.insert(*id))
        .collect();
    avisos.duplicadas = duplicadas.into_iter().map(str::to_owned).collect();
    let mut faltan: BTreeMap<&str, usize> = BTreeMap::new();
    let mut dependientes: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (id, n) in &vivas {
        let deps: BTreeSet<&str> = n.dependencias.iter().map(String::as_str).collect();
        let mut cuenta = 0;
        for d in deps {
            match idx.get(d).map(|m| &m.fase) {
                None => avisos.dependencias_inexistentes.push(format!("{id}>{d}")),
                Some(Fase::Descartada) => {
                    avisos.depende_de_descartada.push(format!("{id}>{d}"));
                }
                // Ya avisada como ilegible por quien la leyo; bloquea en
                // `listas`.
                Some(Fase::Ilegible) => {}
                Some(Fase::Viva(_)) => {
                    cuenta += 1;
                    dependientes.entry(d).or_default().push(id);
                }
            }
        }
        faltan.insert(id, cuenta);
    }
    let mut monticulo: BinaryHeap<Reverse<Clave>> = vivas
        .values()
        .filter(|n| faltan.get(n.id.as_str()) == Some(&0))
        .map(|n| Reverse(clave(n)))
        .collect();
    let mut orden = Vec::with_capacity(vivas.len());
    while let Some(Reverse((_, _, _, id))) = monticulo.pop() {
        if let Some(us) = dependientes.get(id.as_str()) {
            for u in us {
                if let Some(c) = faltan.get_mut(u) {
                    *c = c.saturating_sub(1);
                    if *c == 0
                        && let Some(n) = vivas.get(u)
                    {
                        monticulo.push(Reverse(clave(n)));
                    }
                }
            }
        }
        orden.push(id);
    }
    let puestas: BTreeSet<&str> = orden.iter().map(String::as_str).collect();
    let mut atascadas: Vec<&Nodo> = vivas
        .values()
        .filter(|n| !puestas.contains(n.id.as_str()))
        .copied()
        .collect();
    atascadas.sort_by_key(|n| clave(n));
    let sin_titulo: BTreeSet<u32> = orden
        .iter()
        .filter_map(|id| idx.get(id.as_str()))
        .map(|n| n.sprint)
        .filter(|h| !hitos.tiene(*h))
        .collect();
    avisos.hitos_sin_titulo = sin_titulo.into_iter().collect();
    Orden {
        orden,
        atascadas: atascadas.into_iter().map(|n| n.id.clone()).collect(),
        avisos,
    }
}

/// Si una dependencia deja empezar a quien depende de ella: no existe (no
/// bloquea; se avisa aparte) o esta terminada. Una descartada o ilegible
/// bloquea. La regla es una sola para `next`, `roadmap` y `start` (F3-6).
pub fn dependencia_cumplida(dep: Option<&Nodo>) -> bool {
    dep.is_none_or(|m| m.estado() == Some(TERMINADA))
}

/// Las listas para empezar, en el orden de trabajo: `planificada` y con
/// todas sus dependencias existentes terminadas (una descartada bloquea).
pub fn listas(o: &Orden, nodos: &[Nodo]) -> Vec<String> {
    let idx = indice(nodos);
    o.orden
        .iter()
        .filter(|id| {
            idx.get(id.as_str()).is_some_and(|n| {
                n.estado() == Some(PLANIFICADA)
                    && n.dependencias
                        .iter()
                        .all(|d| dependencia_cumplida(idx.get(d.as_str()).copied()))
            })
        })
        .cloned()
        .collect()
}

/// Lo que le falta a cada tarea viva sin terminar para poder empezar: sus
/// dependencias que no cumplen [`dependencia_cumplida`] (sin terminar,
/// descartadas o ilegibles), en el orden del frontmatter y sin repetir. Las
/// que no esperan nada no salen. Es la regla de [`listas`], dicha por ID.
pub fn faltan(nodos: &[Nodo]) -> BTreeMap<String, Vec<String>> {
    let idx = indice(nodos);
    let mut faltan = BTreeMap::new();
    for n in idx.values() {
        if !matches!(n.estado(), Some(e) if e != TERMINADA) {
            continue;
        }
        let mut sin: Vec<String> = Vec::new();
        for d in &n.dependencias {
            if !dependencia_cumplida(idx.get(d.as_str()).copied()) && !sin.contains(d) {
                sin.push(d.clone());
            }
        }
        if !sin.is_empty() {
            faltan.insert(n.id.clone(), sin);
        }
    }
    faltan
}

/// Las que estan en diseno, en curso o en revision: primero las del orden
/// de trabajo y luego las que un ciclo deja atascadas (TASK-121), que alguien
/// lleva entre manos aunque no tengan orden.
pub fn en_marcha(o: &Orden, nodos: &[Nodo]) -> Vec<String> {
    let idx = indice(nodos);
    o.orden
        .iter()
        .chain(&o.atascadas)
        .filter(|id| {
            idx.get(id.as_str())
                .and_then(|n| n.estado())
                .is_some_and(|e| EN_MARCHA.contains(&e))
        })
        .cloned()
        .collect()
}

/// Un ciclo del grafo (`aristas[i]`: de quien depende `i`), cerrado (el
/// primero se repite al final), o `None`. Iterativo: 200 entradas en
/// cadena no gastan pila.
pub(crate) fn ciclo(aristas: &[Vec<usize>]) -> Option<Vec<usize>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Color {
        Blanco,
        Gris,
        Negro,
    }
    let mut color = vec![Color::Blanco; aristas.len()];
    for raiz in 0..aristas.len() {
        if color[raiz] != Color::Blanco {
            continue;
        }
        // Pila de (nodo, siguiente arista por mirar).
        let mut pila: Vec<(usize, usize)> = vec![(raiz, 0)];
        color[raiz] = Color::Gris;
        while let Some((nodo, k)) = pila.last_mut() {
            let nodo = *nodo;
            let Some(&sig) = aristas.get(nodo).and_then(|a| a.get(*k)) else {
                color[nodo] = Color::Negro;
                pila.pop();
                continue;
            };
            *k += 1;
            match color.get(sig) {
                Some(Color::Blanco) => {
                    color[sig] = Color::Gris;
                    pila.push((sig, 0));
                }
                Some(Color::Gris) => {
                    let desde = pila.iter().position(|(n, _)| *n == sig).unwrap_or(0);
                    let mut c: Vec<usize> = pila[desde..].iter().map(|(n, _)| *n).collect();
                    c.push(sig);
                    return Some(c);
                }
                _ => {}
            }
        }
    }
    None
}

/// Un ciclo cerrado que pasa por `raiz` (`[raiz, .., raiz]`), o `None`.
/// Un ciclo ajeno, aunque se alcance desde `raiz`, no cuenta; una
/// autodependencia (`raiz` entre sus propias aristas) si. Iterativo.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "lo estrena `tc2 dependencias` (TASK-252)")
)]
pub(crate) fn ciclo_por(aristas: &[Vec<usize>], raiz: usize) -> Option<Vec<usize>> {
    if raiz >= aristas.len() {
        return None;
    }
    let mut visto = vec![false; aristas.len()];
    // Pila de (nodo, siguiente arista por mirar).
    let mut pila: Vec<(usize, usize)> = vec![(raiz, 0)];
    while let Some((nodo, k)) = pila.last_mut() {
        let nodo = *nodo;
        let Some(&sig) = aristas.get(nodo).and_then(|a| a.get(*k)) else {
            pila.pop();
            continue;
        };
        *k += 1;
        if sig == raiz {
            let mut c: Vec<usize> = pila.iter().map(|(n, _)| *n).collect();
            c.push(raiz);
            return Some(c);
        }
        if let Some(v) = visto.get_mut(sig)
            && !*v
        {
            *v = true;
            pila.push((sig, 0));
        }
    }
    None
}

/// Instantanea de ToolsaWeb (D1): el lector de `tareas.tsv` de los tests de
/// integracion, el mismo fichero (4D-91). En ese commit
/// `grafo-tareas.py --comprobar` sale 0. Fuera de `mod tests`: alli la ruta
/// pasaria por `src/grafo/tests/`, que no existe, y en Linux y macOS
/// `cargo fmt` no la resuelve (TASK-114).
#[cfg(test)]
#[path = "../tests/comun/toolsaweb.rs"]
#[allow(dead_code, clippy::panic)]
mod toolsaweb;

#[cfg(test)]
mod tests {
    use super::*;

    fn n(id: &str, sprint: u32, estado: &str, deps: &[&str]) -> Nodo {
        Nodo {
            id: id.to_owned(),
            sprint,
            fase: if estado == DESCARTADA {
                Fase::Descartada
            } else {
                Fase::Viva(estado.to_owned())
            },
            dependencias: crate::prueba::cadenas(deps),
        }
    }

    use crate::prueba::cadenas as ids;

    /// El caso de las autopruebas del oraculo (`probar`, «Roadmap»): la
    /// dependencia manda sobre el numero; a igualdad, hito y numero menores.
    #[test]
    fn orden_como_el_oraculo() {
        let nodos = [
            n("TASK-020", 1, "planificada", &[]),
            n("TASK-016", 0, "planificada", &["TASK-030"]),
            n("TASK-030", 0, "planificada", &[]),
            n("TASK-001", 0, "terminada", &[]),
            n("TASK-014", 0, "en-diseno", &["TASK-001"]),
            n("TASK-006", 0, "descartada", &[]),
        ];
        let o = orden_de_trabajo(&nodos, &Hitos::de_titulos("### H0 — Base\n"));
        assert_eq!(
            o.orden,
            ids(&["TASK-001", "TASK-014", "TASK-030", "TASK-016", "TASK-020"])
        );
        assert_eq!(listas(&o, &nodos), ids(&["TASK-030", "TASK-020"]));
        assert_eq!(en_marcha(&o, &nodos), ids(&["TASK-014"]));
        assert_eq!(o.avisos.hitos_sin_titulo, [1]);
    }

    /// C2: una dependencia inexistente no bloquea y se avisa.
    #[test]
    fn dependencia_inexistente_no_bloquea_y_avisa() {
        let nodos = [n("TASK-002", 0, "planificada", &["TASK-099"])];
        let o = orden_de_trabajo(&nodos, &Hitos::default());
        assert_eq!(listas(&o, &nodos), ids(&["TASK-002"]));
        assert_eq!(
            o.avisos.dependencias_inexistentes,
            ids(&["TASK-002>TASK-099"])
        );
        assert!(o.atascadas.is_empty());
    }

    /// C2: una dependencia descartada sale del orden pero bloquea (D3), y
    /// se avisa; la descartada no sale en ninguna lista.
    #[test]
    fn dependencia_descartada_bloquea_y_avisa() {
        let nodos = [
            n("TASK-001", 0, "descartada", &[]),
            n("TASK-002", 0, "planificada", &["TASK-001"]),
            n("TASK-003", 0, "planificada", &[]),
        ];
        let o = orden_de_trabajo(&nodos, &Hitos::default());
        assert_eq!(o.orden, ids(&["TASK-002", "TASK-003"]));
        assert_eq!(listas(&o, &nodos), ids(&["TASK-003"]));
        assert_eq!(o.avisos.depende_de_descartada, ids(&["TASK-002>TASK-001"]));
    }

    /// La regla de una dependencia (F3-6): inexistente o terminada deja
    /// empezar; cualquier otro estado, descartada o ilegible, no.
    #[test]
    fn dependencia_cumplida_inexistente_o_terminada() {
        assert!(dependencia_cumplida(None));
        assert!(dependencia_cumplida(Some(&n(
            "TASK-001",
            0,
            TERMINADA,
            &[]
        ))));
        for e in [
            "planificada",
            "en-diseno",
            "en-curso",
            "en-revision",
            DESCARTADA,
        ] {
            assert!(
                !dependencia_cumplida(Some(&n("TASK-001", 0, e, &[]))),
                "{e}"
            );
        }
        assert!(!dependencia_cumplida(Some(&Nodo::ilegible("TASK-001"))));
    }

    /// Un ID repetido no se ignora en silencio: vale el primero y se avisa.
    #[test]
    fn id_repetido_avisa() {
        let nodos = [
            n("TASK-001", 0, "planificada", &[]),
            n("TASK-001", 0, "terminada", &[]),
            n("TASK-002", 0, "planificada", &["TASK-001"]),
        ];
        let o = orden_de_trabajo(&nodos, &Hitos::default());
        assert_eq!(o.avisos.duplicadas, ids(&["TASK-001"]));
        assert_eq!(listas(&o, &nodos), ids(&["TASK-001"]));
    }

    /// Una dependencia ilegible no es inexistente: bloquea, sin aviso de
    /// inexistente ni de descartada (el aviso es `ilegibles=`).
    #[test]
    fn dependencia_ilegible_bloquea() {
        let nodos = [
            Nodo::ilegible("TASK-001"),
            n("TASK-002", 0, "planificada", &["TASK-001"]),
        ];
        let o = orden_de_trabajo(&nodos, &Hitos::default());
        assert_eq!(o.orden, ids(&["TASK-002"]));
        assert!(listas(&o, &nodos).is_empty());
        assert!(o.avisos.dependencias_inexistentes.is_empty());
        assert!(o.avisos.depende_de_descartada.is_empty());
    }

    /// C2: un ciclo deja atascadas sus tareas y las que dependen de ellas,
    /// fuera de las listas; el resto sigue.
    #[test]
    fn ciclo_deja_atascadas() {
        let nodos = [
            n("TASK-001", 0, "planificada", &["TASK-002"]),
            n("TASK-002", 0, "planificada", &["TASK-001"]),
            n("TASK-003", 0, "planificada", &["TASK-002"]),
            n("TASK-004", 0, "planificada", &[]),
            n("TASK-005", 0, "planificada", &["TASK-005"]),
        ];
        let o = orden_de_trabajo(&nodos, &Hitos::default());
        assert_eq!(o.orden, ids(&["TASK-004"]));
        assert_eq!(
            o.atascadas,
            ids(&["TASK-001", "TASK-002", "TASK-003", "TASK-005"])
        );
        assert_eq!(listas(&o, &nodos), ids(&["TASK-004"]));
    }

    /// C2: una dependencia terminada de un hito posterior retrasa a quien
    /// depende de ella (el Kahn incluye las terminadas, como el oraculo).
    #[test]
    fn dependencia_terminada_de_un_hito_posterior_retrasa() {
        let nodos = [
            n("TASK-001", 0, "planificada", &["TASK-009"]),
            n("TASK-002", 1, "planificada", &[]),
            n("TASK-009", 2, "terminada", &[]),
        ];
        let o = orden_de_trabajo(&nodos, &Hitos::default());
        assert_eq!(o.orden, ids(&["TASK-002", "TASK-009", "TASK-001"]));
        assert_eq!(listas(&o, &nodos), ids(&["TASK-002", "TASK-001"]));
        // Por numero de hito y sin titulos, sin el retraso iria primera.
        let sola = [n("TASK-001", 0, "planificada", &[]), nodos[1].clone()];
        let o = orden_de_trabajo(&sola, &Hitos::default());
        assert_eq!(o.orden, ids(&["TASK-001", "TASK-002"]));
    }

    /// C2: los IDs con sufijo van tras su numero y antes del siguiente; los
    /// de cuatro cifras, por numero (no como texto).
    #[test]
    fn ids_con_sufijo_y_de_cuatro_cifras() {
        let nodos = [
            n("TASK-1000", 0, "planificada", &[]),
            n("TASK-013", 0, "planificada", &[]),
            n("TASK-012b", 0, "planificada", &[]),
            n("TASK-012", 0, "planificada", &[]),
            n("TASK-012a", 0, "planificada", &["TASK-012b"]),
            n("TASK-999", 0, "planificada", &[]),
        ];
        let o = orden_de_trabajo(&nodos, &Hitos::default());
        assert_eq!(
            o.orden,
            ids(&[
                "TASK-012",
                "TASK-012b",
                "TASK-012a",
                "TASK-013",
                "TASK-999",
                "TASK-1000"
            ])
        );
        // TASK-012a espera a TASK-012b, que no esta terminada.
        assert!(!listas(&o, &nodos).contains(&"TASK-012a".to_owned()));
    }

    /// C2: un hito sin titulo va detras de todos los que lo tienen, por su
    /// numero, y se avisa; el orden de los titulados es el de sus titulos.
    #[test]
    fn hito_sin_titulo_va_detras_y_avisa() {
        let hitos = Hitos::de_titulos("### H0 — Base\nx\n### H14 — Motor\n### H1 — IDE\n");
        let nodos = [
            n("TASK-001", 7, "planificada", &[]),
            n("TASK-002", 1, "planificada", &[]),
            n("TASK-003", 14, "planificada", &[]),
            n("TASK-004", 3, "planificada", &[]),
        ];
        let o = orden_de_trabajo(&nodos, &hitos);
        assert_eq!(
            o.orden,
            ids(&["TASK-003", "TASK-002", "TASK-004", "TASK-001"])
        );
        assert_eq!(o.avisos.hitos_sin_titulo, [3, 7]);
        assert_eq!([hitos.rango(0), hitos.rango(14), hitos.rango(1)], [0, 1, 2]);
        assert_eq!(hitos.rango(7), 1_000_000 + 7);
        // Sin ningun titulo, el numero.
        assert_eq!(Hitos::default().rango(7), 7);
    }

    #[test]
    fn hitos_de_la_zona_manual_del_roadmap() {
        let r = "# Roadmap\n### H9 — Fuera\n<!-- manual:inicio (se edita a mano) -->\n## Hitos\n\
                 ### H2 — Dos\n### H1 — Uno\n### H3 —\n### Hx — Mal\n### H2 — Otra vez\n\
                 <!-- manual:fin -->\n### H8 — Fuera\n";
        let h = Hitos::del_roadmap(r);
        assert_eq!([h.rango(2), h.rango(1)], [0, 1]);
        assert!(!h.tiene(9) && !h.tiene(8) && !h.tiene(3));
        assert!(Hitos::del_roadmap("### H1 — Sin zona\n").es_vacio());
        assert_eq!(
            (h.titulo(2), h.titulo(1), h.titulo(9)),
            (Some("Dos"), Some("Uno"), None)
        );
    }

    /// TASK-121 (C1): un fin de zona suelto no corta la lectura y una
    /// segunda zona manual se suma a la primera.
    #[test]
    fn del_roadmap_tolera_fin_suelto_y_suma_zonas() {
        let r = "<!-- manual:fin -->\n<!-- manual:inicio -->\n### H1 — Uno\n<!-- manual:fin -->\n\
                 ### H7 — Fuera\n<!-- manual:inicio -->\n### H2 — Dos\n### H1 — Otra vez\n\
                 <!-- manual:fin -->\n";
        let h = Hitos::del_roadmap(r);
        assert_eq!([h.rango(1), h.rango(2)], [0, 1]);
        assert!(!h.tiene(7));
        assert_eq!(h.titulo(1), Some("Uno"));
    }

    /// TASK-121 (C4): una tarea en curso dentro de un ciclo sigue en marcha,
    /// detras de las del orden.
    #[test]
    fn en_curso_en_ciclo_sale_en_marcha() {
        let nodos = [
            n("TASK-001", 0, "en-curso", &["TASK-002"]),
            n("TASK-002", 0, "planificada", &["TASK-001"]),
            n("TASK-003", 0, "en-revision", &[]),
        ];
        let o = orden_de_trabajo(&nodos, &Hitos::default());
        assert_eq!(o.atascadas, ids(&["TASK-001", "TASK-002"]));
        assert_eq!(en_marcha(&o, &nodos), ids(&["TASK-003", "TASK-001"]));
    }

    /// TASK-121 (C5): en formato 1, la etiqueta `descartada` manda sobre
    /// `estado: terminada`: sale del orden y bloquea a quien dependa de ella,
    /// con aviso. Diferencia conocida con el oraculo, donde no bloquea
    /// (TASK-030).
    #[test]
    fn descartada_por_etiqueta_y_terminada_bloquea() {
        let v1 = "---\nid: TASK-001\ntitulo: \"t\"\ntipo: feature\nsprint: 0\netiquetas: [descartada]\n\
                  complejidad: null\nmodelo_sugerido: sonnet\nestado: terminada\nplan_aprobado: true\n\
                  rama: feature/task-001-t\nasignado_a: null\nagente_revisor: general-purpose\n\
                  skills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\n\
                  revision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\n\
                  tokens_revision: null\ncreado: 2026-01-01\nactualizado: 2026-01-01\n\
                  dependencias: []\n---\n";
        let d = crate::tarea::leer(v1);
        assert!(d.is_ok(), "{d:?}");
        let Ok(d) = d else { return };
        let nodos = [Nodo::de(&d), n("TASK-002", 0, "planificada", &["TASK-001"])];
        assert_eq!(nodos[0].fase, Fase::Descartada);
        let o = orden_de_trabajo(&nodos, &Hitos::default());
        assert_eq!(o.orden, ids(&["TASK-002"]));
        assert!(listas(&o, &nodos).is_empty());
        assert_eq!(o.avisos.depende_de_descartada, ids(&["TASK-002>TASK-001"]));
    }

    #[test]
    fn nodo_de_los_dos_formatos() {
        let v1 = "---\nid: TASK-005\ntitulo: \"t\"\ntipo: feature\nsprint: 2\netiquetas: [x, descartada]\n\
                  complejidad: null\nmodelo_sugerido: sonnet\nestado: planificada\nplan_aprobado: false\n\
                  rama: feature/task-005-t\nasignado_a: null\nagente_revisor: general-purpose\n\
                  skills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\n\
                  revision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\n\
                  tokens_revision: null\ncreado: 2026-01-01\nactualizado: 2026-01-01\n\
                  dependencias: [TASK-001]\n---\n";
        let d = crate::tarea::leer(v1);
        assert!(d.is_ok(), "{d:?}");
        let Ok(d) = d else { return };
        let nodo = Nodo::de(&d);
        assert_eq!(
            (nodo.id.as_str(), nodo.sprint, &nodo.fase),
            ("TASK-005", 2, &Fase::Descartada)
        );
        assert_eq!(nodo.dependencias, ids(&["TASK-001"]));
        let mut t = crate::tarea::Tarea::nueva("TASK-006", "t", "2026-01-01");
        t.estado = DESCARTADA.to_owned();
        let d2 = Documento::Formato2(t.clone(), crate::tarea::Cuerpo::leer(""));
        assert_eq!(Nodo::de(&d2).fase, Fase::Descartada);
        t.estado = "en-curso".to_owned();
        let d2 = Documento::Formato2(t, crate::tarea::Cuerpo::leer(""));
        assert_eq!(Nodo::de(&d2).estado(), Some("en-curso"));
    }

    use super::toolsaweb::{self, TW_ESPERADO, TW_HITOS, TW_TAREAS};

    /// Los nodos de las filas de `tareas.tsv`.
    fn nodos_tsv(tsv: &str) -> Vec<Nodo> {
        toolsaweb::leer(tsv)
            .into_iter()
            .map(|f| Nodo {
                id: f.id,
                sprint: f.sprint,
                fase: if f.descartada {
                    Fase::Descartada
                } else {
                    Fase::Viva(f.estado)
                },
                dependencias: f.dependencias,
            })
            .collect()
    }

    /// Un sprint que no es un numero es un fixture roto, no un nodo al final.
    #[test]
    #[should_panic(expected = "sprint no numerico")]
    fn tsv_con_sprint_no_numerico_es_fixture_roto() {
        nodos_tsv("TASK-001\tx\ten-curso\tno\t\n");
    }

    /// IDs de la linea `- **<titulo>:** TASK-1 (x), TASK-2` del ROADMAP.
    fn linea_esperada(titulo: &str) -> Vec<String> {
        crate::roadmap::generar::ids_de_la_linea(TW_ESPERADO, titulo).unwrap_or_default()
    }

    /// C1: el nucleo da exactamente las listas del ROADMAP de ToolsaWeb,
    /// en el mismo orden, y las en marcha.
    #[test]
    fn toolsaweb_listas_y_en_marcha_como_su_roadmap() {
        assert!(TW_TAREAS.starts_with("# ToolsaWeb 1fc94425964a5d33b5e2c3c4c39691dbd580c641"));
        let nodos = nodos_tsv(TW_TAREAS);
        assert_eq!(nodos.len(), 404);
        let hitos = Hitos::de_titulos(TW_HITOS);
        let o = orden_de_trabajo(&nodos, &hitos);
        let esperadas = linea_esperada("Listas para empezar");
        assert_eq!(esperadas.len(), 54);
        assert_eq!(listas(&o, &nodos), esperadas);
        assert_eq!(en_marcha(&o, &nodos), linea_esperada("En marcha"));
        assert!(o.atascadas.is_empty());
        assert!(o.avisos.hitos_sin_titulo.is_empty());
        assert!(o.avisos.dependencias_inexistentes.is_empty());
        // Ordenar los hitos por su numero no lo da (H14 va tras H0).
        let por_numero = orden_de_trabajo(&nodos, &Hitos::default());
        assert_ne!(listas(&por_numero, &nodos), esperadas);
    }

    /// Los `tarea.md` reales de ToolsaWeb en el SHA de la fixture pasan por
    /// el lector estricto de formato 1 y se proyectan igual que la fixture.
    /// Necesita un clon en ese SHA: `TC2_TOOLSAWEB=<clon> cargo test -p tc2
    /// --lib toolsaweb_reales -- --ignored`.
    #[test]
    #[ignore = "necesita un clon de ToolsaWeb en TC2_TOOLSAWEB"]
    fn toolsaweb_reales_se_leen_y_proyectan_como_la_fixture() {
        let raiz = std::env::var_os("TC2_TOOLSAWEB");
        assert!(raiz.is_some(), "falta TC2_TOOLSAWEB");
        let Some(raiz) = raiz else { return };
        let tareas = std::path::Path::new(&raiz).join("tareas");
        let mut leidos = Vec::new();
        let mut fallos = Vec::new();
        for fase in std::fs::read_dir(&tareas).into_iter().flatten().flatten() {
            for t in std::fs::read_dir(fase.path())
                .into_iter()
                .flatten()
                .flatten()
            {
                let md = t.path().join("tarea.md");
                let Ok(texto) = std::fs::read_to_string(&md) else {
                    continue;
                };
                match crate::tarea::leer(&texto.replace("\r\n", "\n")) {
                    Ok(d) => leidos.push(Nodo::de(&d)),
                    Err(e) => fallos.push(format!("{}: {e}", md.display())),
                }
            }
        }
        assert!(fallos.is_empty(), "{}", fallos.join("\n"));
        leidos.sort_by(|a, b| a.id.cmp(&b.id));
        assert_eq!(leidos, nodos_tsv(TW_TAREAS));
    }

    #[test]
    fn ciclo_cerrado_o_ninguno() {
        assert_eq!(ciclo(&[vec![1], vec![2], vec![]]), None);
        assert_eq!(ciclo(&[vec![1], vec![0]]), Some(vec![0, 1, 0]));
        assert_eq!(ciclo(&[vec![], vec![2], vec![1]]), Some(vec![1, 2, 1]));
        // Una cadena larga no desborda la pila.
        let cadena: Vec<Vec<usize>> = (0..10_000)
            .map(|i| if i == 0 { vec![] } else { vec![i - 1] })
            .collect();
        assert_eq!(ciclo(&cadena), None);
    }

    #[test]
    fn ciclo_por_la_raiz() {
        // 0 -> 1 -> 2 -> 0, y 3 fuera.
        let a = [vec![1], vec![2], vec![0], vec![]];
        assert_eq!(ciclo_por(&a, 0), Some(vec![0, 1, 2, 0]));
        assert_eq!(ciclo_por(&a, 2), Some(vec![2, 0, 1, 2]));
        assert_eq!(ciclo_por(&a, 3), None);
        assert_eq!(ciclo_por(&a, 9), None);
    }

    #[test]
    fn ciclo_ajeno_no_cuenta_para_la_raiz() {
        // 0 llega al ciclo 1 <-> 2 pero no forma parte de el; 3 no llega.
        let a = [vec![1], vec![2], vec![1], vec![]];
        assert_eq!(ciclo(&a), Some(vec![1, 2, 1]));
        assert_eq!(ciclo_por(&a, 0), None);
        assert_eq!(ciclo_por(&a, 3), None);
        assert_eq!(ciclo_por(&a, 1), Some(vec![1, 2, 1]));
    }

    #[test]
    fn autodependencia_es_ciclo_por_la_raiz() {
        let a = [vec![0], vec![0]];
        assert_eq!(ciclo_por(&a, 0), Some(vec![0, 0]));
        assert_eq!(ciclo_por(&a, 1), None);
    }
}
