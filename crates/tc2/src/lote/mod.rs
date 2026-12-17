//! `tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <n>
//! [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <MIN>]
//! [--informe]`
//! (F4-7; RF-27, RR-18; ADR F1-16): una secuencia de tareas sin preguntas,
//! cada una integrada en `lote/<nombre>` (la siguiente ve el codigo de la
//! anterior) y un unico PR del lote contra `develop` que mergea la persona.
//!
//! Es un adaptador sobre el paso de `tc2 auto` (F4-4), no un segundo
//! orquestador: un paso por llamada y sin estado propio (D1a de TASK-086).
//! Cada llamada lee los hechos (la rama de estado, el diario
//! `lotes/<nombre>.yml` y el primer padre de `lote/<nombre>`), deduce lo que
//! toca ([`paso::siguiente_paso`]) y hace una cosa:
//!
//! - `crear-rama-lote`: reserva el diario (`lanzado`, CAS del nombre) y crea
//!   `lote/<nombre>` en `origin` desde `origin/develop`, con el agente;
//! - `reservar`: `base: lote/<nombre>` en el `tarea.md` de la siguiente
//!   (`empezada`): desde ahi `start`, `review`, `auto` y `actualizar-rama`
//!   usan esa base. Antes, la puerta del presupuesto (TASK-087d): si lo
//!   gastado mas una tarea tipica pasa del tope, para con
//!   `presupuesto-de-lote` sin reservar, sin apartar y sin anotar `parada`
//!   (D-d5: se vuelve a detectar en cada llamada); una tarea ya reservada
//!   no se corta (D2);
//! - `tarea`: un paso de [`auto::auto_con`] en modo `automatico` (D4a); lo
//!   que siga (`accion=continuar`, con `delegar=`) pasa tal cual a quien
//!   llama; `merge-pr` en verde se integra (`integrar-en-lote` con el sha
//!   revisado, tras comprobar que la rama en `origin` sigue en el); una
//!   parada de la tarea ([`paso::efecto`], D6 de TASK-087) la aparta con sus
//!   dependientes (`apartar`, una transaccion) y el lote sigue; cualquier
//!   otra **para el lote** y anota `parada`. Cada `delegar=correccion` se
//!   anota en el diario (`correccion`, con el sha revisado); si `auto` la
//!   vuelve a pedir sobre ese sha (o sin sha), el agente no dejo commit y
//!   la tarea se aparta con `correccion-sin-commit` (TASK-208);
//! - `final`: con todas integradas o apartadas (y alguna integrada), el PR
//!   de `lote/<nombre>` contra `develop` (`pr-final`), con el informe del
//!   lote ([`informe::informe`], TASK-087e) como cuerpo; sin ninguna
//!   integrada, para con `nada-que-integrar`;
//! - `fin`: con el PR final abierto, lo mergea la persona; mientras el
//!   `sha` de alguna `integrada` del diario no este en `origin/develop`,
//!   `esperando motivo=merge-pr`. Tras el merge, cierra cada integrada con
//!   la operacion de `finish` ([`Terminar`], sus mismas guardas, una
//!   transaccion por tarea), que deja su `## Duracion` (F8-7, D6 y P1a de
//!   TASK-090c): `cerradas=` y las rechazadas en `sin-cerrar=<id>:<motivo>`;
//!   repetir converge (`sin-cambios`). Un merge con squash no deja esos
//!   `sha` en `develop`: el lote se queda esperando y no cierra nada.
//!
//! Antes de cualquier paso, con el diario: si las tareas no son las del
//! manifiesto, para (`manifiesto-cambiado`); si tiene una `parada` sin
//! `reanudado` detras ([`Diario::parada_pendiente`], TASK-087c), para con
//! `motivo=parado parada=<motivo>` sin tocar nada hasta que la persona
//! repite con `--reanudar`, que anota `reanudado` y sigue en la misma
//! llamada (`reanudado=si`) sin repetir integradas ni apartadas (las del
//! primer padre y del diario); `--reanudar` sin parada da el paso normal.
//! Solo anotan `parada` las paradas de la tarea que no la apartan (D-c1); las
//! de esta comprobacion se vuelven a detectar en cada llamada. Despues,
//! [`primer_padre::integradas`] (D3a de F1-16): un commit ajeno en
//! `lote/<nombre>` para el lote y el PR final no se abre; un merge de una
//! tarea del lote ausente del diario cuyo segundo padre es la punta de su
//! rama en `origin` se anota `integrada` con `motivo: reconciliada`
//! (`reconciliadas=`).
//!
//! Presupuesto (TASK-087d): `--presupuesto-tokens` y `--presupuesto-tiempo`
//! se anotan en `lanzado`; el vigente es la ultima cifra de cada dimension
//! ([`Diario::presupuesto`]). Otras cifras solo con `--reanudar`, que anota
//! `presupuesto` (en la misma transaccion que `reanudado`, si lo hay) y ya
//! cuentan en esa llamada; sin `--reanudar`, para con
//! `presupuesto-sin-reanudar` (D-d1); las mismas, nada. Lo gastado
//! ([`gasto_del_lote`]): los tokens del frontmatter de las tareas del lote
//! (las 3 fases) y los minutos de calendario desde `lanzado` (sin descontar
//! paradas); la tarea tipica, la mediana de las integradas (0 sin ninguna,
//! D-d2). Divergencias con el ADR F1-16, anotadas sin editarlo (D-d4): los
//! tokens salen del frontmatter de cada tarea y no de un contador del lote
//! (D3; en `tc2` solo `pausa --sesion` escribe `tokens_implementacion`,
//! desde TASK-172b, asi que `--presupuesto-tokens` para con lo que se
//! registro al pausar o anoto alguien, y el tope fiable sigue siendo
//! `--presupuesto-tiempo`), y el tiempo va en minutos y no en
//! horas (D-d3).
//!
//! Progreso (F4-9): tras `crear-rama-lote`, `reservar` e `integrar`
//! correctos (cuando cambian los recuentos), en el paso en marcha que sigue
//! a `--reanudar`, o en cualquier paso `ok` si falta, se escribe
//! `progreso/lote-<nombre>.json` ([`crate::progreso::lote`]), que la status
//! line y `status --seguir` pintan; en `final`, `fin` y cualquier `parar` se
//! borra (tambien el huerfano de un lote parado). Si no se puede, la linea
//! lleva `progreso=no-escrito` y el paso sigue.
//!
//! Informe (TASK-087e): `--informe` imprime el informe del lote tras la
//! linea `lote ok nombre= etapa=informe accion=detener`, sin dar paso: solo
//! lee los hechos (ni plataforma, ni diario, ni progreso; por eso no pasa la
//! guarda de la credencial de la persona, D-e2); sin diario, `rechazada
//! motivo=sin-diario`.
//!
//! Linea: `lote <resultado> nombre= etapa= accion= [tarea=] [motivo=] [pr=]
//! [orden=] [fuera=] [apartadas=] [parada=] [excede= gastado= tipica=
//! presupuesto=] [reanudado=si] [reconciliadas=] [cerradas=]
//! [sin-cerrar=] [progreso=]` y, en
//! `etapa=tarea`, las claves de `auto`.

pub mod diario;
pub mod informe;
pub mod paso;
pub mod planificar;
mod primer_padre;

use std::collections::{BTreeMap, BTreeSet};

use crate::carril::Accion;
use crate::ciclo::Terminar;
use crate::contrato::{Informe, Resultado};
use crate::estado::{self, Estado, Fallo, como_orden};
use crate::git;
use crate::grafo::Nodo;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::lote as txt;
use crate::metricas::Fila;
use crate::plataforma::Rol;
use crate::revision;
use crate::tarea::{Cuerpo, Documento, PREFIJO_LOTE, Tarea};

use diario::{Anotar, Diario, Evento, Lanzar, Presupuesto};
use paso::{Efecto, Gasto, Hechos, Paso, TrasAuto};

/// Nombre de la orden.
pub const NOMBRE: &str = "lote";

/// Flag del informe del lote (TASK-087e).
pub const INFORME: &str = "--informe";

/// Tareas de un lote como mucho.
pub(crate) const MAX_TAREAS: usize = 100;

/// Lo que pide la orden: el nombre del lote y sus tareas, en el orden dado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pedido {
    /// `<nombre>` de `lote/<nombre>`.
    pub nombre: String,
    /// IDs, sin repetir.
    pub ids: Vec<String>,
    /// `--reanudar`: seguir tras una `parada` del diario (TASK-087c).
    pub reanudar: bool,
    /// `--presupuesto-tokens` y `--presupuesto-tiempo` (TASK-087d).
    pub presupuesto: Presupuesto,
    /// `--informe`: imprimir el informe del lote sin dar paso (TASK-087e).
    pub informe: bool,
}

/// Lee los argumentos (sin `--json`): `--nombre <n>`, `--reanudar`,
/// `--informe`, `--presupuesto-tokens <N>` y `--presupuesto-tiempo <MIN>` (enteros
/// mayores que 0) y un rango `TASK-a..TASK-b` (mismas cifras, sin sufijo) o
/// una lista de IDs. El error es el `motivo=` del uso.
pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
    let mut nombre = None;
    let mut reanudar = false;
    let mut informe = false;
    let mut presupuesto = Presupuesto::default();
    let mut resto = Vec::new();
    let mut it = args.iter();
    let cifra = |it: &mut std::slice::Iter<'_, String>| {
        it.next()
            .and_then(|n| n.parse::<u64>().ok())
            .filter(|n| *n > 0)
            .ok_or("presupuesto-invalido")
            .map(Some)
    };
    while let Some(a) = it.next() {
        if a == "--nombre" {
            nombre = Some(it.next().ok_or("sin-nombre")?.clone());
        } else if a == "--reanudar" {
            reanudar = true;
        } else if a == INFORME {
            informe = true;
        } else if a == "--presupuesto-tokens" {
            presupuesto.tokens = cifra(&mut it)?;
        } else if a == "--presupuesto-tiempo" {
            presupuesto.minutos = cifra(&mut it)?;
        } else {
            resto.push(a.as_str());
        }
    }
    let nombre = nombre.ok_or("sin-nombre")?;
    if !crate::tarea::rama_de_lote_valida(&format!("{PREFIJO_LOTE}{nombre}")) {
        return Err("nombre-invalido");
    }
    let ids = match resto.as_slice() {
        [] => return Err("sin-tareas"),
        [r] if r.contains("..") => rango(r)?,
        lista => {
            let mut v: Vec<String> = Vec::new();
            for id in lista {
                if !crate::tarea::id_valido(id) {
                    return Err("id-invalido");
                }
                if v.iter().any(|x| x == id) {
                    return Err("id-repetido");
                }
                v.push((*id).to_owned());
            }
            v
        }
    };
    if ids.len() > MAX_TAREAS {
        return Err("demasiadas-tareas");
    }
    Ok(Pedido {
        nombre,
        ids,
        reanudar,
        presupuesto,
        informe,
    })
}

/// `TASK-a..TASK-b` con las mismas cifras y sin sufijo, `a <= b`; el error
/// es el `motivo=`: `rango-invalido` o, si pasa de [`MAX_TAREAS`],
/// `demasiadas-tareas` (sin crear la lista).
fn rango(r: &str) -> Result<Vec<String>, &'static str> {
    let cifras = |id: &str| -> Option<(usize, u64)> {
        let n = id.strip_prefix("TASK-")?;
        (crate::tarea::id_valido(id) && n.bytes().all(|c| c.is_ascii_digit()))
            .then(|| Some((n.len(), n.parse().ok()?)))
            .flatten()
    };
    let par = r
        .split_once("..")
        .and_then(|(a, b)| Some((cifras(a)?, cifras(b)?)));
    let Some(((ancho, desde), (ancho_b, hasta))) = par else {
        return Err("rango-invalido");
    };
    if ancho != ancho_b || desde > hasta {
        return Err("rango-invalido");
    }
    if hasta - desde >= MAX_TAREAS as u64 {
        return Err("demasiadas-tareas");
    }
    Ok((desde..=hasta)
        .map(|n| format!("TASK-{n:0ancho$}"))
        .collect())
}

/// D2a de F1-16, mientras F1-8 A5 siga abierto: el lote no se lanza en una
/// sesion con la credencial de la persona (su token o su App) en el entorno
/// que da `leer`, con o sin terminal.
pub fn con_credencial_de_persona(leer: impl Fn(&str) -> Option<String>) -> bool {
    let hay = |v: &str| leer(v).is_some_and(|x| !x.trim().is_empty());
    hay(Rol::Persona.variable())
        || Rol::Persona
            .variables_app()
            .is_some_and(|(a, b)| hay(a) || hay(b))
}

/// `lote ...` (sin `--json`, que quita `lib.rs`). El entorno es el de
/// `review`, como `auto`.
pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
    orden_informe(args, e).0
}

/// `lote ...` con el texto del informe si es `--informe` y sale bien: un
/// paso del lote ([`lote_en`]) o su informe ([`informe_en`]).
pub fn orden_informe(args: &[String], e: &revision::Entorno<'_>) -> (Informe, Option<String>) {
    match pedido_de(args) {
        Ok(p) if p.informe => informe_en(e, &p),
        Ok(p) => (lote_en(e, &p), None),
        Err(motivo) => (
            Informe::nuevo(NOMBRE, Resultado::Uso)
                .con("motivo", motivo)
                .diagnostico(&txt::USO_LOTE),
            None,
        ),
    }
}

/// El informe del lote `p` en el repo de `e`, sin dar paso (TASK-087e):
/// solo lee los hechos ([`Lote::nuevo`]); ni plataforma, ni diario, ni
/// progreso. Sin diario, `rechazada motivo=sin-diario`.
pub fn informe_en(e: &revision::Entorno<'_>, p: &Pedido) -> (Informe, Option<String>) {
    let r = Lote::nuevo(e, p).and_then(|l| match &l.diario {
        Some(d) => Ok(informe::informe(d, &l.plan.fuera, &l.filas_del_lote()?)),
        None => Err(sin_diario(&p.nombre)),
    });
    let (i, texto) = match r {
        Ok(t) => (linea(Resultado::Ok, "informe", Accion::Detener), Some(t)),
        Err(i) => (i, None),
    };
    (como_orden(i, NOMBRE, "nombre", &p.nombre), texto)
}

/// El rechazo de un lote `nombre` sin diario.
fn sin_diario(nombre: &str) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "sin-diario")
        .diagnostico(Mensaje::nuevo(&txt::SIN_DIARIO).con("nombre", nombre))
}

/// Un paso del lote `p` en el repo de `e`.
pub fn lote_en(e: &revision::Entorno<'_>, p: &Pedido) -> Informe {
    let i = match Lote::nuevo(e, p) {
        Ok(l) => {
            let i = match l.paso() {
                Ok(i) | Err(i) => i,
            };
            l.con_progreso(i)
        }
        Err(i) => i,
    };
    como_orden(i, NOMBRE, "nombre", &p.nombre)
}

/// Una linea del lote.
fn linea(r: Resultado, etapa: &str, accion: Accion) -> Informe {
    Informe::nuevo(NOMBRE, r)
        .con("etapa", etapa)
        .con("accion", accion.nombre())
}

/// Que hacer con el progreso del lote tras un paso (F4-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QueProgreso {
    /// Calcularlo y escribirlo.
    Escribir,
    /// Borrarlo.
    Borrar,
    /// Dejarlo como esta.
    Nada,
}

/// Que hacer con el progreso tras un paso de `etapa` con resultado `r`:
/// borrarlo en `parar`, `final` y `fin`; escribirlo si el paso cambio los
/// recuentos (`crear-rama-lote`, `reservar` o `integrar` con `ok`), si es
/// el paso en marcha (`ok`, `sin-cambios` o `esperando`: delegar en `auto`
/// o esperar el check) que sigue a `--reanudar` (`reanudado`, TASK-087c), o
/// si cualquier otro paso en marcha no lo encuentra (`existe`, que solo se
/// mira entonces: reintentar un `no-escrito`; el historico O(N) no se abre
/// en cada paso).
fn que_progreso(
    etapa: &str,
    r: Resultado,
    reanudado: bool,
    existe: impl FnOnce() -> bool,
) -> QueProgreso {
    let en_marcha = matches!(
        r,
        Resultado::Ok | Resultado::SinCambios | Resultado::Esperando
    );
    match etapa {
        "parar" | "final" | "fin" => QueProgreso::Borrar,
        "crear-rama-lote" | "reservar" | "integrar" if r == Resultado::Ok => QueProgreso::Escribir,
        _ if !en_marcha || (!reanudado && existe()) => QueProgreso::Nada,
        _ => QueProgreso::Escribir,
    }
}

/// Las integradas del progreso: las del diario y `recien` (la que se acaba
/// de integrar, que el diario leido al empezar aun no tiene), sin repetir.
fn integradas_con(diario: Option<&Diario>, recien: Option<&str>) -> Vec<String> {
    let mut v = diario.map(Diario::ids_integradas).unwrap_or_default();
    if let Some(id) = recien.filter(|id| !v.iter().any(|x| x == id)) {
        v.push(id.to_owned());
    }
    v
}

/// Las apartadas del progreso: lo que no entra (`fuera`, de `planificar`) y
/// las apartadas del diario con su motivo, sin repetir una tarea.
fn fuera_con_apartadas<'a>(
    fuera: &'a [(String, &'static str)],
    diario: Option<&'a Diario>,
) -> Vec<(String, &'a str)> {
    let mut v: Vec<(String, &str)> = fuera.iter().map(|(id, m)| (id.clone(), *m)).collect();
    for (id, m) in diario.map(Diario::apartadas).unwrap_or_default() {
        if !v.iter().any(|(x, _)| x == id) {
            v.push((id.to_owned(), m));
        }
    }
    v
}

/// El presupuesto de esta llamada y lo que hay que anotar (TASK-087d): las
/// cifras `pedido` que difieren de las del `vigente` son la ampliacion
/// (`None` si no hay ninguna), y el limite es el vigente con ellas.
fn ampliar(vigente: Presupuesto, pedido: Presupuesto) -> (Presupuesto, Option<Presupuesto>) {
    let nueva = |v: Option<u64>, p: Option<u64>| p.filter(|p| v != Some(*p));
    let a = Presupuesto {
        tokens: nueva(vigente.tokens, pedido.tokens),
        minutos: nueva(vigente.minutos, pedido.minutos),
    };
    let limite = Presupuesto {
        tokens: a.tokens.or(vigente.tokens),
        minutos: a.minutos.or(vigente.minutos),
    };
    (limite, (a != Presupuesto::default()).then_some(a))
}

/// Lo gastado por el lote y lo que gasta una tarea tipica (TASK-087d), sin
/// E/S. Tokens: los del frontmatter de las tareas del diario, las 3 fases
/// ([`crate::metricas::fila`]; sin registrar, 0). Minutos: de calendario
/// desde `lanzado` hasta `ahora`. La tipica: la mediana de los tokens de las
/// `integradas` que los tienen y de sus minutos de `empezada` a `integrada`
/// en el diario; sin ninguna, 0 (D-d2).
fn gasto_del_lote(
    tareas: &[(Tarea, Cuerpo)],
    diario: &Diario,
    integradas: &[String],
    ahora: u64,
) -> (Gasto, Gasto) {
    let tokens_de = |id: &String| -> Option<u64> {
        let (t, c) = tareas.iter().find(|(t, _)| t.id == *id)?;
        let doc = Documento::Formato2(t.clone(), c.clone());
        crate::metricas::fila("", &doc, &[]).tokens_total()
    };
    let tokens = diario
        .tareas
        .iter()
        .filter_map(tokens_de)
        .fold(0, u64::saturating_add);
    let minutos = diario
        .lanzado_en()
        .and_then(|l| u64::try_from(l).ok())
        .map_or(0, |l| ahora.saturating_sub(l) / 60);
    let instante = |clase: &str, id: &str| {
        diario
            .eventos
            .iter()
            .find(|e| e.evento == clase && e.id.as_deref() == Some(id))
            .and_then(|e| crate::fecha::segundos_de(&e.fecha))
    };
    let mediana = |xs: Vec<f64>| crate::estimacion::mediana(&xs).map_or(0, |m| m.round() as u64);
    let tipica = Gasto {
        tokens: mediana(
            integradas
                .iter()
                .filter_map(tokens_de)
                .map(|n| n as f64)
                .collect(),
        ),
        minutos: mediana(
            integradas
                .iter()
                .filter_map(|id| {
                    let s = instante(diario::INTEGRADA, id)? - instante(diario::EMPEZADA, id)?;
                    Some(s as f64 / 60.0)
                })
                .collect(),
        ),
    };
    (Gasto { tokens, minutos }, tipica)
}

/// `i` con `progreso=no-escrito` si el progreso no se pudo escribir ni
/// borrar (`hecho` falso); el paso sigue igual.
fn con_no_escrito(i: Informe, hecho: bool) -> Informe {
    if hecho {
        i
    } else {
        i.con(crate::progreso::CLAVE, crate::progreso::NO_ESCRITO)
    }
}

/// Lo que comparte una llamada.
struct Lote<'a> {
    e: &'a revision::Entorno<'a>,
    p: &'a Pedido,
    principal: std::path::PathBuf,
    /// `lote/<nombre>`.
    rama: String,
    /// Las tareas pedidas con su cuerpo (la estimacion del progreso).
    tareas: Vec<(Tarea, Cuerpo)>,
    plan: planificar::Plan,
    diario: Option<Diario>,
    /// El estado leido al empezar (el historico del progreso).
    vista: estado::Vista<'a>,
    /// El origen del check `verificacion` (TASK-207): `None` si la
    /// configuracion no da uno fijo (GitLab, o sin plataforma).
    verificacion: Option<u64>,
    /// La base declara `modo_revision: local` (TASK-209b): el lote no da
    /// paso.
    sin_puertas: bool,
}

impl<'a> Lote<'a> {
    /// Lee los hechos: el remoto, las tareas, sus dependencias de fuera, la
    /// configuracion, el plan y el diario.
    fn nuevo(e: &'a revision::Entorno<'a>, p: &'a Pedido) -> Result<Self, Informe> {
        let b = e.base;
        let principal = git::traer(b.git, b.dir, NOMBRE)?;
        let vista = estado::leer(b.git, b.dir)?;
        let config = crate::config::de_base_o_suelo(b.git, &principal, NOMBRE)?;
        let tareas = p
            .ids
            .iter()
            .map(|id| estado::tarea_de(&vista, id))
            .collect::<Result<Vec<_>, Fallo>>()
            .map_err(|f| f.informe(NOMBRE))?;
        let mut externas: BTreeMap<String, Option<String>> = BTreeMap::new();
        for d in tareas.iter().flat_map(|(t, _)| &t.dependencias) {
            if p.ids.contains(d) || externas.contains_key(d) {
                continue;
            }
            let texto = vista
                .leer(&format!("{d}/tarea.md"))
                .map_err(|f| f.informe(NOMBRE))?;
            // La regla de `start`: una que no existe no bloquea; una
            // ilegible o descartada, si.
            let e = texto.map(|x| match crate::tarea::leer(&x) {
                Ok(doc) => match Nodo::de(&doc).estado() {
                    Some(s) => s.to_owned(),
                    None => crate::tarea::DESCARTADA.to_owned(),
                },
                Err(_) => "ilegible".to_owned(),
            });
            externas.insert(d.clone(), e);
        }
        let rama = format!("{PREFIJO_LOTE}{}", p.nombre);
        let refs: Vec<&Tarea> = tareas.iter().map(|(t, _)| t).collect();
        let plan = planificar::planificar(&rama, &refs, &externas, &config);
        let diario = diario::leer(&vista, &p.nombre).map_err(|f| f.informe(NOMBRE))?;
        let verificacion = config
            .plataforma
            .as_ref()
            .and_then(|c| crate::plataforma::puertas::origenes(c.proveedor, c.revisor_id).ok())
            .and_then(|o| o.de("verificacion"));
        let sin_puertas = revision::modo_de(&config) == revision::Modo::Local;
        Ok(Self {
            e,
            p,
            principal,
            rama,
            tareas,
            plan,
            diario,
            vista,
            verificacion,
            sin_puertas,
        })
    }

    /// Las claves del plan: el orden y lo que no entra.
    fn con_plan(&self, i: Informe) -> Informe {
        let i = i.con_lista("orden", self.plan.orden.clone());
        if self.plan.fuera.is_empty() {
            return i;
        }
        i.con_lista(
            "fuera",
            self.plan
                .fuera
                .iter()
                .map(|(id, m)| format!("{id}:{m}"))
                .collect(),
        )
    }

    /// Una parada del lote que no viene de `auto`: `rechazada` con motivo.
    fn parar(&self, motivo: &str, m: Mensaje) -> Informe {
        linea(Resultado::Rechazada, "parar", Accion::Detener)
            .con("motivo", motivo)
            .diagnostico(m)
    }

    fn paso(&self) -> Result<Informe, Informe> {
        let g = self.e.base.git;
        // Con el PR final abierto el lote ya acabo: las tareas pueden estar
        // terminadas y la rama borrada, y no se mira nada mas.
        let pr_final = self.diario.as_ref().and_then(Diario::pr_final);
        // TASK-209b: sin puertas mergea la persona; el lote integraria sin
        // ella. Para antes de tocar nada (ni rama, ni diario, ni `auto`).
        if pr_final.is_none() && self.sin_puertas {
            return Ok(self.parar("lote-sin-modo-local", Mensaje::nuevo(&txt::SIN_MODO_LOCAL)));
        }
        if pr_final.is_none() && self.plan.orden.is_empty() {
            return Ok(self.con_plan(self.parar("nada-que-integrar", Mensaje::nuevo(&txt::NADA))));
        }
        let abierto = self.diario.as_ref().filter(|_| pr_final.is_none());
        // El manifiesto se fija al lanzar: si el plan cambio, para.
        if abierto.is_some_and(|d| d.tareas != self.plan.orden) {
            return Ok(
                self.con_plan(self.parar("manifiesto-cambiado", Mensaje::nuevo(&txt::MANIFIESTO)))
            );
        }
        // Parado: no sigue sin `--reanudar` (TASK-087c; D-c2: sin parada,
        // `--reanudar` da el paso normal y no anota nada).
        let parada = abierto.and_then(Diario::parada_pendiente);
        if let Some(motivo) = parada.filter(|_| !self.p.reanudar) {
            return Ok(self
                .parar("parado", Mensaje::nuevo(&txt::PARADO))
                .con("parada", motivo));
        }
        // Un presupuesto con otras cifras que el vigente solo cambia con
        // `--reanudar` (D-d1 de TASK-087d), en la misma transaccion que el
        // `reanudado`; el limite de esta llamada ya cuenta con el.
        let (limite, ampliacion) = match abierto {
            Some(d) => ampliar(d.presupuesto(), self.p.presupuesto),
            None => (self.p.presupuesto, None),
        };
        let mut eventos = Vec::new();
        if parada.is_some() {
            eventos.push(Evento::nuevo(diario::REANUDADO, self.e.base.ahora));
        }
        if let Some(a) = ampliacion {
            if !self.p.reanudar {
                return Ok(self.parar(
                    "presupuesto-sin-reanudar",
                    Mensaje::nuevo(&txt::PRESUPUESTO_SIN_REANUDAR),
                ));
            }
            eventos.push(Evento::nuevo(diario::PRESUPUESTO, self.e.base.ahora).con_presupuesto(a));
        }
        if !eventos.is_empty() {
            self.anotar(eventos)?;
        }
        let reanudado = parada.is_some();
        let punta = git::en_origin(&self.rama);
        let rama_creada = git::commit_de(g, &self.principal, NOMBRE, &punta)?.is_some();
        let mut reconciliadas = Vec::new();
        let integradas = match &self.diario {
            Some(_) if pr_final.is_some() => Vec::new(),
            Some(d) if rama_creada => {
                let punta_de = |id: &str| self.punta_de(id);
                match primer_padre::integradas(g, &self.principal, NOMBRE, &punta, d, &punta_de)? {
                    Ok((v, r)) => {
                        reconciliadas = r;
                        v
                    }
                    Err(sha) => {
                        return Ok(self
                            .parar("lote-con-commits-ajenos", Mensaje::nuevo(&txt::AJENOS))
                            .con("commit", sha));
                    }
                }
            }
            Some(_) => Vec::new(),
            None if rama_creada => {
                return Ok(self.parar("rama-de-lote-ajena", Mensaje::nuevo(&txt::RAMA_AJENA)));
            }
            None => Vec::new(),
        };
        let reservadas: Vec<String> = self
            .tareas
            .iter()
            .filter(|(t, _)| t.base.as_deref() == Some(self.rama.as_str()))
            .map(|(t, _)| t.id.clone())
            .collect();
        let apartadas = match &self.diario {
            Some(d) if pr_final.is_none() => d.ids_apartadas(),
            _ => Vec::new(),
        };
        let anotadas: Vec<Evento> = reconciliadas
            .iter()
            .map(|(id, sha)| {
                let mut e = Evento::nuevo(diario::INTEGRADA, self.e.base.ahora).de(id);
                e.sha = Some(sha.clone());
                e.motivo = Some(diario::RECONCILIADA.to_owned());
                e
            })
            .collect();
        if !anotadas.is_empty() {
            self.anotar(anotadas.clone())?;
        }
        let h = Hechos {
            rama_creada,
            orden: &self.plan.orden,
            integradas: &integradas,
            apartadas: &apartadas,
            reservadas: &reservadas,
            pr_final,
        };
        let marcar = |mut i: Informe| {
            if reanudado {
                i = i.con("reanudado", "si");
            }
            if !reconciliadas.is_empty() {
                i = i.con_lista(
                    "reconciliadas",
                    reconciliadas.iter().map(|(id, _)| id.clone()).collect(),
                );
            }
            i
        };
        let i = match paso::siguiente_paso(&h) {
            Paso::CrearRama => self.crear_rama(),
            // La puerta del presupuesto (TASK-087d) solo antes de reservar:
            // una tarea reservada no se corta (D2).
            Paso::Reservar(id) => match self.sobre_presupuesto(&id, limite, &integradas) {
                Some(i) => Ok(i),
                None => {
                    self.anotar(vec![
                        Evento::nuevo(diario::EMPEZADA, self.e.base.ahora).de(&id),
                    ])?;
                    Ok(linea(Resultado::Ok, "reservar", Accion::Continuar).con("tarea", id))
                }
            },
            Paso::Tarea(id) => self.tarea(&id).map(|i| self.apartar_o_parar(&id, i)),
            Paso::Final => self.final_(&integradas, &anotadas),
            Paso::NadaQueIntegrar => {
                Ok(self.con_plan(self.parar("nada-que-integrar", Mensaje::nuevo(&txt::NADA))))
            }
            Paso::Fin(pr) => self.fin(pr),
        };
        i.map(marcar).map_err(marcar)
    }

    /// La parada `presupuesto-de-lote` si reservar `id` pasaria del
    /// presupuesto `limite` (TASK-087d): lo gastado ([`gasto_del_lote`]) mas
    /// una tarea tipica. Ni aparta ni anota `parada` (D-d5): se vuelve a
    /// detectar en cada llamada hasta que la persona amplia con `--reanudar`.
    fn sobre_presupuesto(
        &self,
        id: &str,
        limite: Presupuesto,
        integradas: &[String],
    ) -> Option<Informe> {
        if limite == Presupuesto::default() {
            return None;
        }
        let diario = self.diario.as_ref()?;
        let (gastado, tipica) = gasto_del_lote(&self.tareas, diario, integradas, self.e.base.ahora);
        let excede = paso::sobre_presupuesto(limite, gastado, tipica)?;
        let (g, t, tope) = match excede {
            "tokens" => (gastado.tokens, tipica.tokens, limite.tokens),
            _ => (gastado.minutos, tipica.minutos, limite.minutos),
        };
        Some(
            self.parar("presupuesto-de-lote", Mensaje::nuevo(&txt::PRESUPUESTO))
                .con("tarea", id)
                .con("excede", excede)
                .con("gastado", g.to_string())
                .con("tipica", t.to_string())
                .con("presupuesto", tope.unwrap_or_default().to_string()),
        )
    }

    /// El progreso del lote tras la linea `i` de este paso (F4-9), segun
    /// [`que_progreso`]; si no se puede, `progreso=no-escrito`.
    fn con_progreso(&self, i: Informe) -> Informe {
        let b = self.e.base;
        let etapa = i.valor("etapa").unwrap_or_default().to_owned();
        let reanudado = i.valor("reanudado") == Some("si");
        let que = que_progreso(&etapa, i.resultado, reanudado, || {
            crate::progreso::hay_lote(b.git, b.dir, &self.p.nombre)
        });
        let hecho = match que {
            QueProgreso::Escribir => {
                // Solo una integracion hecha: la espera de `verificacion`
                // tambien es `etapa=integrar` (MEN-1 de TASK-207).
                let recien = (etapa == "integrar" && i.resultado == Resultado::Ok)
                    .then(|| i.valor("tarea"))
                    .flatten();
                self.escribir_progreso(recien)
            }
            QueProgreso::Borrar => {
                crate::progreso::quitar_lote(b.git, b.dir, &self.p.nombre).is_ok()
            }
            QueProgreso::Nada => true,
        };
        con_no_escrito(i, hecho)
    }

    /// Calcula y escribe el progreso del lote con las integradas del diario
    /// y `recien` (la que se acaba de integrar). `false` si no se pudo.
    fn escribir_progreso(&self, recien: Option<&str>) -> bool {
        let b = self.e.base;
        let integradas = integradas_con(self.diario.as_ref(), recien);
        let Ok((h, _)) = crate::estimacion::historico_de(b.git, &self.principal, &self.vista)
        else {
            return false;
        };
        let apartadas = self
            .diario
            .as_ref()
            .map(Diario::ids_apartadas)
            .unwrap_or_default();
        let hechos = Hechos {
            rama_creada: true,
            orden: &self.plan.orden,
            integradas: &integradas,
            apartadas: &apartadas,
            reservadas: &[],
            pr_final: None,
        };
        let p = crate::progreso::lote::calcular(
            &self.p.nombre,
            &hechos,
            &fuera_con_apartadas(&self.plan.fuera, self.diario.as_ref()),
            &self.tareas,
            &h,
            b.ahora,
        );
        crate::progreso::escribir_lote_en(b.git, b.dir, &p).is_ok()
    }

    /// Escribe `op` por el punto unico de escritura; `ok` o `sin-cambios`.
    fn escribir(&self, op: &dyn estado::Operacion) -> Result<(), Informe> {
        let b = self.e.base;
        let t = crate::roadmap::transaccion_con_roadmap(b.git, b.dir, b.catalogo, op);
        match t.resultado {
            Resultado::Ok | Resultado::SinCambios => Ok(()),
            _ => Err(t),
        }
    }

    /// Anota `eventos` en el diario, en una sola transaccion.
    fn anotar(&self, eventos: Vec<Evento>) -> Result<(), Informe> {
        self.escribir(&Anotar {
            nombre: self.p.nombre.clone(),
            eventos,
        })
    }

    /// El punto unico de decision ante una parada de la tarea `id` (la
    /// linea `i` de [`Self::tarea`] o de [`Self::integrar`]; las demas pasan
    /// tal cual). Si su motivo es de la tarea ([`paso::efecto`]), la aparta
    /// con sus dependientes del lote (`depende-de-apartada`) en una sola
    /// transaccion y el lote sigue (`etapa=apartar accion=continuar`); si
    /// no, para el lote y anota `parada`. Si el diario no se puede escribir,
    /// la parada queda con `diario=no-escrito` (la llamada siguiente vuelve
    /// a decidir).
    fn apartar_o_parar(&self, id: &str, i: Informe) -> Informe {
        if i.valor("etapa") != Some("parar") {
            return i;
        }
        let ahora = self.e.base.ahora;
        let motivo = i.valor("motivo").unwrap_or_default().to_owned();
        let evento = |evento: &str, tarea: &str, motivo: &str| {
            let mut e = Evento::nuevo(evento, ahora).de(tarea);
            e.motivo = Some(motivo.to_owned());
            e
        };
        match paso::efecto(&motivo) {
            Efecto::Apartar(m) => {
                let del_lote: Vec<&Tarea> = self
                    .tareas
                    .iter()
                    .map(|(t, _)| t)
                    .filter(|t| self.plan.orden.contains(&t.id))
                    .collect();
                let semilla = BTreeSet::from([id.to_owned()]);
                let mut apartadas = vec![id.to_owned()];
                apartadas.extend(planificar::arrastrar(&del_lote, &semilla));
                let eventos = apartadas
                    .iter()
                    .map(|a| {
                        let m = if a == id {
                            m
                        } else {
                            diario::DEPENDE_DE_APARTADA
                        };
                        evento(diario::APARTADA, a, m)
                    })
                    .collect();
                if self.anotar(eventos).is_err() {
                    return i.con("diario", "no-escrito");
                }
                linea(Resultado::Ok, "apartar", Accion::Continuar)
                    .con("tarea", id)
                    .con("motivo", m)
                    .con_lista("apartadas", apartadas)
            }
            Efecto::Parar => {
                if self
                    .anotar(vec![evento(diario::PARADA, id, &motivo)])
                    .is_err()
                {
                    return i.con("diario", "no-escrito");
                }
                i
            }
        }
    }

    /// El diario (`lanzado`) y `lote/<nombre>` en `origin` desde
    /// `origin/develop`, con el agente.
    fn crear_rama(&self) -> Result<Informe, Informe> {
        let b = self.e.base;
        let desde = match &self.diario {
            Some(d) => d.desde.clone(),
            None => git::commit_de(b.git, &self.principal, NOMBRE, &git::en_origin("develop"))?
                .ok_or_else(|| self.parar("sin-develop", Mensaje::nuevo(&txt::SIN_DEVELOP)))?,
        };
        self.escribir(
            &Lanzar::nuevo(&self.p.nombre, &desde, &self.plan.orden, b.ahora)
                .con_presupuesto(self.p.presupuesto),
        )?;
        let Some(url) = git::estado::url_origin(b.git, &self.principal, NOMBRE)? else {
            return Err(self.parar("plataforma", Mensaje::nuevo(&txt::SIN_ORIGIN)));
        };
        let p = (self.e.conectar)()?;
        let agente = b.git.derivado(p.entorno_push(&url)?);
        let refspec = format!("{desde}:refs/heads/{}", self.rama);
        let pub_ =
            git::remoto::publicar(&agente, &self.principal, NOMBRE, &refspec, self.e.esperas)?;
        if !matches!(pub_.resultado, Resultado::Ok | Resultado::SinCambios) {
            return Err(Informe::nuevo(NOMBRE, pub_.resultado)
                .con("etapa", "crear-rama-lote")
                .con(
                    "motivo",
                    if pub_.motivo.is_empty() {
                        "push"
                    } else {
                        pub_.motivo
                    },
                ));
        }
        Ok(self.con_plan(
            linea(Resultado::Ok, "crear-rama-lote", Accion::Continuar)
                .con("rama", self.rama.as_str())
                .con("desde", crate::contrato::corto(&desde)),
        ))
    }

    /// Un paso de `auto` sobre `id` y lo que toca con su linea. TASK-208:
    /// una correccion que `auto` vuelve a pedir sobre el sha de la ultima
    /// delegada (o sin sha) es una parada `correccion-sin-commit`, que
    /// [`Self::apartar_o_parar`] aparta; si no, la correccion se anota en el
    /// diario (`correccion`, con el sha) antes de pasar la linea.
    fn tarea(&self, id: &str) -> Result<Informe, Informe> {
        let a = crate::auto::auto_con(self.e, id, true);
        let correcciones = self
            .diario
            .as_ref()
            .map(Diario::correcciones)
            .unwrap_or_default();
        let previa = correcciones
            .iter()
            .rev()
            .find(|(t, _)| *t == id)
            .map(|(_, sha)| *sha);
        let tras = if paso::correccion_sin_commit(&a, previa) {
            TrasAuto::Parar(paso::CORRECCION_SIN_COMMIT.to_owned())
        } else {
            if a.valor("delegar") == Some("correccion")
                && let Some(sha) = a.valor("sha")
            {
                let mut e = Evento::nuevo(diario::CORRECCION, self.e.base.ahora).de(id);
                e.sha = Some(sha.to_owned());
                self.anotar(vec![e])?;
            }
            paso::tras_auto(&a)
        };
        match tras {
            TrasAuto::Seguir => {
                let mut i = Informe::nuevo(NOMBRE, a.resultado)
                    .con("etapa", "tarea")
                    .con("tarea", id);
                i.claves
                    .extend(a.claves.into_iter().filter(|(k, _)| k != "id"));
                i.diagnostico = a.diagnostico;
                Ok(i)
            }
            TrasAuto::Parar(motivo) => {
                let mut i = Informe::nuevo(NOMBRE, a.resultado)
                    .con("etapa", "parar")
                    .con("accion", Accion::Detener.nombre())
                    .con("tarea", id)
                    .con("motivo", motivo.as_str());
                i.claves.extend(
                    a.claves
                        .into_iter()
                        // Sin `delegar`: una parada no delega (TASK-208).
                        .filter(|(k, _)| {
                            !["id", "accion", "motivo", "delegar"].contains(&k.as_str())
                        }),
                );
                i.diagnostico = a.diagnostico;
                Ok(i)
            }
            TrasAuto::Integrar { pr, sha } => self.integrar(id, pr, &sha),
        }
    }

    /// `integrar-en-lote` del PR `pr` de `id` en `sha` (el revisado), si la
    /// rama de la tarea en `origin` sigue en el (D5a: la guarda de
    /// procedencia acotada; el CAS lo hace la plataforma) y su check
    /// `verificacion` esta en verde (TASK-207: la revision IA en verde no
    /// basta; `lote/*` no tiene puerta que lo exija). En rojo, `sin-verde`
    /// (la aparta con `verificacion-en-rojo`); en curso o sin publicar,
    /// espera (`verificacion-pendiente`); sin origen o sin leer, para.
    fn integrar(&self, id: &str, pr: u64, sha: &str) -> Result<Informe, Informe> {
        let b = self.e.base;
        if self.punta_de(id)?.as_deref() != Some(sha) {
            return Ok(self
                .parar("interferida-rama", Mensaje::nuevo(&txt::INTERFERIDA))
                .con("tarea", id)
                .con("pr", pr.to_string()));
        }
        let p = (self.e.conectar)()?;
        let verificacion = match self.verificacion {
            Some(origen) => revision::estado_de_check(&*p, pr, "verificacion", origen),
            None => "sin-origen",
        };
        let detenida = |motivo: &str, m: &'static crate::i18n::Texto| {
            self.parar(motivo, Mensaje::nuevo(m))
                .con("tarea", id)
                .con("pr", pr.to_string())
        };
        match verificacion {
            "ok" => {}
            "fallo" => return Ok(detenida("sin-verde", &txt::VERIFICACION_ROJA)),
            "pendiente" => {
                return Ok(linea(Resultado::Esperando, "integrar", Accion::Continuar)
                    .con("tarea", id)
                    .con("pr", pr.to_string())
                    .con("motivo", "verificacion-pendiente")
                    .diagnostico(Mensaje::nuevo(&txt::VERIFICACION_PENDIENTE)));
            }
            "sin-origen" => {
                return Ok(detenida(
                    "verificacion-sin-origen",
                    &txt::VERIFICACION_SIN_ORIGEN,
                ));
            }
            _ => {
                return Ok(detenida(
                    "verificacion-sin-leer",
                    &txt::VERIFICACION_SIN_LEER,
                ));
            }
        }
        let r = p.integrar_en_lote(pr, sha, id, &self.rama);
        if r.resultado != Resultado::Ok {
            let motivo = match r.valor("motivo") {
                Some("head-cambiado") => "interferida-cas",
                Some(m) => m,
                None => "integrar-en-lote",
            };
            let mut i = linea(r.resultado, "parar", Accion::Detener)
                .con("tarea", id)
                .con("pr", pr.to_string())
                .con("motivo", motivo);
            i.diagnostico = r.diagnostico;
            return Ok(i);
        }
        let mut e = Evento::nuevo(diario::INTEGRADA, b.ahora).de(id);
        e.sha = Some(sha.to_owned());
        e.pr = Some(pr);
        self.anotar(vec![e])?;
        let mut i = linea(Resultado::Ok, "integrar", Accion::Continuar)
            .con("tarea", id)
            .con("pr", pr.to_string());
        if let Some(c) = r.valor("commit") {
            i = i.con("commit", c);
        }
        Ok(i)
    }

    /// La punta en `origin` de la rama de la tarea `id` del lote (`None` si
    /// no esta): la guarda de `integrar` y la reconciliacion del primer
    /// padre.
    fn punta_de(&self, id: &str) -> Result<Option<String>, Informe> {
        let rama = self
            .tareas
            .iter()
            .find(|(t, _)| t.id == id)
            .and_then(|(t, _)| t.rama.as_deref())
            .unwrap_or_default();
        git::commit_de(
            self.e.base.git,
            &self.principal,
            NOMBRE,
            &git::en_origin(rama),
        )
    }

    /// Las filas de metricas de las tareas del diario (rondas, tokens,
    /// hallazgos y `## Duracion` del informe, TASK-087e y F8-7), las de
    /// `tc2 metricas` ([`crate::metricas::fuente::fila_de_tarea`]); sin
    /// diario, ninguna. Un informe de `revision/` que no se lee es un error.
    fn filas_del_lote(&self) -> Result<Vec<Fila>, Informe> {
        let Some(d) = &self.diario else {
            return Ok(Vec::new());
        };
        let rutas = self.vista.rutas();
        self.tareas
            .iter()
            .filter(|(t, _)| d.tareas.contains(&t.id))
            .map(|(t, c)| {
                let doc = Documento::Formato2(t.clone(), c.clone());
                crate::metricas::fuente::fila_de_tarea(&self.vista, &rutas, "", &t.id, &doc)
                    .map_err(|f| f.informe(NOMBRE))
            })
            .collect()
    }

    /// La etapa `fin` con el PR final `pr` (ver el doc del modulo): espera
    /// al merge o cierra las integradas del diario con [`Terminar`].
    fn fin(&self, pr: u64) -> Result<Informe, Informe> {
        let Some(d) = &self.diario else {
            return Err(sin_diario(&self.p.nombre));
        };
        let b = self.e.base;
        let con_pr = |i: Informe| i.con("pr", pr.to_string());
        let develop = git::en_origin("develop");
        let mut ids: Vec<&str> = Vec::new();
        let mut mergeado = false;
        for e in d.eventos.iter().filter(|e| e.evento == diario::INTEGRADA) {
            let (Some(id), Some(sha)) = (e.id.as_deref(), e.sha.as_deref()) else {
                continue;
            };
            if !git::contiene(b.git, &self.principal, NOMBRE, sha, &develop)? {
                mergeado = false;
                break;
            }
            mergeado = true;
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        if !mergeado {
            return Ok(con_pr(
                linea(Resultado::Esperando, "fin", Accion::Detener).con("motivo", "merge-pr"),
            ));
        }
        let quien = (b.quien)()?;
        let commits = crate::estimacion::commits_de(b.git, b.dir);
        let (mut cerradas, mut sin_cerrar) = (Vec::new(), Vec::new());
        for id in ids {
            let op = Terminar::nueva(id, &quien, b.ahora).con_commits(commits.clone());
            match self.escribir(&op) {
                Ok(()) if op.escrito().is_some() => cerradas.push(id.to_owned()),
                Ok(()) => {}
                Err(i) => sin_cerrar.push(format!("{id}:{}", i.valor("motivo").unwrap_or("error"))),
            }
        }
        let resultado = match (cerradas.is_empty(), sin_cerrar.is_empty()) {
            (true, true) => Resultado::SinCambios,
            (true, false) => Resultado::Rechazada,
            _ => Resultado::Ok,
        };
        let mut i = con_pr(linea(resultado, "fin", Accion::Detener));
        if !cerradas.is_empty() {
            i = i.con_lista("cerradas", cerradas);
        }
        if !sin_cerrar.is_empty() {
            i = i
                .con("motivo", "sin-cerrar")
                .con_lista("sin-cerrar", sin_cerrar);
        }
        Ok(i)
    }

    /// El PR de `lote/<nombre>` contra `develop` con el agente; lo mergea la
    /// persona (`merge-pr`, F1-6 decision 4). El cuerpo es el informe del
    /// lote (D-e1 de TASK-087e, que revoca la Dc3 de TASK-087b: tambien las
    /// apartadas y las que no entraron), sobre el diario leido mas las
    /// reconciliadas que esta llamada acaba de anotar (`anotadas`).
    fn final_(&self, integradas: &[String], anotadas: &[Evento]) -> Result<Informe, Informe> {
        let Some(mut diario) = self.diario.clone() else {
            return Err(sin_diario(&self.p.nombre));
        };
        diario.eventos.extend_from_slice(anotadas);
        let cuerpo = informe::informe(&diario, &self.plan.fuera, &self.filas_del_lote()?);
        let p = (self.e.conectar)()?;
        let titulo = format!("Lote {}: {} tareas", self.p.nombre, integradas.len());
        let r = p.abrir_pr(&self.rama, "develop", &titulo, &cuerpo);
        let Some(pr) = r.valor("pr").and_then(|n| n.parse::<u64>().ok()) else {
            return Err(r);
        };
        let mut e = Evento::nuevo(diario::PR_FINAL, self.e.base.ahora);
        e.pr = Some(pr);
        self.anotar(vec![e])?;
        Ok(self.con_plan(
            linea(Resultado::Esperando, "final", Accion::Detener)
                .con("motivo", "merge-pr")
                .con("pr", pr.to_string()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::prueba::cadenas as args;

    /// El uso de la orden: rango con las mismas cifras, lista sin repetir y
    /// `--nombre` valido; y la guarda D2a de F1-16 con la credencial de la
    /// persona en el entorno.
    #[test]
    fn pedido_y_guarda_de_persona() {
        let p = pedido_de(&args(&["TASK-008..TASK-010", "--nombre", "noche"]));
        assert_eq!(
            p,
            Ok(Pedido {
                nombre: "noche".to_owned(),
                ids: args(&["TASK-008", "TASK-009", "TASK-010"]),
                reanudar: false,
                presupuesto: Presupuesto::default(),
                informe: false,
            })
        );
        // C1 de TASK-087d: cada flag en su dimension, en cualquier sitio.
        let p = pedido_de(&args(&[
            "--presupuesto-tiempo",
            "90",
            "TASK-001",
            "--nombre",
            "n1",
            "--presupuesto-tokens",
            "2000",
        ]));
        assert_eq!(
            p.map(|p| (p.ids, p.presupuesto)),
            Ok((
                args(&["TASK-001"]),
                Presupuesto {
                    tokens: Some(2000),
                    minutos: Some(90)
                }
            ))
        );
        let p = pedido_de(&args(&[
            "TASK-001",
            "--nombre",
            "n1",
            "--presupuesto-tokens",
            "7",
        ]));
        assert_eq!(
            p.map(|p| p.presupuesto),
            Ok(Presupuesto {
                tokens: Some(7),
                minutos: None
            })
        );
        let p = pedido_de(&args(&["--nombre", "n1", "TASK-002", "TASK-001"]));
        assert_eq!(p.map(|p| p.ids), Ok(args(&["TASK-002", "TASK-001"])));
        // C2 de TASK-087c: `--reanudar` en cualquier sitio, sin tomarlo por
        // una tarea.
        let p = pedido_de(&args(&["TASK-001", "--reanudar", "--nombre", "n1"]));
        assert_eq!(
            p.map(|p| (p.ids, p.reanudar)),
            Ok((args(&["TASK-001"]), true))
        );
        // C2 de TASK-087e: `--informe` en cualquier sitio, sin tomarlo por
        // una tarea.
        let p = pedido_de(&args(&["TASK-001", "--informe", "--nombre", "n1"]));
        assert_eq!(
            p.map(|p| (p.ids, p.informe, p.reanudar)),
            Ok((args(&["TASK-001"]), true, false))
        );
        for (a, m) in [
            (args(&["TASK-001"]), "sin-nombre"),
            (args(&["TASK-001", "--nombre", "Mal"]), "nombre-invalido"),
            (args(&["--nombre", "n"]), "sin-tareas"),
            (
                args(&["TASK-010..TASK-008", "--nombre", "n"]),
                "rango-invalido",
            ),
            (
                args(&["TASK-010..TASK-0100", "--nombre", "n"]),
                "rango-invalido",
            ),
            (
                args(&["TASK-001", "TASK-001", "--nombre", "n"]),
                "id-repetido",
            ),
            (args(&["task-1", "--nombre", "n"]), "id-invalido"),
            (
                args(&["TASK-001..TASK-300", "--nombre", "n"]),
                "demasiadas-tareas",
            ),
            (args(&["TASK-001..", "--nombre", "n"]), "rango-invalido"),
            (
                args(&["TASK-001", "--nombre", "n", "--presupuesto-tokens", "0"]),
                "presupuesto-invalido",
            ),
            (
                args(&["TASK-001", "--nombre", "n", "--presupuesto-tiempo", "1h"]),
                "presupuesto-invalido",
            ),
            (
                args(&["TASK-001", "--nombre", "n", "--presupuesto-tiempo", "-5"]),
                "presupuesto-invalido",
            ),
            (
                args(&["TASK-001", "--nombre", "n", "--presupuesto-tokens"]),
                "presupuesto-invalido",
            ),
        ] {
            assert_eq!(pedido_de(&a), Err(m), "{a:?}");
        }
        assert!(con_credencial_de_persona(
            |v| (v == "TC2_TOKEN_PERSONA").then(|| "t".to_owned())
        ));
        assert!(!con_credencial_de_persona(
            |v| (v == "TC2_TOKEN_AGENTE").then(|| "t".to_owned())
        ));
        assert!(!con_credencial_de_persona(|_| Some(" ".to_owned())));
    }

    /// IMP-1 e IMP-2 de la ronda 1 de TASK-088: que se hace con el progreso
    /// del lote tras cada paso. Parar, final y fin borran (aunque el
    /// resultado no sea `ok`); crear la rama, reservar e integrar escriben;
    /// cualquier otro paso `ok` escribe solo si falta el fichero (reanudar
    /// tras parar) y sin mirarlo si no hace falta; un paso que no es `ok` no
    /// escribe.
    #[test]
    fn que_progreso_tras_cada_paso() {
        let nunca = || -> bool { unreachable!("no hace falta mirar el fichero") };
        use Resultado::{Error, Esperando, Ok as Hecho, Rechazada, SinCambios};
        for etapa in ["parar", "final", "fin"] {
            for r in [Hecho, Esperando, Error] {
                for reanudado in [false, true] {
                    assert_eq!(
                        que_progreso(etapa, r, reanudado, nunca),
                        QueProgreso::Borrar,
                        "{etapa}"
                    );
                }
            }
        }
        for etapa in ["crear-rama-lote", "reservar", "integrar"] {
            assert_eq!(
                que_progreso(etapa, Hecho, false, nunca),
                QueProgreso::Escribir,
                "{etapa}"
            );
            assert_eq!(
                que_progreso(etapa, Rechazada, false, nunca),
                QueProgreso::Nada,
                "{etapa}"
            );
        }
        // El paso `tarea` sigue en marcha (`ok`, `sin-cambios` o
        // `esperando`, IMP-1 de la ronda 2) y reescribe si falta el fichero;
        // tras `--reanudar` (C2 de TASK-087c), aunque exista y sin mirarlo.
        for r in [Hecho, SinCambios, Esperando] {
            assert_eq!(
                que_progreso("tarea", r, false, || false),
                QueProgreso::Escribir
            );
            assert_eq!(que_progreso("tarea", r, false, || true), QueProgreso::Nada);
            assert_eq!(que_progreso("tarea", r, true, nunca), QueProgreso::Escribir);
        }
        for reanudado in [false, true] {
            assert_eq!(
                que_progreso("tarea", Error, reanudado, nunca),
                QueProgreso::Nada
            );
        }
    }

    /// IMP-2 de la ronda 1 de TASK-088: las integradas son las del diario y
    /// la recien integrada (que el diario leido aun no tiene), sin repetir;
    /// un fallo al escribir o borrar deja `progreso=no-escrito` en la linea.
    #[test]
    fn integradas_y_no_escrito() {
        let mut d = Lanzar::nuevo(
            "noche",
            &"a".repeat(40),
            &[
                "TASK-001".to_owned(),
                "TASK-002".to_owned(),
                "TASK-003".to_owned(),
            ],
            0,
        )
        .diario;
        let mut e = Evento::nuevo(diario::INTEGRADA, 60).de("TASK-001");
        e.sha = Some("b".repeat(40));
        d.eventos.push(e);
        assert_eq!(integradas_con(Some(&d), None), ["TASK-001"]);
        assert_eq!(
            integradas_con(Some(&d), Some("TASK-002")),
            ["TASK-001", "TASK-002"]
        );
        assert_eq!(integradas_con(Some(&d), Some("TASK-001")), ["TASK-001"]);
        assert_eq!(integradas_con(None, Some("TASK-001")), ["TASK-001"]);
        assert!(integradas_con(None, None).is_empty());
        let i = linea(Resultado::Ok, "integrar", Accion::Continuar);
        assert_eq!(con_no_escrito(i.clone(), true), i);
        let mal = con_no_escrito(i, false);
        assert_eq!(
            mal.valor(crate::progreso::CLAVE),
            Some(crate::progreso::NO_ESCRITO)
        );
        assert_eq!(mal.resultado, Resultado::Ok);
    }

    /// C3 de TASK-087d: lo gastado suma las 3 fases de tokens de las tareas
    /// del diario (no la que no entro) y los minutos desde `lanzado`; la
    /// tipica es la mediana de las integradas (tokens y de `empezada` a
    /// `integrada`), y 0 sin integradas (D-d2).
    #[test]
    fn gasto_del_lote() {
        let t0 = 1_800_000_000;
        let tarea = |id: &str, tokens: [Option<u64>; 3]| {
            let mut t = Tarea::nueva(id, "x", "2026-12-01");
            [t.tokens_diseno, t.tokens_implementacion, t.tokens_revision] = tokens;
            (t, Cuerpo::default())
        };
        let tareas = [
            tarea("TASK-001", [Some(100), Some(1000), Some(200)]),
            tarea("TASK-002", [None, Some(500), None]),
            tarea("TASK-003", [None, None, None]),
            tarea("TASK-009", [Some(9999), Some(9999), Some(9999)]),
        ];
        let mut d = Lanzar::nuevo(
            "noche",
            &"a".repeat(40),
            &args(&["TASK-001", "TASK-002", "TASK-003"]),
            t0,
        )
        .diario;
        for (evento, id, s) in [
            (diario::EMPEZADA, "TASK-001", 60),
            (diario::INTEGRADA, "TASK-001", 180),
            (diario::EMPEZADA, "TASK-002", 200),
            (diario::INTEGRADA, "TASK-002", 440),
            (diario::EMPEZADA, "TASK-003", 450),
        ] {
            d.eventos.push(Evento::nuevo(evento, t0 + s).de(id));
        }
        let integradas = args(&["TASK-001", "TASK-002"]);
        let (gastado, tipica) = super::gasto_del_lote(&tareas, &d, &integradas, t0 + 600);
        assert_eq!(
            gastado,
            Gasto {
                tokens: 1800,
                minutos: 10
            }
        );
        // Mediana de 1300 y 500 tokens, y de 2 y 4 minutos.
        assert_eq!(
            tipica,
            Gasto {
                tokens: 900,
                minutos: 3
            }
        );
        let (gastado, tipica) = super::gasto_del_lote(&tareas, &d, &[], t0 + 600);
        assert_eq!(gastado.tokens, 1800);
        assert_eq!(tipica, Gasto::default());
    }

    /// C1 de TASK-087d: solo las cifras distintas de las vigentes se anotan,
    /// y el limite de la llamada ya cuenta con ellas.
    #[test]
    fn ampliar_presupuesto() {
        let p = |tokens, minutos| Presupuesto { tokens, minutos };
        let vigente = p(Some(1500), Some(60));
        assert_eq!(ampliar(vigente, p(None, None)), (vigente, None));
        assert_eq!(ampliar(vigente, p(Some(1500), None)), (vigente, None));
        assert_eq!(
            ampliar(vigente, p(Some(3000), Some(60))),
            (p(Some(3000), Some(60)), Some(p(Some(3000), None)))
        );
        assert_eq!(
            ampliar(p(None, None), p(None, Some(30))),
            (p(None, Some(30)), Some(p(None, Some(30))))
        );
    }

    /// C4 de TASK-087b: el progreso lista las apartadas del diario, con su
    /// motivo, junto a las de `fuera`, sin repetir.
    #[test]
    fn progreso_con_apartadas() {
        let mut d = Lanzar::nuevo(
            "noche",
            &"a".repeat(40),
            &["TASK-001".to_owned(), "TASK-002".to_owned()],
            0,
        )
        .diario;
        for (id, m) in [
            ("TASK-001", "tope-con-bloqueantes"),
            ("TASK-002", "depende-de-apartada"),
            ("TASK-002", "depende-de-apartada"),
        ] {
            let mut e = Evento::nuevo(diario::APARTADA, 60).de(id);
            e.motivo = Some(m.to_owned());
            d.eventos.push(e);
        }
        let fuera = [("TASK-009".to_owned(), "plan-sin-firmar")];
        let v = fuera_con_apartadas(&fuera, Some(&d));
        let v: Vec<(&str, &str)> = v.iter().map(|(i, m)| (i.as_str(), *m)).collect();
        assert_eq!(
            v,
            [
                ("TASK-009", "plan-sin-firmar"),
                ("TASK-001", "tope-con-bloqueantes"),
                ("TASK-002", "depende-de-apartada"),
            ]
        );
        assert_eq!(fuera_con_apartadas(&fuera, None).len(), 1);
    }
}
