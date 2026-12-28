//! El productor unico de los datos del panel (ADR F11-1, contrato v1; TASK-130):
//! [`componer`] es una funcion pura que reune lo que ya calculan sus duenos
//! (`situacion`, `metricas::fila`, `fuente::cierres`) en los tipos
//! `Serialize` del contrato. `tc2 panel --json` y, con F11-4, `GET
//! /api/v1/panel` serializan el mismo valor.
//!
//! Reglas del contrato que cumple (adenda del ADR):
//! - lo que no se sabe sale `null`, nunca 0 ni una fecha inventada;
//! - fechas en ISO-8601 UTC, tal cual las guarda `## Transiciones` (si solo
//!   hay el dia, el dia);
//! - `cerrada_por` es el login de la anotacion `finish` (`@login`), nunca un
//!   correo ni el autor del commit;
//! - los textos de las tareas son datos: se serializan, no se interpretan.
//!
//! Nada lee git ni escribe: la entrada llega calculada.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::config::Tarifa;
use crate::grafo::Fase;
use crate::metricas::coste::{self, CosteProyecto, CosteTarea, Fuente, Tarifas};
use crate::metricas::{FASES_TOKENS, Fila};
use crate::plataforma::Personas;
use crate::reparto::Reparto;
use crate::situacion::{self, Situacion};
use crate::tarea::{DESCARTADA, ESTADOS, TERMINADA};

/// Version del contrato.
pub const VERSION: u8 = 1;

/// Modo del servidor de solo lectura (F11-2).
pub const MODO_LECTURA: &str = "lectura";

/// Modo del servidor que admite el lote de `approve` por POST
/// (`tc2 panel --trabajo`, TASK-246).
pub const MODO_TRABAJO: &str = "trabajo";

/// Formato del proyecto, como lo dice `proyecto.formato`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    /// Rama de estado.
    V20,
    /// Carpetas por estado.
    V016,
}

impl Formato {
    fn texto(self) -> &'static str {
        match self {
            Self::V20 => "2.0",
            Self::V016 => "0.16",
        }
    }
}

/// Lo que recibe [`componer`], ya leido.
pub struct Entrada<'a> {
    /// Nombre del proyecto (la carpeta del repo).
    pub nombre: &'a str,
    /// Formato leido.
    pub formato: Formato,
    /// Instante del calculo (segundos desde 1970).
    pub ahora: u64,
    /// Commit de la rama de estado (2.0) leido.
    pub rama_estado: Option<&'a str>,
    /// Commit de `develop` (o `HEAD`) leido.
    pub develop: Option<&'a str>,
    /// El calculo comun de `next` y `roadmap`.
    pub situacion: &'a Situacion,
    /// Una fila de metricas por tarea legible.
    pub filas: &'a [Fila],
    /// ID → login de quien la cerro (`fuente::cierres`).
    pub cierres: &'a BTreeMap<String, String>,
    /// ID → puerta de la persona en la que espera (`auto::puerta_de`).
    pub puertas: &'a BTreeMap<String, crate::carril::Fase>,
    /// ID → version del plan de las que esperan `approve`
    /// ([`crate::presencia::version_del_plan`], la misma que confirma el
    /// lote; TASK-246).
    pub versiones: &'a BTreeMap<String, String>,
    /// Personas de la base, para los asignados heredados.
    pub personas: &'a Personas,
    /// Clave `tarifas` de la configuracion (`Config::tarifas`): sustituye,
    /// modelo a modelo, a las tarifas publicas (F11-3b, TASK-243).
    pub tarifas: &'a BTreeMap<String, Tarifa>,
    /// Avisos de la lectura que `situacion` no conoce (restos de la 0.16,
    /// cierres sin leer...).
    pub avisos: Vec<Aviso>,
    /// El reparto en cadenas por persona ([`situacion::reparto`], el mismo
    /// de `tc2 next --personas N`; TASK-273).
    pub reparto: &'a Reparto,
}

/// El objeto del contrato v1.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Panel {
    /// `1`.
    pub version: u8,
    /// Proyecto leido.
    pub proyecto: Proyecto,
    /// De cuando y de que commits son los datos.
    pub generado: Generado,
    /// `lectura`.
    pub modo: &'static str,
    /// Las tareas legibles, en orden de ID.
    pub tareas: Vec<Tarea>,
    /// Coste del proyecto: la suma de los de sus tareas (F11-3b).
    pub coste: CosteRaiz,
    /// Cuantas hay en cada una de las cinco etapas.
    pub por_estado: Vec<PorEstado>,
    /// En diseno, curso o revision, en el orden de trabajo.
    pub en_marcha: Vec<String>,
    /// Listas para empezar, en el orden de trabajo.
    pub listas: Vec<String>,
    /// La primera de `listas`.
    pub siguiente: Option<String>,
    /// Lo que impide empezar o seguir.
    pub bloqueadas: Vec<Bloqueada>,
    /// Hitos en el orden del roadmap, con sus totales.
    pub hitos: Vec<Hito>,
    /// Avisos de la lectura.
    pub avisos: Vec<Aviso>,
    /// Las que esperan a la persona (puertas `approve` y `merge-pr`), en
    /// orden de ID. Campo aditivo del contrato v1 (TASK-244).
    pub pendiente_de_ti: Vec<Pendiente>,
    /// El reparto en cadenas por persona, con N las personas de la base
    /// (ADR F11-2 pieza 6). Campo aditivo del contrato v1 (TASK-273).
    pub reparto: Reparto,
}

/// Una tarea que espera a la persona en una puerta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pendiente {
    /// `TASK-NNN`.
    pub id: String,
    /// Titulo (texto no confiable).
    pub titulo: String,
    /// `approve` o `merge-pr`.
    pub puerta: &'static str,
    /// Instante de su ultima transicion (UTC), desde cuando espera.
    pub desde: Option<String>,
    /// En `approve`, la version del plan que se ve (el `Plan-Blob` que se
    /// sellaria); la manda el lote como version vista (TASK-246). `null` en
    /// `merge-pr`. Campo aditivo del contrato v1.
    pub version: Option<String>,
}

/// `proyecto`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Proyecto {
    /// Identificador: hoy, el nombre (F11-4 lo fija con el servidor).
    pub id: String,
    /// Nombre de la carpeta del repo.
    pub nombre: String,
    /// `2.0` o `0.16`.
    pub formato: &'static str,
}

/// `generado`: la clave de la cache y la frescura.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Generado {
    /// Instante del calculo (UTC).
    pub instante: String,
    /// Commit de la rama de estado leido (`null` en la 0.16).
    pub rama_estado: Option<String>,
    /// Commit de `develop` (o `HEAD`) leido.
    pub develop: Option<String>,
}

/// Tokens por fase (`null` = sin registrar).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Tokens {
    /// Diseno.
    pub diseno: Option<u64>,
    /// Implementacion.
    pub implementacion: Option<u64>,
    /// Revision.
    pub revision: Option<u64>,
    /// Verificacion.
    pub verificacion: Option<u64>,
    /// Operaciones git (bytes de salida de CLI).
    pub operaciones_git: Option<u64>,
}

impl Tokens {
    /// Los cinco, en el orden de [`FASES_TOKENS`].
    fn de(t: [Option<u64>; 5]) -> Self {
        // Si cambia el orden o el numero de fases, esto deja de compilar o
        // de coincidir (lo vigila un test).
        let [
            diseno,
            implementacion,
            revision,
            verificacion,
            operaciones_git,
        ] = t;
        Self {
            diseno,
            implementacion,
            revision,
            verificacion,
            operaciones_git,
        }
    }
}

/// Fechas de alta, inicio y cierre (UTC; solo el dia si es lo unico que hay).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fechas {
    /// `creado` del frontmatter.
    pub alta: Option<String>,
    /// Primer `start`.
    pub inicio: Option<String>,
    /// Ultimo `finish`.
    pub cierre: Option<String>,
}

/// Una tarea del contrato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tarea {
    /// `TASK-NNN`.
    pub id: String,
    /// Titulo (texto no confiable).
    pub titulo: String,
    /// Estado del frontmatter.
    pub estado: String,
    /// Hito (`sprint`).
    pub hito: u32,
    /// `@login`, el texto heredado de la 0.16 o `null`.
    pub asignado_a: Option<String>,
    /// `@login` de la anotacion `finish` que la cerro; `null` si no esta
    /// terminada, si no se leyo o en la 0.16.
    pub cerrada_por: Option<String>,
    /// IDs de los que depende.
    pub dependencias: Vec<String>,
    /// De ellas, las que le impiden empezar.
    pub falta: Vec<String>,
    /// Rama, si la tiene.
    pub rama: Option<String>,
    /// En pausa.
    pub en_pausa: bool,
    /// Instante de su ultima transicion (UTC).
    pub ultima_transicion: Option<String>,
    /// Carril (2.0).
    pub carril: Option<String>,
    /// Tokens por fase.
    pub tokens: Tokens,
    /// Fechas de alta, inicio y cierre.
    pub fechas: Fechas,
    /// Coste equivalente a precio de API (F11-3b).
    pub coste: Coste,
}

/// `coste` de una tarea (ADR F11-1, adenda TASK-243): lo calcula
/// `metricas::coste` al leer; aqui solo se serializa. Es el equivalente a
/// precio de API publico (`equivalente_api` siempre `true`), no un gasto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Coste {
    /// Siempre `true`: el importe no es lo que se pago.
    pub equivalente_api: bool,
    /// µUS$ (suma de las fases con importe); `null` si ninguna lo tiene.
    pub usd_micro: Option<u64>,
    /// Todas las fases con tokens tienen importe.
    pub completo: bool,
    /// Completo y todas las fases exactas.
    pub exacto: bool,
    /// `publica:AAAA-MM-DD` o `config`.
    pub fuente_tarifa: String,
    /// Las fases con tokens (sin `operaciones_git`).
    pub fases: Vec<CosteDeFase>,
    /// Avisos `<fase>:<codigo>`.
    pub avisos: Vec<String>,
}

/// Una fase dentro de [`Coste`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CosteDeFase {
    /// Fase de [`FASES_TOKENS`].
    pub fase: &'static str,
    /// µUS$; `null` si no se sostiene.
    pub usd_micro: Option<u64>,
    /// Las filas cuadran con el total y el modelo es el usado y exacto.
    pub exacto: bool,
    /// Hay tokens sin reparto (solo total).
    pub estimado: bool,
    /// Origen de la tarifa; `null` si no hubo.
    pub fuente_tarifa: Option<String>,
    /// Codigos de por que no hay importe o no es exacto.
    pub avisos: Vec<String>,
}

impl Coste {
    fn de(c: &CosteTarea) -> Self {
        Self {
            equivalente_api: true,
            usd_micro: c.usd_micro,
            completo: c.completo,
            exacto: c.exacto,
            fuente_tarifa: c.fuente.texto(),
            fases: c
                .fases
                .iter()
                .map(|f| CosteDeFase {
                    fase: f.fase,
                    usd_micro: f.usd_micro,
                    exacto: f.exacto,
                    estimado: f.estimado,
                    fuente_tarifa: f.fuente.map(Fuente::texto),
                    avisos: f.avisos.clone(),
                })
                .collect(),
            avisos: c.avisos.clone(),
        }
    }
}

/// `coste` de la raiz: la suma de las tareas, sin recalcular desde tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CosteRaiz {
    /// Siempre `true`.
    pub equivalente_api: bool,
    /// µUS$; `null` si ninguna tarea tiene importe.
    pub usd_micro: Option<u64>,
    /// Todas las tareas con tokens tienen todo su importe.
    pub completo: bool,
    /// Alguna tarea con tokens y todas exactas.
    pub exacto: bool,
    /// `publica:AAAA-MM-DD` o `config`.
    pub fuente_tarifa: String,
}

impl CosteRaiz {
    fn de(c: &CosteProyecto) -> Self {
        Self {
            equivalente_api: true,
            usd_micro: c.usd_micro,
            completo: c.completo,
            exacto: c.exacto,
            fuente_tarifa: c.fuente.texto(),
        }
    }
}

/// El coste de una tarea sin fila de metricas: nada que valorar.
fn coste_sin_fila() -> CosteTarea {
    CosteTarea {
        fases: Vec::new(),
        usd_micro: None,
        completo: true,
        exacto: false,
        fuente: Fuente::Publica,
        avisos: Vec::new(),
    }
}

/// Cuantas tareas hay en un estado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PorEstado {
    /// Estado.
    pub estado: &'static str,
    /// Cuantas.
    pub n: usize,
}

/// Una tarea que no puede empezar o seguir, y por que.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bloqueada {
    /// `TASK-NNN`.
    pub id: String,
    /// Titulo.
    pub titulo: String,
    /// Dependencias sin cumplir.
    pub falta: Vec<String>,
    /// Esta en un ciclo de dependencias (o depende de uno).
    pub ciclo: bool,
    /// Esta en pausa.
    pub en_pausa: bool,
}

/// Un hito con sus totales.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hito {
    /// Numero.
    pub hito: u32,
    /// `Hn`.
    pub codigo: String,
    /// Titulo de la zona manual del ROADMAP, si lo tiene.
    pub titulo: Option<String>,
    /// Tareas no descartadas.
    pub total: usize,
    /// De ellas, las terminadas.
    pub terminadas: usize,
}

/// Un aviso de la lectura: un codigo estable y lo que lo motiva.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Aviso {
    /// `ilegibles`, `ciclos`, `roadmap_roto`, `restos_016`...
    pub codigo: String,
    /// IDs o texto que lo explican (puede ir vacio).
    pub detalle: Vec<String>,
}

impl Aviso {
    /// Aviso `codigo` con su `detalle`.
    pub fn nuevo(codigo: &str, detalle: Vec<String>) -> Self {
        Self {
            codigo: codigo.to_owned(),
            detalle,
        }
    }
}

/// Los avisos que dice `situacion` (los mismos que `next`).
fn avisos_de(s: &Situacion) -> Vec<Aviso> {
    let a = &s.orden.avisos;
    let hitos: Vec<String> = a.hitos_sin_titulo.iter().map(|h| format!("H{h}")).collect();
    let mut v: Vec<Aviso> = [
        ("ilegibles", s.ilegibles.clone()),
        ("ciclos", s.orden.atascadas.clone()),
        (
            "dependencias_inexistentes",
            a.dependencias_inexistentes.clone(),
        ),
        ("depende_de_descartada", a.depende_de_descartada.clone()),
        ("hitos_sin_titulo", hitos),
        ("duplicadas", a.duplicadas.clone()),
    ]
    .into_iter()
    .filter(|(_, d)| !d.is_empty())
    .map(|(c, d)| Aviso::nuevo(c, d))
    .collect();
    if let Some(r) = s.roadmap_roto() {
        v.push(Aviso::nuevo("roadmap_roto", vec![r.motivo().to_owned()]));
    }
    v
}

/// El objeto del contrato de `e`.
pub fn componer(e: &Entrada<'_>) -> Panel {
    let s = e.situacion;
    // Con un ID repetido vale la primera fila, como en el ROADMAP.
    let mut fila_de: BTreeMap<&str, &Fila> = BTreeMap::new();
    for f in e.filas {
        fila_de.entry(f.id.as_str()).or_insert(f);
    }
    let tarifas = Tarifas::nuevas(e.tarifas);
    // Los CosteTarea de cada tarea: el de la raiz es su suma (criterio 3).
    let mut costes: Vec<CosteTarea> = Vec::new();
    let mut vistos = std::collections::BTreeSet::new();
    let mut tareas: Vec<Tarea> = s
        .fichas
        .iter()
        .filter(|f| vistos.insert(f.nodo.id.as_str()))
        .map(|f| {
            let id = f.nodo.id.as_str();
            let fila = fila_de.get(id);
            // El estado que cuenta para el orden: una descartada (en la 0.16,
            // por su etiqueta) es `descartada` aunque su frontmatter diga otra.
            let estado = match &f.nodo.fase {
                Fase::Viva(e) => e.clone(),
                Fase::Descartada | Fase::Ilegible => DESCARTADA.to_owned(),
            };
            let cerrada_por = (estado == TERMINADA)
                .then(|| e.cierres.get(id))
                .flatten()
                .map(|l| format!("@{l}"));
            // Reutiliza `metricas::coste` (Regla 4D): aqui no se calcula.
            let de_coste = fila.map_or_else(coste_sin_fila, |x| coste::de_tarea(&tarifas, x));
            let json_coste = Coste::de(&de_coste);
            costes.push(de_coste);
            Tarea {
                id: id.to_owned(),
                titulo: f.titulo.clone(),
                estado,
                hito: f.nodo.sprint,
                asignado_a: match situacion::quien(f.asignado.as_ref(), e.personas) {
                    situacion::Quien::Nadie => None,
                    q => Some(q.texto()),
                },
                cerrada_por,
                dependencias: f.nodo.dependencias.clone(),
                falta: s.falta.get(id).cloned().unwrap_or_default(),
                rama: f.rama.clone(),
                en_pausa: f.en_pausa,
                ultima_transicion: f.ultima_transicion.map(crate::fecha::instante),
                carril: fila.and_then(|x| x.carril.clone()),
                tokens: Tokens::de(fila.map_or([None; FASES_TOKENS.len()], |x| x.tokens)),
                fechas: Fechas {
                    alta: fila.and_then(|x| x.creado.clone()),
                    inicio: fila.and_then(|x| x.inicio.clone()),
                    cierre: fila.and_then(|x| x.cierre.clone()),
                },
                coste: json_coste,
            }
        })
        .collect();
    tareas.sort_by(|a, b| {
        let (na, sa) = crate::grafo::numero_y_sufijo(&a.id);
        let (nb, sb) = crate::grafo::numero_y_sufijo(&b.id);
        (na, sa, &a.id).cmp(&(nb, sb, &b.id))
    });
    let por_estado = ESTADOS
        .iter()
        .take(5)
        .map(|est| PorEstado {
            estado: est,
            n: tareas.iter().filter(|t| t.estado == *est).count(),
        })
        .collect();
    let bloqueadas = tareas
        .iter()
        .filter(|t| t.estado != TERMINADA && t.estado != DESCARTADA)
        .filter_map(|t| {
            let ciclo = s.orden.atascadas.contains(&t.id);
            (!t.falta.is_empty() || ciclo || t.en_pausa).then(|| Bloqueada {
                id: t.id.clone(),
                titulo: t.titulo.clone(),
                falta: t.falta.clone(),
                ciclo,
                en_pausa: t.en_pausa,
            })
        })
        .collect();
    let pendiente_de_ti = tareas
        .iter()
        .filter_map(|t| {
            e.puertas.get(&t.id).map(|f| Pendiente {
                id: t.id.clone(),
                titulo: t.titulo.clone(),
                puerta: f.nombre(),
                desde: t.ultima_transicion.clone(),
                version: e.versiones.get(&t.id).cloned(),
            })
        })
        .collect();
    let mut avisos = avisos_de(s);
    avisos.extend(e.avisos.iter().cloned());
    Panel {
        version: VERSION,
        proyecto: Proyecto {
            id: e.nombre.to_owned(),
            nombre: e.nombre.to_owned(),
            formato: e.formato.texto(),
        },
        generado: Generado {
            instante: crate::fecha::instante(e.ahora),
            rama_estado: e.rama_estado.map(str::to_owned),
            develop: e.develop.map(str::to_owned),
        },
        modo: MODO_LECTURA,
        por_estado,
        en_marcha: s.en_marcha.clone(),
        listas: s.listas.clone(),
        siguiente: s.listas.first().cloned(),
        bloqueadas,
        hitos: hitos_de(s, &tareas),
        coste: CosteRaiz::de(&coste::de_proyecto(&costes)),
        tareas,
        avisos,
        pendiente_de_ti,
        reparto: e.reparto.clone(),
    }
}

/// Los hitos con titulo en el orden de la zona manual y, detras, los que solo
/// tienen tareas, por el orden de `Hitos::rango`; cada uno con sus totales.
fn hitos_de(s: &Situacion, tareas: &[Tarea]) -> Vec<Hito> {
    let mut numeros = s.hitos.numeros();
    let mut sin_titulo: Vec<u32> = tareas
        .iter()
        .map(|t| t.hito)
        .filter(|h| !numeros.contains(h))
        .collect();
    sin_titulo.sort_unstable();
    sin_titulo.dedup();
    numeros.extend(sin_titulo);
    numeros
        .into_iter()
        .map(|h| {
            let de: Vec<&Tarea> = tareas
                .iter()
                .filter(|t| t.hito == h && t.estado != DESCARTADA)
                .collect();
            Hito {
                hito: h,
                codigo: format!("H{h}"),
                titulo: s.hitos.titulo(h).map(str::to_owned),
                total: de.len(),
                terminadas: de.iter().filter(|t| t.estado == TERMINADA).count(),
            }
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;

    /// `Tokens` dice las fases en el orden de `FASES_TOKENS`, con `null` para
    /// las que no estan registradas (nunca 0).
    #[test]
    fn tokens_en_el_orden_de_las_fases_y_null_si_faltan() {
        let v = serde_json::to_value(Tokens::de([Some(1), None, Some(3), None, Some(5)]))
            .unwrap_or_default();
        let claves: Vec<&str> = v
            .as_object()
            .map(|o| o.keys().map(String::as_str).collect())
            .unwrap_or_default();
        let mut esperadas = FASES_TOKENS.to_vec();
        esperadas.sort_unstable();
        let mut ordenadas = claves.clone();
        ordenadas.sort_unstable();
        assert_eq!(ordenadas, esperadas);
        for (fase, valor) in FASES_TOKENS
            .iter()
            .zip([Some(1), None, Some(3), None, Some(5)])
        {
            assert_eq!(v[*fase], serde_json::json!(valor), "{fase}");
        }
    }
}
