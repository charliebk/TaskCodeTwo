//! `tc2 plan` y `tc2 plan guardar` (F4-1, RR-02): la fase de diseno con
//! brainstorm de roles y unificador, proporcional al carril.
//!
//! - `plan [--json] TASK-NNN [--carril <c>]`: `fetch` (exige red), quien lo
//!   lanza (identidad), la configuracion de la base (`modo_flujo` y
//!   `politica_carriles`; sin base o sin configuracion, el suelo) y la
//!   operacion [`Planificar`] por el punto unico de escritura
//!   ([`crate::estado::transaccion`], con el `ROADMAP.md` del mismo commit).
//!   Publica en la carpeta fija de la tarea, `TASK-NNN/planificacion/`: las
//!   peticiones de la ronda en `brainstorm/` y el esqueleto de
//!   `plan-final.md` si no existe; la tarea queda `en-diseno` con el carril
//!   y el modo congelados. Linea: `plan ok id= commit= ... carril= modo=
//!   ronda= roles= forma=redaccion|unificador peticiones= dominios=
//!   modelo-diseno= modelo-implementacion= avisos=` (F4-6: la seleccion de
//!   diseno e implementacion, anotada en `roles.diseno` y
//!   `roles.implementacion`). El CLI no llama
//!   a ningun modelo (como la 0.16): quien orquesta lanza los agentes.
//! - `plan guardar [--json] TASK-NNN <destino> <fichero>`: publica un
//!   fichero (de fuera del repo) como `plan-final.md` o como la salida de un
//!   rol ([`guardar`]). Destino y fichero se comprueban antes de leer el
//!   estado (`uso`).
//!
//! - `approve [--json] TASK-NNN` (F4-2, RR-04): solo una persona (con
//!   terminal y token verificado: [`crate::identidad::resolver`]); con el
//!   agente o sin identidad, `rechazada motivo=identidad rol=persona` antes
//!   de leer nada. Luego `fetch`, la configuracion y la operacion
//!   [`Aprobar`], cuyo commit va firmado con la clave de la persona y con el
//!   trailer `Plan-Blob`; si la firma falla, `rechazada motivo=firma` sin
//!   publicar nada. `--decidido-por` no existe (F1-10 decision 6): `uso`.
//! - `approve [--json] TASK-NNN --pedir-cambios <fichero>`: publica
//!   `brainstorm/cambios-pedidos-<n>.md` en la ronda mayor y la cierra
//!   ([`PedirCambios`], D1a); la puede lanzar tambien el agente.
//! - `approve [--json] --hito <n>` (F4-3): como `approve` (persona primero,
//!   `fetch`, configuracion), con [`aprobar::AprobarHito`]: los planes de
//!   las tareas abiertas del sprint `n` (`4` o `H4`) en un unico commit
//!   firmado, todo o nada. Linea: `approve ok hito= commit= ...
//!   aprobadas=`; si alguna no esta lista, `rechazada motivo=no-listas
//!   tareas=ID:motivo,...`; tambien `hito-vacio` y `demasiadas max=20`. Con
//!   un ID, con `--pedir-cambios` o con un hito que no es un numero, `uso`.
//!
//! Lanzadas desde un worktree de tarea escriben el estado en el principal
//! (lo localiza la transaccion). El entorno es el de `start`
//! ([`crate::toma::Entorno`]).

pub mod aprobar;
pub mod guardar;
pub mod heuristica;
pub mod operacion;
pub mod plantillas;
pub mod roles;

use std::path::Path;

use crate::carril::Carril;
use crate::config::Config;
use crate::contrato::{Informe, Resultado, Valor};
use crate::estado::{como_orden, con_dueno};
use crate::git::{self, Git};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::plan as txt;
use crate::identidad::{self, Quien};
use crate::lectura::{MAX_BYTES, TextosDeFichero, fichero_o_uso};
use crate::plataforma::errores::sanear;
use crate::toma::Entorno;

pub use aprobar::{Aprobar, AprobarHito, PedirCambios};
pub use guardar::{Guardar, destino_valido};
pub use operacion::{Forma, Planificar, Resumen};

/// Nombre de la orden y de la operacion de `plan` (y de su fila).
pub const NOMBRE: &str = "plan";

/// Subcomando que publica un fichero en la planificacion.
pub const GUARDAR: &str = "guardar";

fn uso(motivo: &str) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(&txt::USO_PLAN)
}

/// `plan ...` o `plan guardar ...` (sin `--json`, que quita `lib.rs`). Nada
/// se lee ni se escribe antes de comprobar los argumentos.
/// Los avisos de `plan guardar` (TASK-256) van a `avisos`, para stderr.
pub fn orden(args: &[String], e: &Entorno<'_>, avisos: &mut Vec<Mensaje>) -> Informe {
    match args.split_first() {
        Some((g, resto)) if g == GUARDAR => orden_guardar(resto, e, avisos),
        _ => orden_plan(args, e),
    }
}

fn orden_plan(args: &[String], e: &Entorno<'_>) -> Informe {
    let (id, resto) = match crate::tarea::id_primero(args) {
        Ok(par) => par,
        Err(motivo) => return uso(motivo),
    };
    let mut carril = None;
    let mut it = resto.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--carril" if carril.is_none() => match it.next().and_then(|c| Carril::desde(c)) {
                Some(c) => carril = Some(c),
                None => return uso("carril-invalido"),
            },
            _ => return uso("argumentos-de-mas"),
        }
    }
    plan_en(e, id, carril)
}

fn orden_guardar(args: &[String], e: &Entorno<'_>, avisos: &mut Vec<Mensaje>) -> Informe {
    let (id, destino, fichero) = match crate::tarea::id_primero(args) {
        Err(motivo) => return uso(motivo),
        Ok((_, [])) => return uso("sin-destino"),
        Ok((_, [_])) => return uso("sin-fichero"),
        Ok((id, [d, f])) => (id, d, f),
        Ok(_) => return uso("argumentos-de-mas"),
    };
    if destino_valido(destino).is_none() {
        let nombres: Vec<&str> = roles::todos().map(|r| r.id).collect();
        return Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", "destino-invalido")
            .diagnostico(
                Mensaje::nuevo(&txt::DESTINO_INVALIDO)
                    .con("destino", sanear(destino))
                    .con("roles", nombres.join(", ")),
            );
    }
    let contenido = match fichero_o_uso(NOMBRE, &e.dir.join(fichero), MAX_BYTES, &TEXTOS, grande) {
        Ok(c) => c,
        Err(i) => return i,
    };
    guardar_con_avisos(e, id, destino, &contenido, avisos)
}

/// Textos de la lectura del fichero a publicar
/// ([`crate::lectura::fichero_o_uso`]: UTF-8, no vacio y de
/// [`crate::lectura::MAX_BYTES`] como mucho; un fallo es `uso`, como el
/// fichero de `import`).
pub(crate) const TEXTOS: TextosDeFichero = TextosDeFichero {
    no_se_lee: &txt::NO_SE_LEE,
    no_utf8: &txt::NO_UTF8,
    vacio: &txt::VACIO,
};

/// El fichero a publicar que pasa de [`crate::lectura::MAX_BYTES`]:
/// `motivo=grande`, con el tope y la ruta saneada en el diagnostico.
pub(crate) fn grande(ruta: String) -> Informe {
    grande_de(NOMBRE, ruta)
}

/// [`grande`] a nombre de la orden `op` (`tc2 resultado`, TASK-184).
pub(crate) fn grande_de(op: &str, ruta: String) -> Informe {
    Informe::nuevo(op, Resultado::Uso)
        .con("motivo", "grande")
        .diagnostico(
            Mensaje::nuevo(&txt::GRANDE)
                .con("max", MAX_BYTES.to_string())
                .con("ruta", ruta),
        )
}

/// `plan` de la tarea `id` con el carril pedido en el repo de `e`.
pub fn plan_en(e: &Entorno<'_>, id: &str, carril: Option<Carril>) -> Informe {
    let i = match paso_plan(e, id, carril) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, NOMBRE, "id", id)
}

fn uso_approve(motivo: &str) -> Informe {
    Informe::nuevo(aprobar::NOMBRE, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(&txt::USO_APPROVE)
}

/// `approve TASK-NNN [--pedir-cambios <fichero>]` (sin `--json`, que quita
/// `lib.rs`). Nada se lee ni se escribe antes de comprobar los argumentos.
pub fn orden_approve(args: &[String], e: &Entorno<'_>) -> Informe {
    let Some((id, resto)) = args.split_first() else {
        return uso_approve("sin-id");
    };
    if id == HITO {
        return orden_approve_hito(resto, e);
    }
    if !crate::tarea::id_valido(id) {
        return uso_approve("id-invalido");
    }
    let mut fichero = None;
    let mut it = resto.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            // F1-10 decision 6: la parada `approve` firmado es fija.
            x if es_decidido_por(x) => return decidido_por(),
            // Un hito o una tarea, no las dos cosas.
            x if x == HITO || x.starts_with("--hito=") => return uso_approve("hito-con-id"),
            PEDIR_CAMBIOS if fichero.is_none() => match it.next() {
                Some(f) => fichero = Some(f),
                None => return uso_approve("sin-fichero"),
            },
            _ => return uso_approve("argumentos-de-mas"),
        }
    }
    match fichero {
        None => aprobar_en(e, id),
        Some(f) => match leer_cambios(e, f) {
            Ok(c) => pedir_cambios_en(e, id, &c),
            Err(i) => i,
        },
    }
}

/// El fichero de `--pedir-cambios` (`fichero` relativo al repo de `e`), con
/// los textos y el tope de `plan guardar`; su `uso` a nombre de `approve`.
fn leer_cambios(e: &Entorno<'_>, fichero: &str) -> Result<String, Informe> {
    fichero_o_uso(NOMBRE, &e.dir.join(fichero), MAX_BYTES, &TEXTOS, grande)
        .map_err(|i| i.renombrado(aprobar::NOMBRE))
}

/// Opcion de `approve` que aprueba un hito entero (F4-3).
const HITO: &str = "--hito";

/// Opcion de `approve` que pide cambios del plan con un fichero (D1a).
pub const PEDIR_CAMBIOS: &str = "--pedir-cambios";

fn es_decidido_por(a: &str) -> bool {
    a == "--decidido-por" || a.starts_with("--decidido-por=")
}

fn decidido_por() -> Informe {
    Informe::nuevo(aprobar::NOMBRE, Resultado::Uso)
        .con("motivo", "decidido-por")
        .diagnostico(&txt::DECIDIDO_POR)
}

/// El numero de hito de `--hito`: `4` o `H4` (como lo escribe el
/// roadmap).
fn numero_de_hito(a: &str) -> Option<u32> {
    let cifras = a.strip_prefix(['H', 'h']).unwrap_or(a);
    if cifras.is_empty() || !cifras.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    cifras.parse().ok()
}

/// `approve --hito <n>`: sin ID ni `--pedir-cambios` (`uso`).
fn orden_approve_hito(args: &[String], e: &Entorno<'_>) -> Informe {
    let Some((n, resto)) = args.split_first() else {
        return uso_approve("sin-hito");
    };
    let Some(hito) = numero_de_hito(n) else {
        return uso_approve("hito-invalido");
    };
    match resto.first().map(String::as_str) {
        None => aprobar_hito_en(e, hito),
        Some(x) if es_decidido_por(x) => decidido_por(),
        Some(x) if crate::tarea::id_valido(x) => uso_approve("hito-con-id"),
        Some(PEDIR_CAMBIOS) => uso_approve("hito-con-pedir-cambios"),
        Some(_) => uso_approve("argumentos-de-mas"),
    }
}

/// `approve --hito <hito>` en el repo de `e` (F4-3): la linea lleva
/// `hito=` primero, `aprobadas=` con el lote y, si alguna tarea no esta
/// lista, `tareas=ID:motivo,...`.
pub fn aprobar_hito_en(e: &Entorno<'_>, hito: u32) -> Informe {
    let i = match paso_aprobar_hito(e, hito) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, aprobar::NOMBRE, "hito", &hito.to_string())
}

fn paso_aprobar_hito(e: &Entorno<'_>, hito: u32) -> Result<Informe, Informe> {
    let (op, config) = persona_y_config(e, |q| aprobar::AprobarHito::nueva(hito, q, e.ahora))?;
    let op = op.con_config(&config);
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
    match t.resultado {
        Resultado::Ok => Ok(t.con_lista("aprobadas", op.aprobadas())),
        Resultado::SinCambios => Ok(t),
        Resultado::Rechazada => {
            let t = match t.valor("motivo") {
                Some("no-listas") => t.con_lista(
                    "tareas",
                    op.fallos()
                        .into_iter()
                        .map(|(id, m)| format!("{id}:{m}"))
                        .collect(),
                ),
                Some("demasiadas") => t.con("max", aprobar::MAX_HITO.to_string()),
                _ => t,
            };
            Err(t)
        }
        _ => Err(t),
    }
}

/// `approve` de la tarea `id` en el repo de `e`.
pub fn aprobar_en(e: &Entorno<'_>, id: &str) -> Informe {
    let i = match paso_aprobar(e, id) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, aprobar::NOMBRE, "id", id)
}

/// `approve --pedir-cambios` de `contenido` en la tarea `id` del repo de
/// `e`.
pub fn pedir_cambios_en(e: &Entorno<'_>, id: &str, contenido: &str) -> Informe {
    let i = match paso_pedir_cambios(e, id, contenido, None) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, aprobar::NOMBRE, "id", id)
}

/// El arranque comun de `approve` y `approve --hito`: lo primero, quien (el
/// agente, o sin identidad, no llega a leer ni a escribir nada:
/// `rechazada motivo=identidad rol=persona`); con la operacion que da
/// `nueva` para esa persona, `fetch` y la configuracion de la base.
fn persona_y_config<O>(
    e: &Entorno<'_>,
    nueva: impl FnOnce(&Quien) -> Option<O>,
) -> Result<(O, Config), Informe> {
    let quien = identidad::exigir_persona(aprobar::NOMBRE, &txt::APROBAR_SIN_PERSONA, (e.quien)())?;
    let Some(op) = nueva(&quien) else {
        return Err(identidad::sin_persona(
            aprobar::NOMBRE,
            &txt::APROBAR_SIN_PERSONA,
            None,
        ));
    };
    git::traer(e.git, e.dir, NOMBRE)?;
    Ok((op, config_de_base(e.git, e.dir)?))
}

/// Opcion de `approve --confirmar so` con la version que vio la persona de
/// cada tarea (TASK-246): `--vistas TASK-001=<version>,TASK-002=<version>`.
/// Obligatoria con mas de un ID; con uno, opcional.
pub const VISTAS: &str = "--vistas";

/// Una tarea de un lote confirmado: su ID y la version que vio la persona
/// (`None` sin `--vistas`, solo con una tarea).
pub type TareaVista = (String, Option<String>);

fn uso_lote(motivo: &str, m: Mensaje) -> Informe {
    Informe::nuevo(aprobar::NOMBRE, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(m)
}

fn vistas_invalidas() -> Informe {
    uso_lote(
        "vistas-invalidas",
        Mensaje::nuevo(&crate::i18n::catalogo::presencia::LOTE_VISTAS),
    )
}

/// Pares `(id, version)` de `--vistas`.
type Vistas = Vec<(String, String)>;

/// Separa `--vistas <lista>` de `args`: el resto y los pares `(id,
/// version)`. Repetida, sin valor, con `=` pegado o con un par que no es
/// `TASK-NNN=<version>` ([`crate::presencia::version_valida`]):
/// `uso motivo=vistas-invalidas`.
fn sacar_vistas(args: &[String]) -> Result<(Vec<String>, Option<Vistas>), Informe> {
    let (resto, valor) = sacar_valor(args, VISTAS).ok_or_else(vistas_invalidas)?;
    let Some(valor) = valor else {
        return Ok((resto, None));
    };
    let mut vistas = Vec::new();
    for par in valor.split(',') {
        match par.split_once('=') {
            Some((id, v)) if crate::tarea::id_valido(id) && crate::presencia::version_valida(v) => {
                vistas.push((id.to_owned(), v.to_owned()));
            }
            _ => return Err(vistas_invalidas()),
        }
    }
    Ok((resto, Some(vistas)))
}

/// Separa `<opcion> <valor>` de `args`: el resto y el valor (`None` si no
/// esta). Repetida, sin valor o con `=` pegado: `None` entero, que cada
/// opcion convierte en su `uso`. Lo comparten `--vistas` y `--origen`.
fn sacar_valor(args: &[String], opcion: &str) -> Option<(Vec<String>, Option<String>)> {
    let posiciones: Vec<usize> = args
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == opcion || a.starts_with(&format!("{opcion}=")))
        .map(|(i, _)| i)
        .collect();
    let p = match posiciones.as_slice() {
        [] => return Some((args.to_vec(), None)),
        [p] if args[*p] == opcion => *p,
        _ => return None,
    };
    let valor = args.get(p + 1)?.clone();
    let resto = args
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != p && *i != p + 1)
        .map(|(_, a)| a.clone())
        .collect();
    Some((resto, Some(valor)))
}

/// `--origen panel` (TASK-259): lo pasa el panel al lanzar el lote. Sin
/// ella, `cli`. Otro valor, repetida o sin valor: `uso
/// motivo=origen-invalido`. Declarativo, no prueba nada (D3).
pub const ORIGEN: &str = "--origen";

/// Separa `--origen <valor>` de `args`: el resto y el origen del lote.
fn sacar_origen(args: &[String]) -> Result<(Vec<String>, aprobar::OrigenLote), Informe> {
    let invalido = || {
        uso_lote(
            "origen-invalido",
            Mensaje::nuevo(&crate::i18n::catalogo::presencia::LOTE_ORIGEN),
        )
    };
    let (resto, valor) = sacar_valor(args, ORIGEN).ok_or_else(invalido)?;
    let origen = match valor.as_deref() {
        None => aprobar::OrigenLote::Cli,
        Some(v) => aprobar::OrigenLote::desde(v)
            .filter(|o| *o == aprobar::OrigenLote::Panel)
            .ok_or_else(invalido)?,
    };
    Ok((resto, origen))
}

/// Las tareas del lote con su version vista: sin `--vistas`, solo una
/// (`uso motivo=sin-vistas` con mas); con ella, una vista por ID, ni mas ni
/// menos (`uso motivo=vistas-invalidas`).
fn con_vistas(ids: &[String], vistas: Option<Vistas>) -> Result<Vec<TareaVista>, Informe> {
    let Some(vistas) = vistas else {
        return match ids {
            [id] => Ok(vec![(id.clone(), None)]),
            _ => Err(uso_lote(
                "sin-vistas",
                Mensaje::nuevo(&crate::i18n::catalogo::presencia::LOTE_VISTAS),
            )),
        };
    };
    if vistas.len() != ids.len() {
        return Err(vistas_invalidas());
    }
    ids.iter()
        .map(|id| {
            let mut de = vistas.iter().filter(|(v, _)| v == id);
            match (de.next(), de.next()) {
                (Some((_, v)), None) => Ok((id.clone(), Some(v.clone()))),
                _ => Err(vistas_invalidas()),
            }
        })
        .collect()
}

/// `approve TASK-NNN... --confirmar so [--vistas ...]` (TASK-245; lote de
/// TASK-246): uno o varios IDs y nada mas (`--hito` no va por aqui: `uso
/// motivo=confirmar-solo-tarea`); el resto, [`aprobar_lote_confirmado`].
/// Una linea de contrato por tarea y, con mas de una, la de cierre del lote.
/// `approve TASK-NNN --pedir-cambios <fichero> --confirmar so` (TASK-291),
/// sin `--vistas` ni `--origen` (`uso motivo=argumentos-de-mas`):
/// [`pedir_cambios_confirmado`], con su unica linea.
pub fn orden_approve_confirmado(
    args: &[String],
    e: &Entorno<'_>,
    c: &crate::presencia::Confirmacion<'_>,
) -> Vec<Informe> {
    let solo_tarea = || {
        vec![crate::presencia::uso(
            aprobar::NOMBRE,
            "confirmar-solo-tarea",
        )]
    };
    let (args, vistas, origen) = match sacar_origen(args)
        .and_then(|(args, origen)| sacar_vistas(&args).map(|(a, v)| (a, v, origen)))
    {
        Ok(x) => x,
        Err(i) => return vec![i],
    };
    match args.as_slice() {
        [] => vec![uso_approve("sin-id")],
        ids if ids.iter().all(|id| crate::tarea::id_valido(id)) => match con_vistas(ids, vistas) {
            Ok(t) => aprobar_lote_confirmado(e, &t, origen, c),
            Err(i) => vec![i],
        },
        [id, x, f] if x == PEDIR_CAMBIOS && id != HITO => {
            if !crate::tarea::id_valido(id) {
                vec![uso_approve("id-invalido")]
            } else if vistas.is_some() || origen != aprobar::OrigenLote::Cli {
                vec![uso_approve("argumentos-de-mas")]
            } else {
                vec![pedir_cambios_confirmado(e, id, f, c)]
            }
        }
        [id] if id == HITO => solo_tarea(),
        [_] => vec![uso_approve("id-invalido")],
        [_, x, ..] if x == HITO || x.starts_with("--hito=") => solo_tarea(),
        [_, x] if x == PEDIR_CAMBIOS => vec![uso_approve("sin-fichero")],
        [_, x, ..] if es_decidido_por(x) => vec![decidido_por()],
        [h, ..] if h == HITO => solo_tarea(),
        _ => vec![uso_approve("argumentos-de-mas")],
    }
}

/// `approve` de `id` por el camino confirmado (TASK-245): un lote de una
/// tarea ([`aprobar_lote_confirmado`]), con su unica linea.
pub fn aprobar_confirmado(
    e: &Entorno<'_>,
    id: &str,
    c: &crate::presencia::Confirmacion<'_>,
) -> Informe {
    aprobar_lote_confirmado(e, &[(id.to_owned(), None)], aprobar::OrigenLote::Cli, c)
        .pop()
        .unwrap_or_else(|| Informe::nuevo(aprobar::NOMBRE, Resultado::Error))
}

/// El lote de `approve` por el camino confirmado (TASK-245; lote de
/// TASK-246, criterios 2 y 3). Antes de pedir ningun gesto y sin escribir
/// nada: tope ([`crate::presencia::MAX_LOTE`]) e IDs sin repetir (`uso`);
/// despues, lo comun del camino confirmado
/// ([`crate::presencia::previo_confirmado`], TASK-265): el cerrojo de la
/// confirmacion del usuario (TASK-266, que se tiene hasta el final), la
/// version del plan de cada una ([`crate::presencia::version_del_plan`])
/// antes y despues de traer el remoto, en un lote que cada tarea siga
/// esperando `approve` tras traerlo (`no-pendiente`), y cada version de
/// ahora igual a la vista (la de `--vistas` o, sin ella, la que tenia el
/// clon): si no, `version-cambiada` y se rechaza el lote entero sin gesto.
/// Despues, un solo desafio con la lista `(id, version)` y quien es tras el
/// gesto ([`crate::presencia::quien_confirmado`], solo la persona). Por ultimo, el
/// `approve` de siempre de cada tarea en orden, un commit cada una, que solo
/// sella la version confirmada ([`Aprobar::con_version`]); en el primer
/// fallo se para y el resto sale `motivo=no-tocada`. Una tarea da su linea
/// de hoy; un lote, una por tarea y la de cierre `lote=N hechas=k`. Cada
/// commit, tambien el de un lote de 1, lleva dentro de lo firmado los
/// trailers `Origen: <origen>` y `Lote: <nonce del desafio> <k>/<N>`
/// ([`aprobar::MarcaLote`], TASK-259).
pub fn aprobar_lote_confirmado(
    e: &Entorno<'_>,
    tareas: &[TareaVista],
    origen: aprobar::OrigenLote,
    c: &crate::presencia::Confirmacion<'_>,
) -> Vec<Informe> {
    use crate::presencia as p;
    let op = aprobar::NOMBRE;
    let ids: Vec<&str> = tareas.iter().map(|(id, _)| id.as_str()).collect();
    if let Err(i) = validar_lote(&ids) {
        return vec![i];
    }
    let lote = ids.len() > 1;
    // Las versiones de los planes; tras traer el remoto (`tras`), en un
    // lote, ademas, que cada tarea siga esperando `approve`.
    let leer = |tras: bool| -> Result<Vec<Result<String, Informe>>, Informe> {
        let vista = crate::estado::leer(e.git, e.dir)?;
        Ok(ids
            .iter()
            .map(|id| {
                if lote && tras {
                    pendiente(&vista, id)?;
                }
                p::version_del_plan(&vista, id, op)
            })
            .collect())
    };
    let traer = || git::traer(e.git, e.dir, op).map(|_| ());
    let vistas: Vec<Option<String>> = tareas.iter().map(|(_, v)| v.clone()).collect();
    let previo = p::previo_confirmado(
        c,
        (op, p::Verbo::Approve, &ids),
        &txt::APROBAR_SIN_PERSONA,
        &leer,
        &traer,
        &vistas,
    );
    let p::Previo {
        cerrojo,
        quien,
        versiones,
        nonce,
    } = match previo {
        Ok(x) => x,
        Err((culpable, i)) => return rechazo_del_lote(&ids, culpable.as_deref(), i),
    };
    let confirmado = move || Ok(quien.clone());
    let e = Entorno {
        quien: &confirmado,
        ..*e
    };
    let mut lineas = Vec::new();
    let mut parada: Option<Informe> = None;
    let mut hechas = 0;
    for (k, (id, version)) in versiones.iter().enumerate() {
        if parada.is_some() {
            lineas.push(no_tocada(id));
            continue;
        }
        let marca = aprobar::MarcaLote {
            id: nonce.clone(),
            k: k + 1,
            n: versiones.len(),
            origen,
        };
        match paso_aprobar_version(&e, id, Some(version), Some(&marca)) {
            Ok(i) => {
                hechas += 1;
                lineas.push(como_orden(i, op, "id", id));
            }
            Err(i) => {
                let i = como_orden(i, op, "id", id);
                parada = Some(i.clone());
                lineas.push(i);
            }
        }
    }
    drop(cerrojo);
    if lote {
        lineas.push(cierre(ids.len(), hechas, parada.as_ref(), false));
    }
    lineas
}

/// Tope y repetidos de un lote (`uso`).
fn validar_lote(ids: &[&str]) -> Result<(), Informe> {
    use crate::i18n::catalogo::presencia as tp;
    let max = crate::presencia::MAX_LOTE;
    if ids.len() > max {
        return Err(uso_lote(
            "demasiadas",
            Mensaje::nuevo(&tp::LOTE_DEMASIADAS).con("max", max.to_string()),
        )
        .con("max", max.to_string()));
    }
    let mut vistos = std::collections::BTreeSet::new();
    if !ids.iter().all(|id| vistos.insert(*id)) {
        return Err(uso_lote("repetidas", Mensaje::nuevo(&tp::LOTE_REPETIDAS)));
    }
    Ok(())
}

/// Si `id` sigue esperando `approve` en `vista`: en diseno y sin aprobar.
/// Si no, `rechazada motivo=no-pendiente` (el lote entero, antes del gesto).
fn pendiente(vista: &dyn crate::estado::Estado, id: &str) -> Result<(), Informe> {
    let (t, _) = crate::estado::tarea_de(vista, id).map_err(|f| f.informe(aprobar::NOMBRE))?;
    if t.plan_aprobado || t.estado != crate::tarea::EN_DISENO {
        return Err(Informe::nuevo(aprobar::NOMBRE, Resultado::Rechazada)
            .con("motivo", "no-pendiente")
            .diagnostico(
                Mensaje::nuevo(&crate::i18n::catalogo::presencia::LOTE_NO_PENDIENTE).con("id", id),
            ));
    }
    Ok(())
}

/// La linea de una tarea del lote que no se toco porque el lote se paro.
fn no_tocada(id: &str) -> Informe {
    Informe::nuevo(aprobar::NOMBRE, Resultado::Rechazada)
        .con("id", id)
        .con("motivo", "no-tocada")
        .diagnostico(
            Mensaje::nuevo(&crate::i18n::catalogo::presencia::LOTE_NO_TOCADA).con("id", id),
        )
}

/// La linea de cierre de un lote de `n`: `approve <resultado> lote=n
/// hechas=k` y, si se paro, el `motivo` de la parada. El diagnostico es el
/// de la parada si no es de ninguna tarea (`propio`: p. ej. el gesto
/// denegado), o el resumen del lote.
fn cierre(n: usize, hechas: usize, parada: Option<&Informe>, propio: bool) -> Informe {
    let mut i = Informe::nuevo(
        aprobar::NOMBRE,
        parada.map_or(Resultado::Ok, |p| p.resultado),
    )
    .con("lote", n.to_string())
    .con("hechas", hechas.to_string());
    if let Some(p) = parada {
        if let Some(m) = p.valor("motivo") {
            i = i.con("motivo", m);
        }
        i.diagnostico = match (&p.diagnostico, propio) {
            (Some(d), true) => Some(d.clone()),
            _ => Some(
                Mensaje::nuevo(&crate::i18n::catalogo::presencia::LOTE_PARADO)
                    .con("hechas", hechas.to_string())
                    .con("de", n.to_string()),
            ),
        };
    }
    i
}

/// El rechazo antes del gesto: de una tarea, su linea de hoy; de un lote,
/// la de la tarea `culpable` (si la hay) con su motivo, las demas
/// `no-tocada` y el cierre con `hechas=0`.
fn rechazo_del_lote(ids: &[&str], culpable: Option<&str>, i: Informe) -> Vec<Informe> {
    let op = aprobar::NOMBRE;
    if let [id] = ids {
        return vec![como_orden(i, op, "id", id)];
    }
    let mut lineas: Vec<Informe> = ids
        .iter()
        .map(|id| {
            if culpable == Some(*id) {
                como_orden(i.clone(), op, "id", id)
            } else {
                no_tocada(id)
            }
        })
        .collect();
    lineas.push(cierre(ids.len(), 0, Some(&i), culpable.is_none()));
    lineas
}

fn paso_aprobar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
    paso_aprobar_version(e, id, None, None)
}

/// [`paso_aprobar`]; con `version`, solo si el plan es esa version; con
/// `marca`, el commit lleva los trailers del lote (TASK-259).
fn paso_aprobar_version(
    e: &Entorno<'_>,
    id: &str,
    version: Option<&str>,
    marca: Option<&aprobar::MarcaLote>,
) -> Result<Informe, Informe> {
    let (op, config) = persona_y_config(e, |q| {
        let a = Aprobar::nueva(id, q, e.ahora)?;
        let a = match version {
            Some(v) => a.con_version(v),
            None => a,
        };
        Some(match marca {
            Some(m) => a.con_lote(m.clone()),
            None => a,
        })
    })?;
    let op = op.con_config(&config);
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios => Ok(con_seleccion(t, op.roles())),
        _ => Err(con_dueno(t, op.dueno.login())),
    }
}

/// La seleccion que firma la persona (F4-6; F1-15 decision 3): dominios
/// con su senal (`ninguno` tambien), roles de diseno y modelos, leidos de
/// `roles.diseno` y `roles.implementacion` sin recalcular. Una tarea sin la
/// seleccion de F4-6 (planificada antes) no la muestra.
fn con_seleccion(i: Informe, roles: Option<crate::tarea::Roles>) -> Informe {
    let Some(r) = roles.filter(|r| !r.diseno.reglas.is_empty()) else {
        return i;
    };
    let n = r
        .diseno
        .agentes
        .iter()
        .filter(|a| !a.ends_with(roles::UNIFICADOR))
        .count();
    let senales: Vec<String> = r.diseno.senales.clone();
    i.con("dominios", lista_o_ninguno(&senales))
        .con("roles", n.to_string())
        .con("modelo-diseno", r.diseno.modelo.as_deref().unwrap_or("-"))
        .con(
            "modelo-implementacion",
            r.implementacion.modelo.as_deref().unwrap_or("-"),
        )
}

/// `approve TASK-NNN --pedir-cambios <fichero> --confirmar so` (TASK-291):
/// el fichero antes de nada (`uso`); despues, lo comun del camino
/// confirmado sobre la tarea ([`crate::ciclo::previo_de_tarea`]) con el
/// verbo `pedir-cambios` y la version de la tarea con
/// [`aprobar::pedido_cambios`] (el plan de ahora y el contenido), antes y
/// despues de traer el remoto (si cambio, `version-cambiada` sin gesto); el
/// gesto y quien es (solo la persona). Despues, el `--pedir-cambios` de
/// siempre con esa persona y esa version, que la operacion vuelve a
/// comprobar al escribir. La linea es de `approve`.
pub fn pedir_cambios_confirmado(
    e: &Entorno<'_>,
    id: &str,
    fichero: &str,
    c: &crate::presencia::Confirmacion<'_>,
) -> Informe {
    let r = leer_cambios(e, fichero).and_then(|contenido| {
        let op = aprobar::NOMBRE;
        let previo = crate::ciclo::previo_de_tarea(
            e,
            (op, crate::presencia::Verbo::PedirCambios, id),
            &txt::PEDIR_CAMBIOS_SIN_PERSONA,
            c,
            &|vista, _| {
                let plan = vista
                    .leer(&plantillas::ruta_plan_final(id))
                    .map_err(|f| f.informe(op))?;
                Ok(aprobar::pedido_cambios(plan.as_deref(), &contenido))
            },
        )?;
        let version = crate::ciclo::version_de(&previo, op)?;
        let quien = previo.quien.clone();
        let confirmado = move || Ok(quien.clone());
        let e = Entorno {
            quien: &confirmado,
            ..*e
        };
        paso_pedir_cambios(&e, id, &contenido, Some(&version))
    });
    let i = match r {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, aprobar::NOMBRE, "id", id)
}

fn paso_pedir_cambios(
    e: &Entorno<'_>,
    id: &str,
    contenido: &str,
    version: Option<&str>,
) -> Result<Informe, Informe> {
    let quien = (e.quien)()?;
    git::traer(e.git, e.dir, NOMBRE)?;
    let op = PedirCambios::nueva(id, &quien, contenido).con_version(version);
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios => {
            let n = op.ronda().unwrap_or_default();
            Ok(
                t.con("cambios-pedidos", plantillas::nombre_cambios_pedidos(n))
                    .con("ronda", n.to_string()),
            )
        }
        _ => Err(con_dueno(t, op.dueno.login())),
    }
}

/// `plan guardar` de `contenido` en `destino` (ya validado) de la tarea
/// `id` en el repo de `e`.
pub fn guardar_en(e: &Entorno<'_>, id: &str, destino: &str, contenido: &str) -> Informe {
    guardar_con_avisos(e, id, destino, contenido, &mut Vec::new())
}

/// Como [`guardar_en`], con los textos de los avisos en `avisos` (para
/// stderr); sus codigos van en la clave `avisos` de la linea.
pub fn guardar_con_avisos(
    e: &Entorno<'_>,
    id: &str,
    destino: &str,
    contenido: &str,
    avisos: &mut Vec<Mensaje>,
) -> Informe {
    let i = match paso_guardar(e, id, destino, contenido) {
        Ok(i) => {
            let (codigos, textos): (Vec<String>, Vec<Mensaje>) =
                avisos_del_plan(id, destino, contenido).into_iter().unzip();
            avisos.extend(textos);
            if codigos.is_empty() {
                i
            } else {
                i.con_lista("avisos", codigos)
            }
        }
        Err(i) => i,
    };
    let mut i = como_orden(i, NOMBRE, "id", id);
    i.claves
        .insert(1, ("destino".to_owned(), Valor::Texto(destino.to_owned())));
    i
}

/// Los avisos de publicar `contenido` en `destino` (TASK-256), con su
/// codigo: solo de `plan-final.md`, y despues de publicarlo (o de que ya
/// estuviera igual). Sin [`plantillas::REUTILIZACION`] rellena, el aviso del
/// rechazo de `approve` ([`aprobar::reutilizacion_rellena`], la misma regla).
/// Si el plan cita entre comillas invertidas rutas de `.github/workflows` y
/// la App del agente no tiene el permiso `workflows`, que la rama la sube la
/// persona: es condicional (tc2 no sabe con que credencial empujara el
/// agente) y la defensa exacta es el diagnostico del push.
fn avisos_del_plan(id: &str, destino: &str, contenido: &str) -> Vec<(String, Mensaje)> {
    let mut v = Vec::new();
    if destino != plantillas::PLAN_FINAL {
        return v;
    }
    if !aprobar::reutilizacion_rellena(contenido) {
        v.push((
            "plan-sin-reutilizacion-4d".to_owned(),
            Mensaje::nuevo(&txt::PLAN_SIN_REUTILIZACION)
                .con("id", id)
                .con_mensaje("despues", &txt::DESPUES_DE_GUARDAR),
        ));
    }
    let sin_permiso = crate::plataforma::app_github::permisos(crate::plataforma::Rol::Agente)
        .is_some_and(|p| !p.iter().any(|(nombre, _)| *nombre == "workflows"));
    let rutas: Vec<String> = crate::regla4d::alcance::rutas_del_plan(contenido)
        .into_iter()
        .filter(|r| crate::carril::es_de_workflows(r))
        .collect();
    if sin_permiso && !rutas.is_empty() {
        v.push((
            "workflows-los-sube-la-persona".to_owned(),
            Mensaje::nuevo(&txt::AVISO_WORKFLOWS)
                .con("id", id)
                .con("rutas", rutas.join(", ")),
        ));
    }
    v
}

/// La configuracion de la base (F1-10 decision 3), con la politica de
/// [`crate::config::de_base_o_suelo`] a nombre de `plan`.
pub fn config_de_base(g: &Git, dir: &Path) -> Result<Config, Informe> {
    crate::config::de_base_o_suelo(g, dir, NOMBRE)
}

fn paso_plan(e: &Entorno<'_>, id: &str, carril: Option<Carril>) -> Result<Informe, Informe> {
    git::traer(e.git, e.dir, NOMBRE)?;
    let quien = (e.quien)()?;
    let config = config_de_base(e.git, e.dir)?;
    // Inventario y catalogo para la seleccion (F4-6): se leen antes de la
    // operacion, que no lee el disco.
    let claude = crate::dir_claude();
    let f = crate::seleccion::orden::fuentes(e.git, e.dir, claude.as_deref(), &[]);
    let op = Planificar::nueva(id, &quien, carril, &config, e.ahora)
        .con_fuentes(f.inventario, f.catalogo);
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios => Ok(con_resumen(t, op.resumen())),
        _ => Err(con_dueno(t, op.dueno.login())),
    }
}

fn paso_guardar(
    e: &Entorno<'_>,
    id: &str,
    destino: &str,
    contenido: &str,
) -> Result<Informe, Informe> {
    git::traer(e.git, e.dir, NOMBRE)?;
    let quien = (e.quien)()?;
    let Some(op) = Guardar::nueva(id, &quien, destino, contenido) else {
        return Err(uso("destino-invalido"));
    };
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios => Ok(t),
        _ => Err(con_dueno(t, op.dueno.login())),
    }
}

/// Las claves de lo que decidio `plan`.
fn con_resumen(i: Informe, r: Option<Resumen>) -> Informe {
    let Some(r) = r else {
        return i;
    };
    i.con("carril", r.carril.nombre())
        .con("modo", r.modo)
        .con("ronda", r.ronda.to_string())
        .con_lista("roles", r.roles.iter().map(|x| (*x).to_owned()).collect())
        .con("forma", r.forma.nombre())
        .con_lista("peticiones", r.peticiones)
        .con("dominios", lista_o_ninguno(&r.dominios))
        .con("modelo-diseno", o_guion(&r.modelos.0))
        .con("modelo-implementacion", o_guion(&r.modelos.1))
        .con_lista("avisos", r.avisos)
}

/// `a,b` o `ninguno` (F1-15: «dominios: ninguno» tambien se muestra).
pub(crate) fn lista_o_ninguno(v: &[String]) -> String {
    if v.is_empty() {
        "ninguno".to_owned()
    } else {
        v.join(",")
    }
}

/// El valor o `-` si esta vacio.
pub(crate) fn o_guion(s: &str) -> &str {
    if s.is_empty() { "-" } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TASK-259 (D3): sin `--origen`, `cli`; con `--origen panel`, `panel`
    /// y el resto sin la opcion; otro valor, sin valor, repetida o con `=`
    /// pegado, `uso motivo=origen-invalido`.
    #[test]
    fn origen_cli_por_defecto_y_panel_solo_declarado() {
        let a = |v: &[&str]| -> Vec<String> { v.iter().map(|x| (*x).to_owned()).collect() };
        let ok = |v: &[&str]| sacar_origen(&a(v)).map_err(|i| i.linea());
        assert_eq!(
            ok(&["TASK-001"]),
            Ok((a(&["TASK-001"]), aprobar::OrigenLote::Cli))
        );
        assert_eq!(
            ok(&["TASK-001", "--origen", "panel", "TASK-002"]),
            Ok((a(&["TASK-001", "TASK-002"]), aprobar::OrigenLote::Panel))
        );
        for malo in [
            &["TASK-001", "--origen", "cli"][..],
            &["TASK-001", "--origen"],
            &["--origen", "panel", "--origen", "panel"],
            &["--origen=panel"],
        ] {
            assert_eq!(
                ok(malo),
                Err("approve uso motivo=origen-invalido".to_owned()),
                "{malo:?}"
            );
        }
    }

    /// H3 de la ronda 1 de TASK-246: el tope del lote en su borde. Cinco
    /// entran; seis, `uso motivo=demasiadas max=5`; un ID repetido,
    /// `repetidas`.
    #[test]
    fn el_lote_admite_hasta_max_lote_sin_repetidos() {
        let ids: Vec<String> = (1..=6).map(|i| format!("TASK-00{i}")).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        assert_eq!(ids[..crate::presencia::MAX_LOTE].len(), 5);
        assert!(validar_lote(&ids[..5]).is_ok());
        assert_eq!(
            validar_lote(&ids).map_err(|i| i.linea()),
            Err("approve uso motivo=demasiadas max=5".to_owned())
        );
        assert_eq!(
            validar_lote(&["TASK-001", "TASK-002", "TASK-001"]).map_err(|i| i.linea()),
            Err("approve uso motivo=repetidas".to_owned())
        );
    }
    use crate::estado::prueba::{ana, sin_catalogo};
    use crate::i18n::Idioma;

    /// Criterio 1 de TASK-037 (unitario): con el agente o sin identidad,
    /// `approve rechazada motivo=identidad rol=persona` y ni una llamada a
    /// git (ni transaccion ni `commit-tree`); el rechazo de la identidad
    /// conserva su `cache=`.
    #[test]
    fn approve_sin_persona_no_toca_nada() {
        let agente = || -> Result<Quien, Informe> { Ok(ana()) };
        let sin_cache = || -> Result<Quien, Informe> {
            Err(Informe::nuevo("identidad", Resultado::Rechazada)
                .con("motivo", "identidad")
                .con("cache", "falta"))
        };
        let quienes: [&dyn Fn() -> Result<Quien, Informe>; 2] = [&agente, &sin_cache];
        for (quien, esperado) in quienes.into_iter().zip([
            "approve rechazada id=TASK-001 motivo=identidad rol=persona",
            "approve rechazada id=TASK-001 motivo=identidad rol=persona cache=falta",
        ]) {
            let g = Git::nuevo();
            let dir = std::env::temp_dir();
            let e = Entorno {
                dir: &dir,
                git: &g,
                quien,
                catalogo: &sin_catalogo,
                ahora: 0,
            };
            let i = orden_approve(&["TASK-001".to_owned()], &e);
            assert_eq!(i.linea(), esperado);
            assert_eq!(i.resultado.codigo(), 3);
            assert!(g.registro().is_empty(), "{:?}", g.registro());
            let d = i.diagnostico_en(Idioma::Es).unwrap_or_default();
            assert!(d.contains("RR-04"), "{d}");
        }
    }

    /// C2 de TASK-038 (unitario): `approve --hito` con el agente es
    /// `rechazada motivo=identidad rol=persona` sin una llamada a git; mal
    /// llamado, `uso` sin preguntar siquiera quien es.
    #[test]
    fn approve_hito_sin_persona_o_mal_llamado_no_toca_nada() {
        let agente = || -> Result<Quien, Informe> { Ok(ana()) };
        type Quienes<'a> = &'a dyn Fn() -> Result<Quien, Informe>;
        let nadie = || -> Result<Quien, Informe> { unreachable!() };
        let casos: [(&[&str], Quienes<'_>, &str); 7] = [
            (
                &["--hito", "4"],
                &agente,
                "approve rechazada hito=4 motivo=identidad rol=persona",
            ),
            (
                &["--hito", "H4"],
                &agente,
                "approve rechazada hito=4 motivo=identidad rol=persona",
            ),
            (&["--hito", "x"], &nadie, "approve uso motivo=hito-invalido"),
            (
                &["--hito", "-1"],
                &nadie,
                "approve uso motivo=hito-invalido",
            ),
            (&["--hito"], &nadie, "approve uso motivo=sin-hito"),
            (
                &["TASK-001", "--hito=4"],
                &nadie,
                "approve uso motivo=hito-con-id",
            ),
            (
                &["--hito", "4", "--decidido-por", "automatico"],
                &nadie,
                "approve uso motivo=decidido-por",
            ),
        ];
        for (args, quien, esperado) in casos {
            let g = Git::nuevo();
            let dir = std::env::temp_dir();
            let e = Entorno {
                dir: &dir,
                git: &g,
                quien,
                catalogo: &sin_catalogo,
                ahora: 0,
            };
            let args: Vec<String> = crate::prueba::cadenas(args);
            let i = orden_approve(&args, &e);
            assert_eq!(i.linea(), esperado, "{args:?}");
            assert!(g.registro().is_empty(), "{:?}", g.registro());
        }
    }

    /// El uso no anuncia `--carril errata`: `plan` nunca la acepta (todo
    /// tipo declara fix o funcionalidad y el carril solo sube).
    #[test]
    fn el_uso_no_anuncia_errata() {
        for t in [txt::USO_PLAN.es, txt::USO_PLAN.en] {
            assert!(!t.contains("errata"), "{t}");
            assert!(t.contains("--carril fix|funcionalidad|riesgo-alto"), "{t}");
        }
    }

    /// `plan guardar` no publica un fichero vacio, que no es UTF-8 o de mas
    /// de 1 MiB (`uso`); justo en el tope, si. El diagnostico va saneado:
    /// una ruta con un salto de linea queda en una sola linea.
    #[test]
    fn fichero_vacio_no_utf8_grande_y_ruta_saneada() -> Result<(), std::io::Error> {
        let raiz = crate::git::prueba::carpeta("plan-fichero")?;
        let tope = crate::lectura::MAX_BYTES;
        for (nombre, bytes, motivo) in [
            ("vacio.md", b" \n\t\n".to_vec(), Some("vacio")),
            ("binario.md", vec![b'a', 0xff, 0xfe], Some("no-utf8")),
            ("grande.md", vec![b'a'; tope + 1], Some("grande")),
            ("justo.md", vec![b'a'; tope], None),
        ] {
            let ruta = raiz.join(nombre);
            std::fs::write(&ruta, bytes)?;
            let r = fichero_o_uso(NOMBRE, &ruta, MAX_BYTES, &TEXTOS, grande);
            assert_eq!(
                r.as_ref().err().and_then(|i| i.valor("motivo")),
                motivo,
                "{nombre}"
            );
            if let Err(i) = r {
                assert_eq!(i.resultado, Resultado::Uso, "{nombre}");
                // El diagnostico nombra el fichero; el de grande, tambien el
                // tope (texto propio de `plan`, no el de `import`).
                let d = i.diagnostico_en(Idioma::Es).unwrap_or_default();
                assert!(d.contains(nombre), "{d}");
                assert_eq!(
                    nombre == "grande.md",
                    d.contains(&format!("{tope} bytes")),
                    "{d}"
                );
            }
        }
        let i = fichero_o_uso(
            NOMBRE,
            &raiz.join("no\nexiste.md"),
            MAX_BYTES,
            &TEXTOS,
            grande,
        )
        .err();
        assert_eq!(
            i.as_ref().and_then(|i| i.valor("motivo")),
            Some("no-se-lee")
        );
        let d = i
            .and_then(|i| i.diagnostico)
            .map(|m| m.texto(Idioma::Es))
            .unwrap_or_default();
        assert!(d.contains("no existe.md") && !d.contains('\n'), "{d}");
        Ok(())
    }
}
