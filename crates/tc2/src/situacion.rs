//! Situacion del trabajo sobre un estado (F3-3 y F3-4): las tareas leidas,
//! el orden de trabajo, las listas para empezar y las en marcha. La usan
//! `next` y `roadmap`, que coinciden por construccion (TASK-031 C4).
//!
//! Lee todos los `tarea.md` y el `ROADMAP.md` de la rama de estado con un
//! solo [`Estado::leer_varios`] (un `git cat-file --batch` sobre una
//! [`crate::estado::Vista`]) y calcula el orden con [`grafo`].

use std::collections::{BTreeMap, BTreeSet};

use crate::estado::{Estado, Fallo, es_tarea_md, leidas};
use crate::estimacion::Estimacion;
use crate::grafo::{self, Hitos, Nodo};
use crate::identidad::convertir_heredado;
use crate::plan::plantillas::ruta_plan_final;
use crate::plataforma::Personas;
use crate::regla4d::alcance::duracion_estimada;
use crate::reparto::{self, MINUTOS_POR_DEFECTO, Pieza, Reparto};
use crate::roadmap::zona::{self, Rota};
use crate::tarea::{Asignado, Documento, TERMINADA};

pub use crate::estado::ROADMAP;

/// Lo que se muestra de una tarea legible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ficha {
    /// Lo que cuenta para el orden.
    pub nodo: Nodo,
    /// Titulo.
    pub titulo: String,
    /// Quien la lleva (en formato 1, siempre texto heredado).
    pub asignado: Option<Asignado>,
    /// Rama de la tarea, si la tiene (la que casa con su PR, F3-5).
    pub rama: Option<String>,
    /// Por que se descarto (formato 2; el formato 1 no lo lleva).
    pub motivo: Option<String>,
    /// En pausa: la ultima fila `pausa`/`reanudar` de sus transiciones es
    /// `pausa` ([`crate::tarea::Cuerpo::en_pausa`], TASK-034).
    pub en_pausa: bool,
    /// Instante (segundos desde 1970) de la ultima fila de sus transiciones
    /// ([`crate::tarea::Cuerpo::ultima_fecha`], F3-10).
    pub ultima_transicion: Option<u64>,
    /// Mediana de `estimacion.total` en minutos, si la tiene y es mayor que
    /// 0 (formato 2; D3 de TASK-273, para el reparto en cadenas).
    pub minutos: Option<u64>,
}

/// Segundos de un dia.
const DIA: u64 = 86_400;

/// Dias completos sin actividad desde `ultima` hasta `ahora`. `ultima` es la
/// actividad ya filtrada por [`crate::ciclo::liberar::actividad_conocida`]
/// (F3-10, D2a): solo puede ir por delante de `ahora` dentro de su
/// `MARGEN_FUTURO`, y entonces la resta satura y da 0.
pub fn dias_sin_actividad(ultima: u64, ahora: u64) -> u64 {
    ahora.saturating_sub(ultima) / DIA
}

impl Ficha {
    /// Ficha de un `tarea.md` leido.
    pub fn de(doc: &Documento) -> Self {
        let (titulo, asignado, rama, motivo, cuerpo) = match doc {
            Documento::Formato1(t, c) => (
                t.titulo.clone(),
                t.asignado_a.clone(),
                Some(t.rama.clone()),
                None,
                c,
            ),
            Documento::Formato2(t, c) => (
                t.titulo.clone(),
                t.asignado_a.clone(),
                t.rama.clone(),
                t.motivo.clone(),
                c,
            ),
        };
        // La misma lectura que `estimacion::error_de_tarea`.
        let minutos = match doc {
            Documento::Formato1(..) => None,
            Documento::Formato2(t, _) => t
                .estimacion()
                .and_then(|crudo| Estimacion::leer(crudo).ok())
                .and_then(|e| e.total)
                .map(|r| crate::estimacion::minutos(r.mediana))
                .filter(|m| *m > 0),
        };
        Self {
            nodo: Nodo::de(doc),
            titulo,
            asignado,
            rama: rama.filter(|r| !r.trim().is_empty()),
            motivo,
            en_pausa: cuerpo.en_pausa(),
            ultima_transicion: cuerpo.ultima_fecha(),
            minutos,
        }
    }
}

/// Quien lleva una tarea, como lo dicen `roadmap`, `board` y `status`
/// (TASK-032 C3a): un solo calculo para las tres vistas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Quien {
    /// Nadie.
    Nadie,
    /// Una cuenta de la plataforma, por su login.
    Persona(String),
    /// Texto heredado de la 0.16 que no casa con ninguna persona de la lista.
    Heredado(String),
}

impl Quien {
    /// El texto de la vista: `@login`, el heredado tal cual o `—`.
    pub fn texto(&self) -> String {
        match self {
            Self::Nadie => "—".to_owned(),
            Self::Persona(l) => format!("@{l}"),
            Self::Heredado(h) => h.clone(),
        }
    }
}

/// Quien lleva la tarea de `a`, con los heredados convertidos por la lista
/// de personas de la base (D6 de TASK-031).
pub fn quien(a: Option<&Asignado>, personas: &Personas) -> Quien {
    let Some(a) = a else {
        return Quien::Nadie;
    };
    let a = convertir_heredado(a.clone(), personas);
    match (a.login(), a.heredado()) {
        (Some(l), _) => Quien::Persona(l.to_owned()),
        (None, Some(h)) => Quien::Heredado(h.to_owned()),
        (None, None) => Quien::Nadie,
    }
}

/// Todo lo que se calcula sobre un estado.
#[derive(Debug, Clone, Default)]
pub struct Situacion {
    /// Las tareas legibles, en orden de ruta.
    pub fichas: Vec<Ficha>,
    /// Los nodos del orden: los de las fichas y, detras, los ilegibles.
    pub nodos: Vec<Nodo>,
    /// Carpetas de los `tarea.md` que no se entienden.
    pub ilegibles: Vec<String>,
    /// Orden de los hitos (zona manual del ROADMAP, lectura tolerante).
    pub hitos: Hitos,
    /// Orden de trabajo, atascadas y avisos.
    pub orden: grafo::Orden,
    /// Listas para empezar, en el orden de trabajo (sin las en pausa).
    pub listas: Vec<String>,
    /// En diseno, en curso o en revision, en el orden de trabajo.
    pub en_marcha: Vec<String>,
    /// El `ROADMAP.md` de la rama de estado, si lo hay.
    pub roadmap: Option<String>,
    /// Lo que le falta a cada tarea sin terminar para empezar: sus
    /// dependencias sin cumplir ([`grafo::faltan`]). Solo lo lee el panel;
    /// `next` y `roadmap` no cambian.
    pub falta: BTreeMap<String, Vec<String>>,
}

impl Situacion {
    /// Si la zona manual del ROADMAP esta rota (D3 de TASK-031).
    pub fn roadmap_roto(&self) -> Option<Rota> {
        self.roadmap.as_deref().and_then(|t| zona::extraer(t).err())
    }
}

/// La situacion de `estado`.
pub fn calcular(estado: &dyn Estado) -> Result<Situacion, Fallo> {
    let mut rutas: Vec<String> = estado
        .rutas()
        .into_iter()
        .filter(|r| es_tarea_md(r))
        .collect();
    rutas.push(ROADMAP.to_owned());
    let mut textos = estado.leer_varios(&rutas)?;
    let roadmap = textos.pop().flatten();
    rutas.pop();
    let mut fichas = Vec::new();
    let mut ilegibles = Vec::new();
    for (ruta, leida) in leidas(rutas, textos) {
        match leida {
            Ok(d) => fichas.push(Ficha::de(&d)),
            // Con el ID de la carpeta (`task-013/` es la `TASK-013`), para
            // que case con quien dependa de ella (TASK-121).
            Err(_) => ilegibles.push(
                ruta.split('/')
                    .next()
                    .and_then(crate::tarea::id_de_carpeta)
                    .unwrap_or(ruta),
            ),
        }
    }
    let mut nodos: Vec<Nodo> = fichas.iter().map(|f| f.nodo.clone()).collect();
    // Detras de las legibles: si un ID se repite, vale la legible. Una
    // ilegible bloquea a quien dependa de ella.
    nodos.extend(ilegibles.iter().map(|id| Nodo::ilegible(id)));
    // Sin ROADMAP o sin zona, la de por defecto: es la que llevara el que se
    // genere, y asi el primero ya esta al dia (`--comparar`).
    let hitos = match roadmap.as_deref() {
        Some(t) if zona::extraer(t) != Ok(None) => Hitos::del_roadmap(t),
        _ => Hitos::del_roadmap(zona::POR_DEFECTO),
    };
    let orden = grafo::orden_de_trabajo(&nodos, &hitos);
    // Una en pausa no se ofrece para empezar (TASK-034 C9); sigue en el
    // orden de trabajo. Con un ID repetido vale su primera ficha, como en el
    // ROADMAP.
    let mut listas = grafo::listas(&orden, &nodos);
    listas.retain(|id| {
        !fichas
            .iter()
            .find(|f| f.nodo.id == *id)
            .is_some_and(|f| f.en_pausa)
    });
    Ok(Situacion {
        listas,
        falta: grafo::faltan(&nodos),
        en_marcha: grafo::en_marcha(&orden, &nodos),
        fichas,
        nodos,
        ilegibles,
        hitos,
        orden,
        roadmap,
    })
}

/// El reparto en `n` cadenas de la situacion `s` de `estado` (ADR F11-2
/// pieza 6, TASK-273): el unico calculo de `next --personas N` y del campo
/// `reparto` del panel (criterio 3), y el unico sitio que lee los planes.
///
/// Entran las tareas vivas sin terminar del orden de trabajo (las en pausa
/// tambien; las atascadas no estan en el orden), salvo las que esperan a una
/// dependencia que no entra (descartada, ilegible o fuera a su vez): D4 del
/// plan. Lee todos los `plan-final.md` en un solo [`Estado::leer_varios`]:
/// sus zonas ([`reparto::zonas_del_plan`]) y, sin `estimacion`, su
/// `Duracion estimada` ([`duracion_estimada`]); si no, [`MINUTOS_POR_DEFECTO`].
pub fn reparto(estado: &dyn Estado, s: &Situacion, n: usize) -> Result<Reparto, Fallo> {
    let mut fichas: BTreeMap<&str, &Ficha> = BTreeMap::new();
    for f in &s.fichas {
        fichas.entry(f.nodo.id.as_str()).or_insert(f);
    }
    let mut dentro: BTreeSet<&str> = s
        .orden
        .orden
        .iter()
        .map(String::as_str)
        .filter(|id| {
            fichas
                .get(id)
                .and_then(|f| f.nodo.estado())
                .is_some_and(|e| e != TERMINADA)
        })
        .collect();
    loop {
        let fuera: Vec<&str> = dentro
            .iter()
            .copied()
            .filter(|id| {
                s.falta
                    .get(*id)
                    .is_some_and(|f| f.iter().any(|d| !dentro.contains(d.as_str())))
            })
            .collect();
        if fuera.is_empty() {
            break;
        }
        for id in fuera {
            dentro.remove(id);
        }
    }
    let ids: Vec<&str> = s
        .orden
        .orden
        .iter()
        .map(String::as_str)
        .filter(|id| dentro.contains(id))
        .collect();
    let rutas: Vec<String> = ids.iter().map(|id| ruta_plan_final(id)).collect();
    let planes = estado.leer_varios(&rutas)?;
    let piezas: Vec<Pieza> = ids
        .iter()
        .zip(planes)
        .map(|(id, plan)| Pieza {
            id: (*id).to_owned(),
            dependencias: s.falta.get(*id).cloned().unwrap_or_default(),
            minutos: fichas
                .get(id)
                .and_then(|f| f.minutos)
                .or_else(|| plan.as_deref().and_then(duracion_estimada))
                .unwrap_or(MINUTOS_POR_DEFECTO),
            zonas: plan.as_deref().and_then(reparto::zonas_del_plan),
            en_marcha: s.en_marcha.iter().any(|m| m == id),
        })
        .collect();
    Ok(reparto::proponer(&piezas, n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tarea::{Cuerpo, Tarea};

    fn ficha(cuerpo: &str) -> Ficha {
        let t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
        Ficha::de(&Documento::Formato2(t, Cuerpo::leer(cuerpo)))
    }

    /// TASK-121 (C3): una carpeta ilegible en minusculas (`task-013/`) es la
    /// `TASK-013`: casa con quien depende de ella, que queda bloqueada, y no
    /// es una dependencia inexistente.
    #[test]
    fn ilegible_en_minusculas_casa_con_su_dependiente() {
        let mut t = Tarea::nueva("TASK-014", "t", "2026-01-01");
        t.dependencias = vec!["TASK-013".to_owned()];
        let e = crate::estado::prueba::EnMemoria::de_rutas(&[
            ("task-013/tarea.md", "---\nid: roto\n".to_owned()),
            ("TASK-014/tarea.md", t.escribir(&Cuerpo::leer(""))),
        ]);
        let s = calcular(&e);
        let Ok(s) = s else {
            unreachable!("{s:?}");
        };
        assert_eq!(s.ilegibles, ["TASK-013"]);
        assert!(s.listas.is_empty(), "{:?}", s.listas);
        assert!(s.orden.avisos.dependencias_inexistentes.is_empty());
    }

    /// TASK-130: `falta` da a cada tarea sin terminar sus dependencias sin
    /// cumplir (en curso, descartada o ilegible), no las terminadas ni las
    /// inexistentes (que no bloquean), y no aparecen las que no esperan nada.
    #[test]
    fn falta_son_las_dependencias_sin_cumplir() {
        let tarea = |id: &'static str, estado: &str, deps: &[&str]| {
            let mut t = Tarea::nueva(id, "t", "2026-01-01");
            t.estado = estado.to_owned();
            if estado == "descartada" {
                t.motivo = Some("x".to_owned());
            }
            t.dependencias = crate::prueba::cadenas(deps);
            let ruta: &'static str = Box::leak(format!("{id}/tarea.md").into_boxed_str());
            (ruta, t.escribir(&Cuerpo::leer("")))
        };
        let e = crate::estado::prueba::EnMemoria::de_rutas(&[
            tarea("TASK-001", "terminada", &[]),
            tarea(
                "TASK-002",
                "planificada",
                &["TASK-001", "TASK-003", "TASK-003"],
            ),
            tarea("TASK-003", "en-curso", &[]),
            tarea("TASK-004", "planificada", &["TASK-099"]),
            tarea("TASK-005", "descartada", &[]),
            tarea("TASK-006", "planificada", &["TASK-005", "TASK-003"]),
            ("TASK-007/tarea.md", "roto".to_owned()),
            tarea("TASK-008", "planificada", &["TASK-007"]),
        ]);
        let Ok(s) = calcular(&e) else { unreachable!() };
        let esperada: BTreeMap<String, Vec<String>> = [
            ("TASK-002", vec!["TASK-003"]),
            ("TASK-006", vec!["TASK-005", "TASK-003"]),
            ("TASK-008", vec!["TASK-007"]),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), crate::prueba::cadenas(&v)))
        .collect();
        assert_eq!(s.falta, esperada);
    }

    /// R1-M2 (D3 de TASK-273): la duracion de una pieza es la mediana de
    /// `estimacion.total` aunque su plan diga otra `Duracion estimada`; sin
    /// estimacion, la del plan; sin las dos, [`MINUTOS_POR_DEFECTO`].
    #[test]
    fn reparto_prefiere_la_estimacion_a_la_duracion_del_plan() {
        let plan = "# Plan\n\n## Enfoque propuesto\n\nDuracion estimada: 99 min\n".to_owned();
        let mut t1 = Tarea::nueva("TASK-001", "t", "2026-01-01");
        t1.poner_estimacion(&Estimacion {
            calculada: "2026-01-01T00:00:00Z".to_owned(),
            nivel: "carril".to_owned(),
            n: 5,
            por_fase: None,
            total: Some(crate::estimacion::Rango {
                mediana: 40.0,
                p80: 80.0,
            }),
            agente: None,
        });
        let t2 = Tarea::nueva("TASK-002", "t", "2026-01-01");
        let t3 = Tarea::nueva("TASK-003", "t", "2026-01-01");
        let e = crate::estado::prueba::EnMemoria::de_rutas(&[
            ("TASK-001/tarea.md", t1.escribir(&Cuerpo::leer(""))),
            ("TASK-001/planificacion/plan-final.md", plan.clone()),
            ("TASK-002/tarea.md", t2.escribir(&Cuerpo::leer(""))),
            ("TASK-002/planificacion/plan-final.md", plan),
            ("TASK-003/tarea.md", t3.escribir(&Cuerpo::leer(""))),
        ]);
        let Ok(s) = calcular(&e) else { unreachable!() };
        assert_eq!(s.fichas[0].minutos, Some(40));
        let Ok(r) = reparto(&e, &s, 1) else {
            unreachable!()
        };
        assert_eq!(r.total_min, 40 + 99 + MINUTOS_POR_DEFECTO);
    }

    /// TASK-081 (D2a): la ultima fila cuenta tambien si es `pausa`. Los dias
    /// son completos; la regla de la actividad (y su margen para un reloj
    /// adelantado) vive en `ciclo::liberar::actividad_conocida` (TASK-125).
    #[test]
    fn dias_sin_actividad_completos() {
        let f = ficha(
            "## Transiciones\n| fecha | fase |\n|---|---|\n| 2026-11-17T10:20:30Z | pausa |\n",
        );
        let fila = 1_794_910_830;
        assert_eq!(f.ultima_transicion, Some(fila));
        assert_eq!(dias_sin_actividad(fila, fila + 7 * DIA - 1), 6);
        assert_eq!(dias_sin_actividad(fila, fila + 7 * DIA), 7);
        assert_eq!(dias_sin_actividad(fila + 100, fila), 0);
    }
}
