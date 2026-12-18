//! Punto unico de escritura de la rama de estado (ADR F1-2, decision 1 y 2).
//!
//! Por intento: cerrojo local, `fetch` solo de la rama de estado, las
//! pendientes y la operacion sobre ese estado fresco, `ROADMAP.md`
//! regenerado si hay generador, commit con `commit-tree` y `push` sin force.
//! El rechazo non-fast-forward es el compare-and-swap: no queda nada local
//! que descartar y se vuelve a empezar re-ejecutando la operacion, con
//! espera `base * 2^(n-1) * U(0,5; 1)`. Agotados los intentos, `agotada` sin
//! nada escrito.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::path::Path;
use std::time::Duration;

use super::cerrojo::{Cerrojo, ErrorCerrojo};
use super::frescura::{Marca, Repartida, traer_estado};
use super::lectura::{Estado, Vista};
use super::pendientes::{self, ANOTACION, Destino};
use super::{CARPETA, OP, RAMA};
use crate::contrato::{Informe, Resultado, Valor, corto};
use crate::git::estado::{
    Sello, construir_commit, construir_commit_sellado, dir_comun, hay_remoto,
};
use crate::git::remoto::publicar;
use crate::git::{
    Cambio, Git, REMOTO, Subcomando, commit_de, correr, es_ancestro, exigir, localizar_principal,
    worktrees,
};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::estado as txt;

/// Por que una operacion no produce cambios.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fallo {
    /// La operacion no procede sobre este estado (la tarea la lleva otro, no
    /// existe...): `rechazada` (3), no se reintenta.
    Rechazada {
        /// Valor de `motivo=`.
        motivo: String,
        /// Que hacer, en una linea (mensaje del catalogo, F2-8).
        diagnostico: Mensaje,
    },
    /// Fallo interno: `error` (1).
    Error(Mensaje),
}

impl Fallo {
    /// Atajo para [`Fallo::Rechazada`].
    pub fn rechazada(motivo: impl Into<String>, diagnostico: impl Into<Mensaje>) -> Self {
        Self::Rechazada {
            motivo: motivo.into(),
            diagnostico: diagnostico.into(),
        }
    }

    /// El rechazo `motivo` de la tarea `id`, con el ID en el diagnostico `m`
    /// (4D-15): el de las operaciones de una tarea.
    pub fn de_tarea(motivo: &str, m: Mensaje, id: &str) -> Self {
        Self::rechazada(motivo, m.con("id", id))
    }

    /// El informe de la orden `comando` (A8-06): `rechazada motivo=` con el
    /// diagnostico, o `error` con el diagnostico. Cada orden anade sus claves
    /// encima.
    pub fn informe(self, comando: &str) -> Informe {
        self.sobre(Informe::nuevo(comando, Resultado::Error))
    }

    /// Como [`Fallo::informe`], encima de `base`: fija el resultado y anade
    /// `motivo=` (si es un rechazo) y el diagnostico tras las claves que ya
    /// tenga (el `operacion=` de la transaccion, 4D-09).
    pub fn sobre(self, base: Informe) -> Informe {
        match self {
            Self::Rechazada {
                motivo,
                diagnostico,
            } => Informe {
                resultado: Resultado::Rechazada,
                ..base
            }
            .con("motivo", motivo)
            .diagnostico(diagnostico),
            Self::Error(d) => Informe {
                resultado: Resultado::Error,
                ..base
            }
            .diagnostico(d),
        }
    }
}

/// Una operacion sobre el estado. Se re-ejecuta en cada intento: tiene que
/// decidir solo a partir del estado que recibe.
pub trait Operacion {
    /// Nombre corto (`alta`, `start`...), para la linea y el commit.
    fn nombre(&self) -> &str;
    /// Una linea que permite reconstruirla con el [`Catalogo`] (las
    /// pendientes se re-ejecutan desde ella).
    fn anotacion(&self) -> String;
    /// Si reserva algo compartido (`new`, `import`, `start`, `liberar`,
    /// `reasignar`): sin red falla en vez de quedar pendiente (D2b).
    fn exige_red(&self) -> bool;
    /// Los cambios sobre `estado`, o por que no procede.
    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo>;
    /// Como se sella su commit (F4-2): [`Sello::Normal`] salvo `approve`,
    /// que firma. Con [`Sello::Firmado`] las pendientes no entran en ese
    /// commit (D4a de TASK-037): se publican con la siguiente operacion.
    /// En cada intento se pide antes de [`Operacion::aplicar`] (solo cuenta
    /// si es [`Sello::Normal`]) y otra vez despues, para construir el
    /// commit: los trailers pueden salir de lo que decidio `aplicar` (F4-3).
    fn sello(&self) -> Sello {
        Sello::Normal
    }
}

/// Reconstruye una operacion desde su anotacion (`None`: desconocida).
pub type Catalogo<'a> = &'a dyn Fn(&str) -> Option<Box<dyn Operacion>>;

/// Genera `ROADMAP.md` desde el estado ya cambiado (se regenera, nunca se
/// mergea: ADR F1-1 y F1-2 D2.4). El de produccion es
/// [`crate::roadmap::generador`]; el montaje no lleva.
pub type Roadmap<'a> = &'a dyn Fn(&dyn Estado) -> Result<String, Fallo>;

/// Reintentos y esperas (ADR F1-2, D3a: 5 intentos, base 2 s).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Politica {
    /// Intentos de publicar antes de `agotada`.
    pub intentos: u32,
    /// Base de la espera exponencial con jitter.
    pub base: Duration,
    /// Espera maxima por el cerrojo local.
    pub espera_cerrojo: Duration,
}

impl Default for Politica {
    fn default() -> Self {
        Self {
            intentos: 5,
            base: Duration::from_secs(2),
            espera_cerrojo: Duration::from_secs(60),
        }
    }
}

/// Todo lo que necesita una transaccion.
pub struct Contexto<'a> {
    /// Puerto Git.
    pub git: &'a Git,
    /// Carpeta desde la que se lanza (cualquier worktree del repo).
    pub dir: &'a Path,
    /// Reintentos y esperas.
    pub politica: Politica,
    /// Para re-ejecutar las pendientes.
    pub catalogo: Catalogo<'a>,
    /// Generador de `ROADMAP.md`, si lo hay.
    pub roadmap: Option<Roadmap<'a>>,
    /// Con `Some(sha)`, aborto estricto (TASK-212d, decision de Carlos): la
    /// operacion solo se escribe sobre `sha`. Si la rama de estado de un
    /// intento no es ese commit (de entrada, o en el primer reintento tras un
    /// push rechazado) sale `rechazada motivo=ref-cambiada` sin reintentar
    /// mas, y su commit no lleva las pendientes de otras ordenes (se quedan
    /// para la siguiente transaccion).
    pub exacta: Option<String>,
}

impl<'a> Contexto<'a> {
    /// Contexto con la politica por defecto. El generador de `ROADMAP.md`
    /// va explicito: quien escribe decide si lo regenera (TASK-031).
    pub fn nuevo(
        git: &'a Git,
        dir: &'a Path,
        catalogo: Catalogo<'a>,
        roadmap: Option<Roadmap<'a>>,
    ) -> Self {
        Self {
            git,
            dir,
            politica: Politica::default(),
            catalogo,
            roadmap,
            exacta: None,
        }
    }
}

enum Intento {
    Hecho(Informe),
    Reintentar,
}

/// Como quedo la rama local y `tareas/` tras publicar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tareas {
    /// `tareas/` montada y adelantada.
    AlDia,
    /// Sin montar: se adelanto (o creo) la rama local.
    SinMontar,
    /// Montada, pero con cambios de la persona que impiden adelantarla.
    ConCambios,
    /// La rama local tiene commits que no estan en lo publicado.
    Diverge,
}

impl Tareas {
    pub(crate) fn texto(self) -> &'static str {
        match self {
            Self::AlDia => "al-dia",
            Self::SinMontar => "sin-montar",
            Self::ConCambios => "con-cambios",
            Self::Diverge => "diverge",
        }
    }
}

fn informe(r: Resultado, op: &dyn Operacion) -> Informe {
    Informe::nuevo(OP, r).con("operacion", op.nombre())
}

/// El informe de la transaccion como de la orden `nombre` (A8-08): el
/// comando, `clave=valor` el primero (`id=` de una tarea o `hito=` de
/// `approve --hito`) y sin la clave `operacion` ni el `id=` de la
/// transaccion. Un `sinred` sin `pendiente` dice `pendiente=no`: las ordenes
/// que lo usan exigen red, o el `sinred` viene de su `fetch` previo.
pub fn como_orden(i: Informe, nombre: &str, clave: &str, valor: &str) -> Informe {
    let mut i = i.renombrado(nombre);
    i.claves
        .retain(|(k, _)| k != "operacion" && k != "id" && k != clave);
    i.claves
        .insert(0, (clave.to_owned(), Valor::Texto(valor.to_owned())));
    if i.resultado == Resultado::Sinred && i.valor("pendiente").is_none() {
        i = i.con("pendiente", "no");
    }
    i
}

fn error(diagnostico: impl Into<Mensaje>) -> Informe {
    Informe::nuevo(OP, Resultado::Error).diagnostico(diagnostico)
}

/// Ejecuta `op` sobre la rama de estado con el protocolo de F1-2.
///
/// Resultados: `ok` (publicada; con `tareas=` dice si la carpeta montada se
/// adelanto), `sin-cambios`, `rechazada` (3, la operacion no procede),
/// `sinred` (4, `pendiente=si|no`), `agotada` (5, nada escrito), `denegada`
/// (8, credenciales, hook o regla del remoto) o `error`.
pub fn transaccion(c: &Contexto<'_>, op: &dyn Operacion) -> Informe {
    ejecutar(c, op).unwrap_or_else(|i| i.renombrado(OP))
}

fn ejecutar(c: &Contexto<'_>, op: &dyn Operacion) -> Result<Informe, Informe> {
    let anotacion = op.anotacion();
    if anotacion.trim().is_empty() || anotacion.contains(['\n', '\r']) {
        return Ok(informe(Resultado::Uso, op).con("motivo", "anotacion-invalida"));
    }
    if c.politica.intentos == 0 {
        return Ok(informe(Resultado::Uso, op).con("motivo", "sin-intentos"));
    }
    let principal = localizar_principal(c.git, c.dir)?;
    let comun = dir_comun(c.git, &principal, OP)?;
    let remoto = hay_remoto(c.git, &principal, OP)?;
    let marca = Marca::en(&comun);
    let mut n = 0;
    loop {
        n += 1;
        let cerrojo = match Cerrojo::tomar(&comun, c.politica.espera_cerrojo) {
            Ok(x) => x,
            Err(ErrorCerrojo::Ocupado) => {
                return Ok(informe(Resultado::Agotada, op)
                    .con("motivo", "cerrojo")
                    .diagnostico(&txt::CERROJO_OCUPADO));
            }
            Err(ErrorCerrojo::Io(e)) => {
                return Err(error(
                    Mensaje::nuevo(&txt::CERROJO_ERROR).con("error", e.to_string()),
                ));
            }
        };
        let r = intento(c, op, &anotacion, &principal, remoto, &marca, n);
        drop(cerrojo);
        match r? {
            Intento::Hecho(i) => return Ok(i),
            Intento::Reintentar if n >= c.politica.intentos => {
                return Ok(informe(Resultado::Agotada, op)
                    .con("intentos", n.to_string())
                    .diagnostico(&txt::AGOTADA));
            }
            Intento::Reintentar => std::thread::sleep(espera(c.politica.base, n)),
        }
    }
}

/// `base * 2^(n-1) * U(0,5; 1)`. El azar sale de `RandomState` (claves
/// aleatorias por proceso), sin dependencias.
fn espera(base: Duration, n: u32) -> Duration {
    let azar = RandomState::new().build_hasher().finish() % 1000;
    let factor = 0.5 + f64::from(u32::try_from(azar).unwrap_or(0)) / 2000.0;
    let exp = 2u32.saturating_pow(n.saturating_sub(1)).min(1024);
    base.mul_f64(f64::from(exp) * factor)
}

fn mensaje(nombre: &str, anotaciones: &[String]) -> String {
    let mut m = format!("estado: {nombre}\n\n");
    for a in anotaciones {
        m.push_str(ANOTACION);
        m.push_str(a);
        m.push('\n');
    }
    m
}

fn rama_remota() -> String {
    format!("refs/remotes/{REMOTO}/{RAMA}")
}

fn rama_local() -> String {
    format!("refs/heads/{RAMA}")
}

fn de_fallo(f: Fallo) -> Informe {
    match f {
        Fallo::Error(d) => error(d),
        Fallo::Rechazada {
            motivo,
            diagnostico,
        } => error(
            Mensaje::nuevo(&txt::RECHAZADA_COMO_ERROR)
                .con("motivo", motivo)
                .con_mensaje("diagnostico", diagnostico),
        ),
    }
}

fn intento(
    c: &Contexto<'_>,
    op: &dyn Operacion,
    anotacion: &str,
    principal: &Path,
    remoto: bool,
    marca: &Marca,
    n: u32,
) -> Result<Intento, Informe> {
    let git = c.git;
    let base = if remoto {
        // El mismo `fetch` que la lectura fresca (F3-5b): con exito, renueva
        // la marca de la ultima sincronizacion.
        // La rama reescrita y la ref bloqueada no son falta de red (revision
        // 1 de TASK-079, H1): no se guardan como pendiente. La rama reescrita
        // no la arregla reintentar; la ref bloqueada es un fallo de este
        // clon, como `FalloRemoto::Local`.
        match traer_estado(git, principal, marca, crate::fecha::ahora())?.repartir(OP)? {
            Repartida::Hecha => commit_de(git, principal, OP, &rama_remota())?,
            // El remoto aun no tiene la rama. Si existe la local (un repo
            // que se monto sin remoto y al que luego se anadio `origin`),
            // se parte de ella para publicar su historia, no de cero.
            Repartida::SinRama => commit_de(git, principal, OP, &rama_local())?,
            Repartida::SinRed { primera } => {
                return sin_red(c, op, anotacion, principal, &primera);
            }
            Repartida::Denegada { fallo, stderr, .. } => {
                return Ok(Intento::Hecho(denegada(op, fallo.motivo(), &stderr)));
            }
        }
    } else {
        commit_de(git, principal, OP, &rama_local())?
    };

    // Aborto estricto (TASK-212d): solo sobre el commit esperado. En un
    // reintento la base ya es otra, asi que se para ahi.
    if let Some(esperada) = &c.exacta
        && base.as_deref() != Some(esperada.as_str())
    {
        let leida = base.as_deref().map_or_else(|| "-".to_owned(), corto);
        return Ok(Intento::Hecho(
            informe(Resultado::Rechazada, op)
                .con("motivo", "ref-cambiada")
                .con("esperada", corto(esperada))
                .con("leida", leida.clone())
                .diagnostico(
                    Mensaje::nuevo(&txt::REF_CAMBIADA)
                        .con("esperada", corto(esperada))
                        .con("leida", leida),
                ),
        ));
    }
    let mut vista = Vista::nueva(git, principal, base.clone())?;
    let mut anotaciones = Vec::new();
    let mut destinos = Vec::new();
    let firmado = op.sello() != Sello::Normal;
    // Un commit firmado lleva solo lo que firma la persona (D4a); con aborto
    // estricto, solo lo de la operacion (TASK-212d).
    if remoto && !firmado && c.exacta.is_none() {
        for p in pendientes::listar(git, principal)? {
            let reconstruida = p.anotacion.as_deref().and_then(|a| (c.catalogo)(a));
            let Some(o) = reconstruida else {
                destinos.push((p, Destino::Rechazada));
                continue;
            };
            match o.aplicar(&vista) {
                // Una pendiente que choca por mayusculas con lo publicado ya
                // no procede: si se quedara, bloquearia cada operacion.
                Ok(cambios) if choque(&vista.rutas(), &cambios).is_some() => {
                    destinos.push((p, Destino::Rechazada));
                }
                Ok(cambios) => {
                    vista.superponer(cambios);
                    anotaciones.push(o.anotacion());
                    destinos.push((p, Destino::Publicada));
                }
                // Tambien un error al re-ejecutarla: si abortara, bloquearia
                // todas las escrituras siguientes mientras la ref siga ahi.
                // Rechazada, su contenido queda en git y la linea lo dice.
                Err(_) => destinos.push((p, Destino::Rechazada)),
            }
        }
    }
    if let Some(i) = aplicar_en(&mut vista, op)? {
        return Ok(i);
    }
    anotaciones.push(anotacion.to_owned());
    if let Some(generar) = c.roadmap {
        let texto = generar(&vista).map_err(de_fallo)?;
        let roadmap = vec![Cambio::nuevo(super::ROADMAP, texto)];
        if let Some(i) = duplicada(&vista.rutas(), &roadmap, op) {
            return Ok(Intento::Hecho(i));
        }
        vista.superponer(roadmap);
    }

    let mensaje = mensaje(op.nombre(), &anotaciones);
    // El sello otra vez, ya aplicada la operacion en este intento: sus
    // trailers pueden depender de lo que decidio `aplicar` (el lote de
    // `approve --hito`, F4-3). El de antes solo decide las pendientes.
    let sello = op.sello();
    let Some(sha) = construir_commit_sellado(
        git,
        principal,
        OP,
        base.as_deref(),
        &vista.cambios(),
        &mensaje,
        &sello,
    )?
    else {
        let (publicadas, rechazadas) = pendientes::resolver(git, principal, &destinos)?;
        return Ok(Intento::Hecho(con_pendientes(
            informe(Resultado::SinCambios, op),
            publicadas,
            rechazadas,
        )));
    };

    if !remoto {
        // Sin remoto el commit local es la transaccion (RN-06); el cerrojo
        // serializa y `adelantar` comprueba que la rama no se movio.
        return Ok(match adelantar(git, principal, &sha)? {
            Tareas::Diverge => Intento::Reintentar,
            Tareas::ConCambios => Intento::Hecho(
                informe(Resultado::Rechazada, op)
                    .con("motivo", "tareas-con-cambios")
                    .diagnostico(Mensaje::nuevo(&txt::TAREAS_CON_CAMBIOS).con("carpeta", CARPETA)),
            ),
            t => Intento::Hecho(ok(op, &sha, n, t, 0, 0)),
        });
    }

    let p = publicar(git, principal, OP, &format!("{sha}:refs/heads/{RAMA}"), &[])?;
    match p.resultado {
        // «up to date»: el remoto ya tenia este commit, construido byte a
        // byte igual por otro clon (misma base, cambio, autor y segundo).
        // Lo publicado es su escritura, no la nuestra: se reintenta sobre
        // ella (TASK-066b, RR-12: dos altas no se quedan en una).
        Resultado::SinCambios => Ok(Intento::Reintentar),
        Resultado::Ok => {
            // Publicado: lo de `origin` es lo que se acaba de escribir, asi que
            // el clon esta sincronizado ahora (C5 de TASK-079: tambien el
            // primer `new` de un remoto sin rama de estado, cuyo `fetch` no
            // salio). Un fallo al escribir la marca no cambia el resultado.
            let _ = marca.registrar(crate::fecha::ahora());
            let (publicadas, rechazadas) = pendientes::resolver(git, principal, &destinos)?;
            let t = adelantar(git, principal, &sha)?;
            Ok(Intento::Hecho(ok(op, &sha, n, t, publicadas, rechazadas)))
        }
        Resultado::Rechazada => Ok(Intento::Reintentar),
        Resultado::Denegada => Ok(Intento::Hecho(denegada(op, p.motivo, &p.ultimo))),
        // Fallo del propio clon al publicar: ni sin red ni pendiente.
        Resultado::Error => Err(crate::git::remoto::error_local(OP, &p.ultimo)),
        _ => sin_red(c, op, anotacion, principal, &p.ultimo),
    }
}

/// Primera ruta de `cambios` que solo difiere en mayusculas de otra ya
/// presente en `rutas` o de otra del mismo lote (en Windows o macOS las dos
/// chocarian al sacarlas al worktree): (la nueva, la otra).
fn choque(rutas: &[String], cambios: &[Cambio]) -> Option<(String, String)> {
    let mut vistas: Vec<&str> = rutas.iter().map(String::as_str).collect();
    for c in cambios {
        let minus = c.ruta.to_lowercase();
        if let Some(otra) = vistas
            .iter()
            .find(|r| **r != c.ruta && r.to_lowercase() == minus)
        {
            return Some((c.ruta.clone(), (*otra).to_owned()));
        }
        vistas.push(&c.ruta);
    }
    None
}

/// Aplica `op` sobre `vista` y superpone sus cambios. `Some` si la
/// operacion termina ahi (no procede, o sus cambios chocan por mayusculas).
fn aplicar_en(vista: &mut Vista<'_>, op: &dyn Operacion) -> Result<Option<Intento>, Informe> {
    match op.aplicar(vista) {
        Ok(cambios) => {
            if let Some(i) = duplicada(&vista.rutas(), &cambios, op) {
                return Ok(Some(Intento::Hecho(i)));
            }
            vista.superponer(cambios);
            Ok(None)
        }
        Err(f @ Fallo::Rechazada { .. }) => Ok(Some(Intento::Hecho(
            f.sobre(informe(Resultado::Rechazada, op)),
        ))),
        Err(f) => Err(f.informe(OP)),
    }
}

/// `rechazada motivo=ruta-duplicada` si los cambios de la operacion chocan.
fn duplicada(rutas: &[String], cambios: &[Cambio], op: &dyn Operacion) -> Option<Informe> {
    choque(rutas, cambios).map(|(nueva, otra)| {
        informe(Resultado::Rechazada, op)
            .con("motivo", "ruta-duplicada")
            .diagnostico(
                Mensaje::nuevo(&txt::RUTA_DUPLICADA)
                    .con("nueva", nueva)
                    .con("otra", otra),
            )
    })
}

fn denegada(op: &dyn Operacion, motivo: &str, detalle: &str) -> Informe {
    let texto = Mensaje::nuevo(&txt::ESCRITURA_DENEGADA);
    let texto = match crate::git::primera_linea_no_vacia(detalle) {
        Some(primera) => texto.con("detalle", primera),
        None => texto.con_mensaje("detalle", &txt::SIN_MENSAJE),
    };
    informe(Resultado::Denegada, op)
        .con("motivo", motivo)
        .diagnostico(texto)
}

fn con_pendientes(mut i: Informe, publicadas: usize, rechazadas: usize) -> Informe {
    if publicadas > 0 {
        i = i.con("pendientes", publicadas.to_string());
    }
    if rechazadas > 0 {
        i = i.con("rechazadas", rechazadas.to_string());
    }
    i
}

fn ok(
    op: &dyn Operacion,
    sha: &str,
    n: u32,
    t: Tareas,
    publicadas: usize,
    rechazadas: usize,
) -> Informe {
    con_pendientes(
        informe(Resultado::Ok, op)
            .con("commit", corto(sha))
            .con("intentos", n.to_string())
            .con("tareas", t.texto()),
        publicadas,
        rechazadas,
    )
}

/// Sin red: si la operacion exige red, `sinred pendiente=no` sin escribir
/// nada; si no, se comprueba contra lo ultimo conocido (una tarea ajena se
/// rechaza tambien sin red) y queda como pendiente.
fn sin_red(
    c: &Contexto<'_>,
    op: &dyn Operacion,
    anotacion: &str,
    principal: &Path,
    detalle: &str,
) -> Result<Intento, Informe> {
    if op.exige_red() {
        return Ok(Intento::Hecho(
            informe(Resultado::Sinred, op)
                .con("pendiente", "no")
                .diagnostico(Mensaje::nuevo(&txt::EXIGE_RED).con("detalle", detalle)),
        ));
    }
    let git = c.git;
    let previas = pendientes::listar(git, principal)?;
    let conocida = match previas.last() {
        Some(p) => Some(p.sha.clone()),
        None => commit_de(git, principal, OP, &rama_remota())?,
    };
    let mut vista = Vista::nueva(git, principal, conocida.clone())?;
    if let Some(i) = aplicar_en(&mut vista, op)? {
        return Ok(i);
    }
    let mensaje = mensaje(op.nombre(), &[anotacion.to_owned()]);
    let Some(sha) = construir_commit(
        git,
        principal,
        OP,
        conocida.as_deref(),
        &vista.cambios(),
        &mensaje,
    )?
    else {
        return Ok(Intento::Hecho(informe(Resultado::SinCambios, op)));
    };
    pendientes::guardar(git, principal, &sha)?;
    Ok(Intento::Hecho(
        informe(Resultado::Sinred, op)
            .con("pendiente", "si")
            .con("pendientes", (previas.len() + 1).to_string())
            .diagnostico(Mensaje::nuevo(&txt::QUEDA_PENDIENTE).con("detalle", detalle)),
    ))
}

/// Lleva la rama local `taskcodetwo/tareas` (y `tareas/` si esta montada) a
/// `sha`, solo por fast-forward.
pub(crate) fn adelantar(git: &Git, principal: &Path, sha: &str) -> Result<Tareas, Informe> {
    let local = commit_de(git, principal, OP, &rama_local())?;
    if let Some(l) = &local
        && !es_ancestro(git, principal, OP, l, sha)?
    {
        return Ok(Tareas::Diverge);
    }
    let wts = worktrees(git, principal, OP)?;
    let mut huerfano = false;
    for w in wts.iter().filter(|w| w.rama.as_deref() == Some(RAMA)) {
        if !w.ruta.exists() {
            huerfano = true;
            continue;
        }
        let s = correr(
            git,
            &w.ruta,
            OP,
            Subcomando::Merge,
            &["-q", "--ff-only", sha],
        )?;
        return Ok(if s.exito() {
            Tareas::AlDia
        } else {
            Tareas::ConCambios
        });
    }
    if huerfano {
        // La carpeta se borro a mano: git aun cree la rama en uso.
        exigir(git, principal, OP, Subcomando::Worktree, &["prune"])?;
    }
    match local {
        None => {
            exigir(git, principal, OP, Subcomando::Branch, &[RAMA, sha])?;
        }
        Some(_) => {
            // La rama no esta en ningun worktree: se adelanta con un fetch
            // local sin `+` (solo fast-forward) desde una ref temporal propia.
            let tmp = format!(
                "{}tmp/{}",
                crate::git::PREFIJO_REFS_PROPIAS,
                std::process::id()
            );
            exigir(git, principal, OP, Subcomando::UpdateRef, &[&tmp, sha])?;
            let s = correr(
                git,
                principal,
                OP,
                Subcomando::Fetch,
                &["-q", ".", &format!("{tmp}:{}", rama_local())],
            );
            // La ref temporal se borra tambien si el fetch fallo; si no se
            // puede borrar, se dice (no se deja basura sin avisar).
            let borrado = exigir(
                git,
                principal,
                OP,
                Subcomando::UpdateRef,
                &["-d", &tmp, sha],
            );
            let s = s?;
            if !s.exito() {
                return Err(error(
                    Mensaje::nuevo(&txt::NO_SE_PUDO_ADELANTAR)
                        .con("rama", RAMA)
                        .con("error", s.primera_linea_error()),
                ));
            }
            borrado?;
        }
    }
    Ok(Tareas::SinMontar)
}

#[cfg(test)]
mod tests {
    use super::{Fallo, como_orden, denegada, espera};
    use crate::contrato::{Informe, Resultado};
    use crate::i18n::{Idioma, Mensaje};
    use std::time::Duration;

    /// 4D-08: `denegada` toma la primera linea no vacia del stderr con la
    /// regla de `git::primera_linea_no_vacia` y, sin ninguna, el texto
    /// traducido de `SIN_MENSAJE`.
    #[test]
    fn denegada_toma_la_primera_linea_no_vacia_o_sin_mensaje_traducido() {
        assert_eq!(
            crate::git::primera_linea_no_vacia("\n  \n  fatal: no\nmas\n"),
            Some("fatal: no")
        );
        assert_eq!(crate::git::primera_linea_no_vacia(" \n\n"), None);
        let op = crate::roadmap::Regenerar::nueva();
        let detalle = |stderr: &str, idioma| {
            denegada(&op, "denegada", stderr)
                .diagnostico
                .map(|d| d.texto(idioma))
                .unwrap_or_default()
        };
        assert!(detalle("\n \nfatal: no\n", Idioma::Es).starts_with("fatal: no; "));
        assert!(detalle("", Idioma::Es).starts_with("sin mensaje; "));
        assert!(detalle(" \n", Idioma::En).starts_with("no message; "));
    }

    /// A8-08: la linea de la transaccion como de la orden, con `clave=` el
    /// primero, sin `operacion` ni el `id` de la transaccion, y
    /// `pendiente=no` solo en un `sinred` que no lo dice.
    #[test]
    fn informe_de_la_transaccion_como_de_la_orden() {
        let ok = Informe::nuevo("estado", Resultado::Ok)
            .con("operacion", "start")
            .con("id", "TASK-001")
            .con("commit", "abc1234");
        assert_eq!(
            como_orden(ok, "start", "id", "TASK-002").linea(),
            "start ok id=TASK-002 commit=abc1234"
        );
        let hito = Informe::nuevo("estado", Resultado::Sinred)
            .con("operacion", "approve")
            .con("id", "TASK-009")
            .con("hito", "9");
        assert_eq!(
            como_orden(hito, "approve", "hito", "3").linea(),
            "approve sinred hito=3 pendiente=no"
        );
        let dicho = Informe::nuevo("estado", Resultado::Sinred).con("pendiente", "si");
        assert_eq!(
            como_orden(dicho, "plan", "id", "TASK-001").linea(),
            "plan sinred id=TASK-001 pendiente=si"
        );
    }

    /// A8-06: el rechazo y el error de la rama de estado como informe de la
    /// orden, con el diagnostico en los dos.
    #[test]
    fn fallo_como_informe_de_la_orden() {
        let d = Mensaje::externo("haz esto");
        let r = Fallo::rechazada("tomada", d.clone()).informe("start");
        assert_eq!(r.linea(), "start rechazada motivo=tomada");
        assert_eq!(r.resultado, Resultado::Rechazada);
        assert_eq!(r.diagnostico, Some(d.clone()));
        let e = Fallo::Error(d.clone()).informe("roadmap");
        assert_eq!(e.linea(), "roadmap error");
        assert_eq!(e.diagnostico, Some(d));
    }

    /// 4D-09 (TASK-154): el rechazo de una operacion dentro de la
    /// transaccion sale encima de su informe: `operacion=` y luego
    /// `motivo=`, con el diagnostico; el error, sin `motivo=`.
    #[test]
    fn fallo_sobre_el_informe_de_la_transaccion() {
        let d = Mensaje::externo("haz esto");
        let base = || Informe::nuevo("estado", Resultado::Ok).con("operacion", "anotar");
        let r = Fallo::rechazada("ya-existe", d.clone()).sobre(base());
        assert_eq!(
            r.linea(),
            "estado rechazada operacion=anotar motivo=ya-existe"
        );
        assert_eq!(r.diagnostico, Some(d.clone()));
        let e = Fallo::Error(d.clone()).sobre(base());
        assert_eq!(e.linea(), "estado error operacion=anotar");
        assert_eq!(e.diagnostico, Some(d));
    }

    #[test]
    fn espera_exponencial_con_jitter_entre_la_mitad_y_el_total() {
        let base = Duration::from_millis(100);
        for n in 1..=4u32 {
            let tope = base * 2u32.pow(n - 1);
            for _ in 0..50 {
                let e = espera(base, n);
                assert!(
                    e >= tope / 2 && e <= tope,
                    "n={n}: {e:?} fuera de [{:?}, {tope:?}]",
                    tope / 2
                );
            }
        }
        let distintas: std::collections::BTreeSet<Duration> =
            (0..20).map(|_| espera(base, 1)).collect();
        assert!(distintas.len() > 1, "sin jitter");
    }
}
