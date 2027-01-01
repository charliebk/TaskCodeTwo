//! `tc2 descartar`, `tc2 pausa` y `tc2 reanudar` (F3-7, RF-07 y RF-08).
//!
//! Las operaciones de la rama de estado estan en [`operacion`]; aqui, las
//! ordenes del CLI:
//!
//! - `descartar [--json] TASK-NNN "<motivo>"`: `fetch` (exige red: sin ella,
//!   `sinred pendiente=no` sin escribir nada), quien la lanza (identidad), el
//!   descarte por el punto unico de escritura ([`estado::transaccion`], con
//!   el `ROADMAP.md` regenerado en el mismo commit) y, publicado (o ya
//!   descartada), el worktree de la tarea con [`git::quitar_worktree`] (D3):
//!   se quita si esta limpio y publicado; si no, se conserva y la linea lo
//!   dice (`worktree=conservado worktree-motivo=...`). La rama no se toca
//!   nunca. Lo unico posterior a publicar es quitar el worktree, que nunca
//!   hace fallar la orden: no hay nada que comprobar antes que pueda dejar
//!   el descarte publicado y la orden rechazada.
//! - `pausa [--json] TASK-NNN` y `reanudar [--json] TASK-NNN`: quien la
//!   lanza y la fila por la transaccion; sin red quedan pendientes y la
//!   siguiente transaccion con red las publica (D4, ADR F1-2 punto 5).
//!   Desde TASK-172a, `pausa [--json] TASK-NNN [--nota "<texto>"]` guarda
//!   antes todo el trabajo del worktree de la tarea en un commit de su rama
//!   ([`git::guardar_todo`], que falla cerrado ante secretos, ficheros
//!   grandes o un estado roto) y lo publica sin force; la fila lleva el
//!   commit y la nota en `## Retomada`. Sin red el commit queda en local
//!   (`push=pendiente`) y lo publica la siguiente `pausa` o `reanudar` con
//!   red. `reanudar` exige ese commit en la rama local o en `origin`,
//!   recupera rama y worktree y dice fase y nota.
//!   Desde TASK-172b, `pausa ... [--sesion <id>]` mide lo que gasto la
//!   sesion de Claude Code `<id>` (la de `CLAUDE_CODE_SESSION_ID`) con la
//!   tarea en curso ([`crate::transcripcion::medir`]) y la pausa lo registra
//!   en `## Coste` y `tokens_<fase>` en su mismo commit, restando lo ya
//!   anotado: `coste-sumado=<n>` (0 si no habia nada nuevo). Si no se puede
//!   medir o registrar, la pausa se hace igual y lo dice
//!   (`coste-no-medido=<motivo>` o `coste-no-registrado=<motivo>`), nunca
//!   con una cifra inventada. `reanudar` dice el coste registrado de la
//!   tarea (`coste=`, la suma de sus `tokens_*`, la cifra del lote).
//!
//! - `liberar [--json] TASK-NNN` y `reasignar [--json] TASK-NNN <login>`
//!   (F3-10, RR-12): como `descartar`, `fetch` completo (exigen red), quien
//!   la lanza y la operacion ([`liberar`]) por la transaccion; antes, el
//!   destino de `reasignar` en la lista de personas de la base
//!   (`fuera-de-lista`), la actividad de la rama publicada y el umbral de
//!   dias (clave `dias_sin_actividad`), la operacion en seco (sus rechazos
//!   salen sin esperar al push) y el worktree de la tarea en este clon: con
//!   trabajo sin publicar, `rechazada motivo=sin-publicar` sin escribir
//!   nada (D4). Publicada, el worktree se quita como en `descartar`. La rama
//!   no se toca nunca: la siguiente persona la retoma con `start`. Con
//!   `--confirmar so` (TASK-291), antes el camino confirmado
//!   ([`dejar_en_con`]); `dependencias`, igual ([`con_persona`]).
//!
//! - `replanificar [--json] TASK-NNN` (TASK-234): devuelve una tarea
//!   `en-curso` a `en-diseno` con `plan_aprobado: false` ([`liberar`]), con
//!   `fetch` (exige red) y quien la lanza como `liberar`; con trabajo sin
//!   guardar o sin publicar en su worktree, `rechazada` sin escribir nada.
//!   Rama y worktree se conservan; la linea dice `arreglo=tc2 plan TASK-NNN`.
//!
//! - `resultado [--json] TASK-NNN <fichero>` (TASK-184): los argumentos,
//!   `fetch` (exige red), quien la lanza y el fichero (los textos y el tope
//!   de `plan guardar`); despues [`resultado::PonerResultado`] por la
//!   transaccion, que escribe el `## Resultado` que `finish` exige.
//!
//! - `autorrevision [--json] TASK-NNN <linea...>` (TASK-175): los argumentos
//!   (tras el id, unidos con un espacio, son la linea), `fetch` (exige red)
//!   y quien la lanza; despues [`autorrevision::AnotarAutorrevision`] por la
//!   transaccion, que anade la linea 4D que `review` exige.
//!
//! - `criterios [--json] TASK-NNN --criterio "<texto>"... [--confirmar so]`
//!   y `ronda-extra [--json] TASK-NNN "<motivo>" [--confirmar so]`
//!   (TASK-261): los argumentos y despues la persona, por terminal o
//!   confirmada ([`con_persona`]); despues [`criterios::CambiarCriterios`]
//!   (commit firmado) o [`ronda_extra::AnotarRondaExtra`] en seco y por la
//!   transaccion.
//!
//! - `rellenar-coste [--json] [--simular]` (TASK-294): `fetch` (exige red),
//!   quien la lanza, las tareas terminadas sin coste y sus subagentes
//!   ([`rellenar_coste::leer`]) y [`rellenar_coste::RellenarCoste`] por la
//!   transaccion, en un solo commit. Con `--simular`, la misma lectura sin
//!   transaccion.
//!
//! Lanzadas desde un worktree de tarea escriben el estado en el principal
//! (lo localiza la transaccion). El entorno es el de `start`
//! ([`crate::toma::Entorno`]).

pub mod autorrevision;
pub mod criterios;
pub mod dependencias;
pub mod liberar;
pub mod modelos;
pub mod operacion;
pub mod rellenar_coste;
pub mod resultado;
pub mod ronda_extra;

use std::path::Path;

use crate::contrato::{Informe, Resultado, corto};
use crate::estado::{self, Estado, Operacion, como_orden, con_arreglo, con_dueno};
use crate::git::{self, Git};
use crate::i18n::catalogo::ciclo as txt;
use crate::i18n::{Mensaje, Texto};
use crate::tarea::{Aplicado, Asignado, Coste, Documento, EN_REVISION, FASE_PAUSA, Retomada};
use crate::toma::Entorno;
use crate::transcripcion::{Medida, medir};

pub use liberar::{
    DIAS_POR_DEFECTO, Dejar, LIBERAR, Liberar, REASIGNAR, REPLANIFICAR, Reasignar, Replanificar,
};
pub use operacion::{
    DESCARTAR, Descartar, MOTIVO_MAX, Pausar, REGLA_4D_SIN_INFORME, REGLA_4D_SIN_SECCION, TERMINAR,
    Terminar, motivo_valido, nota_valida,
};

/// Reconstruye una operacion de este modulo desde su anotacion (para el
/// catalogo): las de [`operacion`] y las de [`liberar`].
pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
    operacion::desde_anotacion(a)
        .or_else(|| liberar::desde_anotacion(a))
        .or_else(|| dependencias::desde_anotacion(a))
}

/// Nombre de la orden `pausa` (y de su fila de transicion).
pub const PAUSA: &str = crate::tarea::PAUSA;

/// Nombre de la orden `reanudar` (y de su fila de transicion).
pub const REANUDAR: &str = crate::tarea::REANUDAR;

fn uso(nombre: &str, motivo: &str, m: impl Into<Mensaje>) -> Informe {
    Informe::nuevo(nombre, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(m)
}

/// `descartar TASK-NNN "<motivo>"` (sin `--json`, que quita `lib.rs`). Sin
/// motivo, `uso motivo=sin-motivo`; vacio, solo espacios, con saltos de
/// linea o caracteres de control o de mas de [`MOTIVO_MAX`] caracteres,
/// `uso motivo=motivo-invalido`. Nada se lee ni se escribe antes.
pub fn orden_descartar(args: &[String], e: &Entorno<'_>) -> Informe {
    let u = |motivo: &str| uso(DESCARTAR, motivo, &txt::USO_DESCARTAR);
    match crate::tarea::id_primero(args) {
        Err(motivo) => u(motivo),
        Ok((_, [])) => u("sin-motivo"),
        Ok((id, [m])) if motivo_valido(m) => descartar_en(e, id, m),
        Ok((_, [_])) => uso(
            DESCARTAR,
            "motivo-invalido",
            Mensaje::nuevo(&txt::MOTIVO_INVALIDO).con("max", MOTIVO_MAX.to_string()),
        ),
        _ => u("argumentos-de-mas"),
    }
}

/// `resultado TASK-NNN <fichero>` (TASK-184; sin `--json`, que quita
/// `lib.rs`): los argumentos antes de nada; despues el remoto y quien la
/// lanza, y solo entonces el fichero (UTF-8, no vacio y de
/// [`crate::lectura::MAX_BYTES`] como mucho, con los textos de `plan
/// guardar`), como `tc2 guardar`: el repo va antes que las rutas.
pub fn orden_resultado(args: &[String], e: &Entorno<'_>) -> Informe {
    let u = |motivo: &str| uso(resultado::NOMBRE, motivo, &txt::USO_RESULTADO);
    let (id, fichero) = match crate::tarea::id_primero(args) {
        Err(motivo) => return u(motivo),
        Ok((_, [])) => return u("sin-fichero"),
        Ok((id, [f])) => (id, f),
        Ok(_) => return u("argumentos-de-mas"),
    };
    let i = match paso_resultado(e, id, fichero) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, resultado::NOMBRE, "id", id)
}

fn paso_resultado(e: &Entorno<'_>, id: &str, fichero: &str) -> Result<Informe, Informe> {
    git::traer(e.git, e.dir, resultado::NOMBRE)?;
    let quien = (e.quien)()?;
    let texto = crate::lectura::fichero_o_uso(
        resultado::NOMBRE,
        &e.dir.join(fichero),
        crate::lectura::MAX_BYTES,
        &crate::plan::TEXTOS,
        |r| crate::plan::grande_de(resultado::NOMBRE, r),
    )?;
    let op = resultado::PonerResultado::nueva(id, &quien, &texto, e.ahora);
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios => Ok(t),
        _ => Err(con_dueno(t, op.base.dueno.login())),
    }
}

/// `autorrevision TASK-NNN <linea...>` (TASK-175; sin `--json`, que quita
/// `lib.rs`): los argumentos antes de nada; despues el remoto y quien la
/// lanza. La linea son los argumentos tras el id unidos con un espacio, asi
/// que va igual entrecomillada que suelta.
pub fn orden_autorrevision(args: &[String], e: &Entorno<'_>) -> Informe {
    let u = |motivo: &str| uso(autorrevision::NOMBRE, motivo, &txt::USO_AUTORREVISION);
    let (id, linea) = match crate::tarea::id_primero(args) {
        Err(motivo) => return u(motivo),
        Ok((_, [])) => return u("sin-linea"),
        Ok((id, resto)) => (id, resto.join(" ")),
    };
    let i = match paso_autorrevision(e, id, &linea) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, autorrevision::NOMBRE, "id", id)
}

/// `modelos TASK-NNN` (TASK-185a; sin `--json`, que quita `lib.rs`): los
/// argumentos antes de nada; despues el remoto, quien la lanza, la tarea y
/// sus transcripciones en `claude`, y la transaccion. Las fuentes sin
/// modelo leido van en `sin-modelo=`.
pub fn orden_modelos(args: &[String], e: &Entorno<'_>, claude: Option<&Path>) -> Informe {
    let id = match crate::tarea::id_unico(args) {
        Ok(id) => id,
        Err(motivo) => return uso(modelos::NOMBRE, motivo, &txt::USO_MODELOS),
    };
    let i = match paso_modelos(e, id, claude) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, modelos::NOMBRE, "id", id)
}

fn paso_modelos(e: &Entorno<'_>, id: &str, claude: Option<&Path>) -> Result<Informe, Informe> {
    git::traer(e.git, e.dir, modelos::NOMBRE)?;
    let quien = (e.quien)()?;
    let vista = estado::leer(e.git, e.dir)?;
    let (leidos, faltan) = match estado::tarea_de(&vista, id) {
        Ok((_, cuerpo)) => modelos::leer_modelos(&cuerpo, claude),
        // La transaccion dice por que no hay tarea.
        Err(_) => Default::default(),
    };
    let op = modelos::AnotarModelos::nueva(id, &quien, leidos, e.ahora);
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios if faltan.is_empty() => Ok(t),
        Resultado::Ok | Resultado::SinCambios => Ok(t.con("sin-modelo", faltan.join(","))),
        _ => Err(con_dueno(t, op.base.dueno.login())),
    }
}

/// `rellenar-coste [--simular]` (TASK-294; sin `--json`, que quita
/// `lib.rs`): los argumentos antes de nada (otra cosa, `uso
/// motivo=argumentos-de-mas`); despues el remoto, quien la lanza, las
/// candidatas y sus subagentes en `claude` y, sin `--simular`, la
/// transaccion. La linea empieza por `candidatas=`.
pub fn orden_rellenar_coste(args: &[String], e: &Entorno<'_>, claude: Option<&Path>) -> Informe {
    let nombre = rellenar_coste::NOMBRE;
    let simular = match args {
        [] => false,
        [o] if o == rellenar_coste::OPCION_SIMULAR => true,
        _ => return uso(nombre, "argumentos-de-mas", &txt::USO_RELLENAR_COSTE),
    };
    match paso_rellenar_coste(e, claude, simular) {
        Ok(i) | Err(i) => i.renombrado(nombre),
    }
}

fn paso_rellenar_coste(
    e: &Entorno<'_>,
    claude: Option<&Path>,
    simular: bool,
) -> Result<Informe, Informe> {
    let nombre = rellenar_coste::NOMBRE;
    let principal = git::traer(e.git, e.dir, nombre)?;
    let quien = (e.quien)()?;
    let vista = estado::leer(e.git, e.dir)?;
    let l = rellenar_coste::leer(&vista, &quien.asignado(), claude, &principal)
        .map_err(|f| f.informe(nombre))?;
    let con = l.con_agentes();
    let mut i = if simular {
        let agentes: usize = con.iter().map(|c| c.agentes.len()).sum();
        Informe::nuevo(nombre, Resultado::Ok)
            .con("simulado", "si")
            .con("con-agentes", con.len().to_string())
            .con("agentes", agentes.to_string())
    } else if con.is_empty() {
        // Nada que escribir: ni transaccion.
        Informe::nuevo(nombre, Resultado::SinCambios)
    } else {
        let op = rellenar_coste::RellenarCoste::nueva(quien.asignado(), con);
        let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
        if !matches!(t.resultado, Resultado::Ok | Resultado::SinCambios) {
            return Err(con_arreglo(t));
        }
        let h = op.hecho();
        let t = t
            .con("rellenadas", h.rellenadas.len().to_string())
            .con("agentes", h.agentes.to_string());
        if h.omitidas.is_empty() {
            t
        } else {
            t.con_lista("omitidas", h.omitidas)
        }
    };
    for (clave, ids) in [
        ("sin-agentes", l.sin_agentes()),
        ("ajenas", l.ajenas.clone()),
    ] {
        if !ids.is_empty() {
            i = i.con_lista(clave, ids);
        }
    }
    Ok(como_orden(i, nombre, "candidatas", &l.total().to_string()))
}

fn paso_autorrevision(e: &Entorno<'_>, id: &str, linea: &str) -> Result<Informe, Informe> {
    git::traer(e.git, e.dir, autorrevision::NOMBRE)?;
    let quien = (e.quien)()?;
    let op = autorrevision::AnotarAutorrevision::nueva(id, &quien, linea, e.ahora);
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios => Ok(t),
        _ => Err(con_dueno(t, op.base.dueno.login())),
    }
}

/// Opcion de `pausa` con la nota de retomada (TASK-172a).
pub const OPCION_NOTA: &str = "--nota";

/// Opcion de `pausa` con el id de la sesion cuyo coste se registra
/// (TASK-172b).
pub const OPCION_SESION: &str = "--sesion";

/// Lo que lleva una `pausa` ademas del id.
#[derive(Debug, Clone, Copy, Default)]
pub struct OpcionesPausa<'a> {
    /// Nota de retomada, ya validada ([`nota_valida`]).
    pub nota: Option<&'a str>,
    /// Sesion de Claude Code cuyo coste se mide (sin validar: una que no
    /// vale no bloquea la pausa).
    pub sesion: Option<&'a str>,
    /// Carpeta de configuracion de Claude Code, donde estan las
    /// transcripciones (`CLAUDE_CONFIG_DIR` o `~/.claude`).
    pub claude: Option<&'a Path>,
}

/// `pausa TASK-NNN [--nota "<texto>"] [--sesion <id>]` (en cualquier orden)
/// o, con `reanudar`, `reanudar TASK-NNN`. Una nota vacia, con saltos de
/// linea, caracteres de control o `|`, o de mas de [`MOTIVO_MAX`]
/// caracteres, `uso motivo=nota-invalida`; una opcion sin valor,
/// `sin-nota` o `sin-sesion`; repetida o desconocida, `argumentos-de-mas`.
/// Nada se lee ni se escribe antes. `claude` es la carpeta de
/// configuracion de Claude Code.
pub fn orden_pausa(
    args: &[String],
    reanudar: bool,
    e: &Entorno<'_>,
    claude: Option<&Path>,
) -> Informe {
    let (nombre, m): (&str, &'static Texto) = if reanudar {
        (REANUDAR, &txt::USO_REANUDAR)
    } else {
        (PAUSA, &txt::USO_PAUSA)
    };
    let (id, resto) = match crate::tarea::id_primero(args) {
        Ok(par) => par,
        Err(motivo) => return uso(nombre, motivo, m),
    };
    let mut o = OpcionesPausa {
        claude,
        ..OpcionesPausa::default()
    };
    let mut resto = resto.iter();
    while let Some(opcion) = resto.next() {
        let (hueco, sin_valor) = match opcion.as_str() {
            OPCION_NOTA if !reanudar && o.nota.is_none() => (&mut o.nota, "sin-nota"),
            OPCION_SESION if !reanudar && o.sesion.is_none() => (&mut o.sesion, "sin-sesion"),
            _ => return uso(nombre, "argumentos-de-mas", m),
        };
        let Some(valor) = resto.next() else {
            return uso(nombre, sin_valor, m);
        };
        *hueco = Some(valor.as_str());
    }
    if o.nota.is_some_and(|n| !nota_valida(n)) {
        return uso(
            nombre,
            "nota-invalida",
            Mensaje::nuevo(&txt::NOTA_INVALIDA).con("max", MOTIVO_MAX.to_string()),
        );
    }
    pausa_en(e, id, reanudar, &o)
}

/// `liberar TASK-NNN` (sin `--json` ni `--confirmar so`, que quita
/// `lib.rs` y llega como `c`, TASK-291): [`dejar_en_con`].
pub fn orden_liberar(
    args: &[String],
    e: &Entorno<'_>,
    c: Option<&crate::presencia::Confirmacion<'_>>,
) -> Informe {
    let u = |motivo: &str| uso(LIBERAR, motivo, &txt::USO_LIBERAR);
    match crate::tarea::id_unico(args) {
        Ok(id) => dejar_en_con(e, id, None, c),
        Err(motivo) => u(motivo),
    }
}

/// `replanificar TASK-NNN` (sin `--json`, que quita `lib.rs`).
pub fn orden_replanificar(args: &[String], e: &Entorno<'_>) -> Informe {
    match crate::tarea::id_unico(args) {
        Ok(id) => replanificar_en(e, id),
        Err(motivo) => uso(REPLANIFICAR, motivo, &txt::USO_REPLANIFICAR),
    }
}

/// `replanificar` de la tarea `id` en el repo de `e` (TASK-234): como
/// `liberar`, `fetch` completo (exige red), quien la lanza, la operacion en
/// seco y el worktree de la tarea en este clon (con trabajo sin guardar o sin
/// publicar, `rechazada` sin escribir nada: [`git::worktree_publicado`], lo
/// que se perderia); despues la transaccion. Rama y worktree no se tocan: el
/// arreglo es `tc2 plan`, que rehace el plan sobre la tarea en diseno.
pub fn replanificar_en(e: &Entorno<'_>, id: &str) -> Informe {
    let i = match paso_replanificar(e, id) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, REPLANIFICAR, "id", id)
}

fn paso_replanificar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
    let g = e.git;
    git::traer(g, e.dir, REPLANIFICAR)?;
    let quien = (e.quien)()?;
    let vista = estado::leer(g, e.dir)?;
    let op = Replanificar::nueva(id, &quien, e.ahora);
    // En seco sobre lo leido: los rechazos, sin esperar al push.
    let cambia = match op.aplicar(&vista) {
        Ok(c) => !c.is_empty(),
        Err(f) => return Err(con_dueno(f.informe(REPLANIFICAR), op.base.dueno.login())),
    };
    if cambia && let Some(m) = git::worktree_publicado(g, e.dir, REPLANIFICAR, id)? {
        return Err(Informe::nuevo(REPLANIFICAR, Resultado::Rechazada)
            .con("motivo", m)
            .diagnostico(
                Mensaje::nuevo(&txt::SIN_PUBLICAR_REPLANIFICAR)
                    .con("id", id)
                    .con("que", m),
            ));
    }
    let t = crate::roadmap::transaccion_con_roadmap(g, e.dir, e.catalogo, &op);
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios => Ok(t.con("arreglo", format!("tc2 plan {id}"))),
        _ => Err(con_dueno(t, op.base.dueno.login())),
    }
}

/// Opcion de `dependencias` con una dependencia que se quita (repetible).
pub const OPCION_QUITAR: &str = "--quitar";

/// Opcion de `dependencias` con una dependencia que se pone (repetible).
pub const OPCION_PONER: &str = "--poner";

/// `dependencias TASK-NNN [--quitar TASK-AAA]... [--poner TASK-BBB]...`
/// (TASK-253, sin `--json`, que quita `lib.rs`): los argumentos antes de
/// nada (sin `--quitar` ni `--poner`, `uso motivo=sin-cambios-pedidos`; una
/// opcion sin valor, `sin-dependencia`; otra cosa, `argumentos-de-mas`).
/// Despues la persona, por terminal o confirmada ([`con_persona`]; sin
/// ella, `rechazada motivo=identidad rol=persona`, sin escribir; con `c`,
/// `--confirmar so` de TASK-291, que quita `lib.rs`, la version de la tarea
/// con [`dependencias::pedido`]) y la operacion en seco y publicada. Lo que
/// se avisa (una dependencia descartada) va en `avisos`.
pub fn orden_dependencias(
    args: &[String],
    e: &Entorno<'_>,
    avisos: &mut Vec<Mensaje>,
    c: Option<&crate::presencia::Confirmacion<'_>>,
) -> Informe {
    let u = |motivo: &str| uso(dependencias::NOMBRE, motivo, &txt::USO_DEPENDENCIAS);
    let (id, resto) = match crate::tarea::id_primero(args) {
        Ok(par) => par,
        Err(motivo) => return u(motivo),
    };
    let (mut quitar, mut poner) = (Vec::new(), Vec::new());
    let mut resto = resto.iter();
    while let Some(opcion) = resto.next() {
        let hueco = match opcion.as_str() {
            OPCION_QUITAR => &mut quitar,
            OPCION_PONER => &mut poner,
            _ => return u("argumentos-de-mas"),
        };
        match resto.next() {
            Some(valor) => hueco.push(valor.clone()),
            None => return u("sin-dependencia"),
        }
    }
    if quitar.is_empty() && poner.is_empty() {
        return u("sin-cambios-pedidos");
    }
    // La puerta de `start` es esta lista: un agente (o `tc2 auto`) no la
    // abre para si mismo. Sin variable de escape.
    let r = con_persona(
        e,
        (
            dependencias::NOMBRE,
            crate::presencia::Verbo::Dependencias,
            id,
        ),
        &txt::DEPENDENCIAS_SIN_PERSONA,
        (c, &dependencias::pedido(&quitar, &poner)),
        |quien, version| {
            let op = dependencias::CambiarDependencias::nueva(id, quien, &quitar, &poner, e.ahora)
                .con_version(version);
            let t = en_seco_y_publicada(e, &op)?;
            avisos.extend(crate::alta::aviso_descartadas(&op.descartadas()));
            Ok(t.con_lista("dependencias", op.resultantes()))
        },
    );
    let i = match r {
        Ok(i) | Err(i) => i,
    };
    let mut i = como_orden(i, dependencias::NOMBRE, "id", id);
    // Una dependencia que no existe es un fallo de la llamada, como en
    // `new` e `import`.
    crate::alta::referencia_a_uso(&mut i);
    i
}

/// La operacion `op` en seco sobre el estado leido (sus rechazos, sin
/// esperar al push) y despues por la transaccion con el `ROADMAP.md`: el
/// informe si sale `ok` o `sin-cambios`; si no, el rechazo (con su arreglo).
/// La de `dependencias`, `criterios` y `ronda-extra`.
fn en_seco_y_publicada(e: &Entorno<'_>, op: &dyn Operacion) -> Result<Informe, Informe> {
    let vista = estado::leer(e.git, e.dir)?;
    if let Err(f) = op.aplicar(&vista) {
        return Err(con_arreglo(f.informe(op.nombre())));
    }
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, op);
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios => Ok(t),
        _ => Err(con_arreglo(t)),
    }
}

/// Quien lanza `op` sobre la tarea `id` cuando solo puede ser la persona
/// (TASK-261, ADR F11-2: «por TTY o `--confirmar so`»), y `paso` con ella y
/// la version confirmada:
///
/// - Sin `c`: el remoto ([`git::traer`]) y la persona por terminal
///   ([`crate::identidad::exigir_persona`] con `sin_persona`); `paso` sin
///   version.
/// - Con `c` (`--confirmar so`), lo comun del camino confirmado
///   ([`previo_de_tarea`], TASK-265 y TASK-291): el cerrojo de la
///   confirmacion del usuario hasta el final, la version de la tarea con el
///   texto `nuevo` que se va a escribir ([`operacion::version_de_tarea`])
///   antes y despues de traer el remoto (si cambio, `version-cambiada` sin
///   gesto), el desafio de `verbo` y quien es tras el gesto (solo la
///   persona); despues, el remoto otra vez y `paso` con esa version, que la
///   operacion vuelve a comprobar al escribir.
fn con_persona(
    e: &Entorno<'_>,
    (op, verbo, id): (&str, crate::presencia::Verbo, &str),
    sin_persona: &'static Texto,
    (c, nuevo): (Option<&crate::presencia::Confirmacion<'_>>, &str),
    paso: impl FnOnce(&crate::identidad::Quien, Option<&str>) -> Result<Informe, Informe>,
) -> Result<Informe, Informe> {
    let Some(c) = c else {
        git::traer(e.git, e.dir, op)?;
        let quien = crate::identidad::exigir_persona(op, sin_persona, (e.quien)())?;
        return paso(&quien, None);
    };
    let previo = previo_de_tarea(e, (op, verbo, id), sin_persona, c, &|_, _| {
        Ok(nuevo.to_owned())
    })?;
    git::traer(e.git, e.dir, op)?;
    let version = version_de(&previo, op)?;
    paso(&previo.quien, Some(&version))
}

/// Lo comun del camino confirmado sobre la tarea `id`
/// ([`crate::presencia::previo_confirmado`], TASK-265; generalizado en
/// TASK-291 para `liberar`, `reasignar`, `dependencias` y `approve
/// --pedir-cambios`): la version de la tarea es la de su `tarea.md` con lo
/// que da `nuevo` sobre la vista ([`operacion::version_de_tarea`]), antes y
/// despues de traer el remoto (si cambio, `version-cambiada` sin gesto); con
/// `tras` (tras traer), `nuevo` puede ademas rechazar sin gesto lo que solo
/// se sabe con el remoto al dia (el `fuera-de-lista` de `reasignar`).
/// Despues, el desafio de `verbo` y quien es tras el gesto (solo la persona,
/// con `sin_persona`). El [`crate::presencia::Previo`] (con el cerrojo de la
/// confirmacion) se tiene hasta escribir.
pub(crate) fn previo_de_tarea(
    e: &Entorno<'_>,
    (op, verbo, id): (&str, crate::presencia::Verbo, &str),
    sin_persona: &'static Texto,
    c: &crate::presencia::Confirmacion<'_>,
    nuevo: &dyn Fn(&dyn Estado, bool) -> Result<String, Informe>,
) -> Result<crate::presencia::Previo, Informe> {
    let leer = |tras: bool| -> Result<Vec<Result<String, Informe>>, Informe> {
        let vista = estado::leer(e.git, e.dir)?;
        let md = vista
            .leer(&format!("{id}/tarea.md"))
            .map_err(|f| f.informe(op))?;
        let texto = nuevo(&vista, tras)?;
        Ok(vec![Ok(operacion::version_de_tarea(md.as_deref(), &texto))])
    };
    let traer = || git::traer(e.git, e.dir, op).map(|_| ());
    crate::presencia::previo_confirmado(c, (op, verbo, &[id]), sin_persona, &leer, &traer, &[])
        .map_err(|(_, i)| i)
}

/// La version confirmada de la unica tarea de `previo`; sin ella, `error`
/// de `op` (sin version no se escribe nada: falla cerrado).
pub(crate) fn version_de(previo: &crate::presencia::Previo, op: &str) -> Result<String, Informe> {
    previo
        .versiones
        .first()
        .map(|(_, v)| v.clone())
        .ok_or_else(|| Informe::nuevo(op, Resultado::Error))
}

/// Opcion de `criterios` con un criterio nuevo (repetible).
pub const OPCION_CRITERIO: &str = "--criterio";

/// `criterios TASK-NNN --criterio "<texto>"...` (TASK-261, criterio 1; sin
/// `--json` ni `--confirmar so`, que quita `lib.rs` y llega como `c`): los
/// argumentos antes de nada (sin `--criterio`, `uso motivo=sin-criterios`;
/// sin su valor, `sin-criterio`; otra cosa, `argumentos-de-mas`); despues la
/// persona ([`con_persona`]) y [`criterios::CambiarCriterios`] en seco y
/// publicada. Con la ronda de diseno abierta, la linea lleva
/// `arreglo=tc2 approve TASK-NNN --pedir-cambios`.
pub fn orden_criterios(
    args: &[String],
    e: &Entorno<'_>,
    c: Option<&crate::presencia::Confirmacion<'_>>,
) -> Informe {
    let u = |motivo: &str| uso(criterios::NOMBRE, motivo, &txt::USO_CRITERIOS);
    let (id, resto) = match crate::tarea::id_primero(args) {
        Ok(par) => par,
        Err(motivo) => return u(motivo),
    };
    let mut lista = Vec::new();
    let mut resto = resto.iter();
    while let Some(opcion) = resto.next() {
        if opcion != OPCION_CRITERIO {
            return u("argumentos-de-mas");
        }
        match resto.next() {
            Some(valor) => lista.push(valor.clone()),
            None => return u("sin-criterio"),
        }
    }
    if lista.is_empty() {
        return u("sin-criterios");
    }
    let nuevo = crate::tarea::lista_de_criterios(&lista);
    let r = con_persona(
        e,
        (criterios::NOMBRE, crate::presencia::Verbo::Criterios, id),
        &txt::CRITERIOS_SIN_PERSONA,
        (c, &nuevo),
        |quien, version| {
            let op =
                criterios::CambiarCriterios::nueva(id, quien, &lista, e.ahora).con_version(version);
            en_seco_y_publicada(e, &op)
        },
    );
    let i = match r {
        Ok(i) | Err(i) => i,
    };
    let i = como_orden(i, criterios::NOMBRE, "id", id);
    if i.valor("motivo") == Some(criterios::RONDA_ABIERTA) {
        i.con("arreglo", format!("tc2 approve {id} --pedir-cambios"))
    } else {
        i
    }
}

/// `ronda-extra TASK-NNN "<motivo>"` (TASK-261, criterio 2; sin `--json` ni
/// `--confirmar so`, que quita `lib.rs` y llega como `c`): los argumentos
/// antes de nada (sin motivo, `uso motivo=sin-motivo`; uno que no vale,
/// `motivo-invalido`; mas, `argumentos-de-mas`); despues la persona
/// ([`con_persona`]) y [`ronda_extra::AnotarRondaExtra`] en seco y publicada.
pub fn orden_ronda_extra(
    args: &[String],
    e: &Entorno<'_>,
    c: Option<&crate::presencia::Confirmacion<'_>>,
) -> Informe {
    let u = |motivo: &str| uso(ronda_extra::NOMBRE, motivo, &txt::USO_RONDA_EXTRA);
    let (id, motivo) = match crate::tarea::id_primero(args) {
        Err(motivo) => return u(motivo),
        Ok((_, [])) => return u("sin-motivo"),
        Ok((id, [m])) => (id, m.trim()),
        Ok(_) => return u("argumentos-de-mas"),
    };
    if !motivo_valido(motivo) {
        return uso(
            ronda_extra::NOMBRE,
            "motivo-invalido",
            Mensaje::nuevo(&txt::MOTIVO_RONDA_INVALIDO).con("max", MOTIVO_MAX.to_string()),
        );
    }
    let r = con_persona(
        e,
        (ronda_extra::NOMBRE, crate::presencia::Verbo::RondaExtra, id),
        &txt::RONDA_EXTRA_SIN_PERSONA,
        (c, motivo),
        |quien, version| {
            let op = ronda_extra::AnotarRondaExtra::nueva(id, quien, motivo, e.ahora)
                .con_version(version);
            en_seco_y_publicada(e, &op)
        },
    );
    let i = match r {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, ronda_extra::NOMBRE, "id", id)
}

/// `reasignar TASK-NNN <login>` (sin `--json` ni `--confirmar so`, que
/// quita `lib.rs` y llega como `c`, TASK-291). Sin login, `uso
/// motivo=sin-login`. Nada se lee ni se escribe antes. Solo la lanza una
/// persona, en su terminal o confirmada: la operacion rechaza al agente con
/// `requiere-persona` (TASK-286, N20 del ADR F11-2).
pub fn orden_reasignar(
    args: &[String],
    e: &Entorno<'_>,
    c: Option<&crate::presencia::Confirmacion<'_>>,
) -> Informe {
    let u = |motivo: &str| uso(REASIGNAR, motivo, &txt::USO_REASIGNAR);
    match crate::tarea::id_primero(args) {
        Err(motivo) => u(motivo),
        Ok((_, [])) => u("sin-login"),
        Ok((id, [login])) => dejar_en_con(e, id, Some(login), c),
        Ok(_) => u("argumentos-de-mas"),
    }
}

/// `liberar` (sin `destino`) o `reasignar` a `destino` de la tarea `id` en
/// el repo de `e`, por terminal ([`dejar_en_con`] sin confirmacion).
/// `reasignar` solo lo lanza una persona (TASK-286); el rechazo del agente
/// sale en seco, sin escribir.
pub fn dejar_en(e: &Entorno<'_>, id: &str, destino: Option<&str>) -> Informe {
    dejar_en_con(e, id, destino, None)
}

/// [`dejar_en`]; con `c` (`--confirmar so`, TASK-291), por el camino
/// confirmado ([`previo_de_tarea`]): la version de la tarea con
/// [`liberar::PEDIDO_LIBERAR`] o [`liberar::pedido_reasignar`] antes y
/// despues de traer el remoto, el destino en la lista tras traerlo
/// (`fuera-de-lista` sin gesto), el gesto y quien es (solo la persona);
/// despues, lo de siempre ([`paso_dejar`], con su `fetch`) con esa persona y
/// esa version, que la operacion vuelve a comprobar al escribir. Lo que
/// necesita saber quien es (`activa`, `requiere-persona`, `sin-publicar`)
/// sale tras el gesto, sin escribir.
pub fn dejar_en_con(
    e: &Entorno<'_>,
    id: &str,
    destino: Option<&str>,
    c: Option<&crate::presencia::Confirmacion<'_>>,
) -> Informe {
    let nombre = if destino.is_some() {
        REASIGNAR
    } else {
        LIBERAR
    };
    let r = match c {
        None => paso_dejar(e, id, destino, None),
        Some(c) => dejar_confirmado(e, id, destino, c),
    };
    let i = match r {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, nombre, "id", id)
}

fn dejar_confirmado(
    e: &Entorno<'_>,
    id: &str,
    destino: Option<&str>,
    c: &crate::presencia::Confirmacion<'_>,
) -> Result<Informe, Informe> {
    use crate::presencia::Verbo;
    let (nombre, verbo, sin_persona, pedido) = match destino {
        Some(l) => (
            REASIGNAR,
            Verbo::Reasignar,
            &txt::REASIGNAR_CONFIRMADO_SIN_PERSONA,
            liberar::pedido_reasignar(l),
        ),
        None => (
            LIBERAR,
            Verbo::Liberar,
            &txt::LIBERAR_SIN_PERSONA,
            liberar::PEDIDO_LIBERAR.to_owned(),
        ),
    };
    let previo = previo_de_tarea(e, (nombre, verbo, id), sin_persona, c, &|_, tras| {
        if tras && let Some(l) = destino {
            destino_de(e, l)?;
        }
        Ok(pedido.clone())
    })?;
    let version = version_de(&previo, nombre)?;
    let quien = previo.quien.clone();
    let confirmado = move || Ok(quien.clone());
    let e = Entorno {
        quien: &confirmado,
        ..*e
    };
    paso_dejar(&e, id, destino, Some(&version))
}

/// La persona de la lista de la base con ese login (sin distinguir
/// mayusculas); si no esta, `rechazada motivo=fuera-de-lista`.
fn destino_de(e: &Entorno<'_>, login: &str) -> Result<Asignado, Informe> {
    let personas = crate::identidad::personas_de_base(e.git, e.dir)?;
    personas
        .por_login(login)
        .and_then(|p| Asignado::persona(p.id, &p.login))
        .ok_or_else(|| {
            Informe::nuevo(REASIGNAR, Resultado::Rechazada)
                .con("motivo", "fuera-de-lista")
                .diagnostico(
                    Mensaje::nuevo(&txt::FUERA_DE_LISTA)
                        .con("login", crate::plataforma::errores::sanear(login))
                        .con("ruta", crate::plataforma::personas::RUTA)
                        .con("base", crate::config::BASE),
                )
        })
}

/// Umbral de dias sin actividad (clave `dias_sin_actividad` de la
/// configuracion de la base, D1a), con la politica de
/// [`crate::config::de_base_o_suelo`]: sin base o sin configuracion, el del
/// suelo (el de por defecto, [`DIAS_POR_DEFECTO`]); una configuracion que no
/// vale falla con su informe a nombre de `op` (M-4 de la ronda 1).
pub fn umbral_de_inactividad(g: &Git, dir: &Path, op: &str) -> Result<u64, Informe> {
    crate::config::de_base_o_suelo(g, dir, op).map(|c| u64::from(c.dias_sin_actividad))
}

/// Las dos operaciones, para tratarlas igual.
enum Dejada {
    Liberar(Liberar),
    Reasignar(Reasignar),
}

impl Dejada {
    fn op(&self) -> &dyn Operacion {
        match self {
            Self::Liberar(o) => o,
            Self::Reasignar(o) => o,
        }
    }

    fn dejar(&self) -> &Dejar {
        match self {
            Self::Liberar(o) => o.dejar(),
            Self::Reasignar(o) => o.dejar(),
        }
    }
}

fn paso_dejar(
    e: &Entorno<'_>,
    id: &str,
    destino: Option<&str>,
    version: Option<&str>,
) -> Result<Informe, Informe> {
    let g = e.git;
    let nombre = if destino.is_some() {
        REASIGNAR
    } else {
        LIBERAR
    };
    // Exige red: lo de ahora del remoto, tambien las ramas (la actividad de
    // la de la tarea y si el worktree esta publicado).
    let principal = git::traer(g, e.dir, nombre)?;
    let quien = (e.quien)()?;
    let a = destino.map(|l| destino_de(e, l)).transpose()?;
    let vista = estado::leer(g, e.dir)?;
    let actividad_rama = match estado::tarea_de(&vista, id).ok().and_then(|(t, _)| t.rama) {
        Some(rama) => git::fechas_de_ramas(g, &principal, nombre)?
            .get(&rama)
            .copied(),
        None => None,
    };
    let dias = umbral_de_inactividad(g, e.dir, nombre)?;
    // Si se la queda quien la lanza, su worktree sigue siendo suyo.
    let para_mi = a
        .as_ref()
        .is_some_and(|x| x.misma_persona(&quien.asignado()));
    let op = match a {
        Some(a) => Dejada::Reasignar(
            Reasignar::nueva(id, &quien, a, e.ahora, actividad_rama, dias).con_version(version),
        ),
        None => Dejada::Liberar(
            Liberar::nueva(id, &quien, e.ahora, actividad_rama, dias).con_version(version),
        ),
    };
    // En seco sobre lo leido: los rechazos, sin esperar al push.
    let cambia = match op.op().aplicar(&vista) {
        Ok(c) => !c.is_empty(),
        Err(f) => return Err(con_rechazo(f.informe(nombre), op.dejar())),
    };
    // El trabajo sin publicar del worktree de la tarea en este clon (D4):
    // antes de escribir nada.
    if cambia
        && !para_mi
        && let Some(m) = git::worktree_publicado(g, e.dir, nombre, id)?
    {
        return Err(Informe::nuevo(nombre, Resultado::Rechazada)
            .con("motivo", "sin-publicar")
            .con("worktree-motivo", m)
            .diagnostico(
                Mensaje::nuevo(&txt::SIN_PUBLICAR)
                    .con("id", id)
                    .con("que", m),
            ));
    }
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, op.op());
    match t.resultado {
        Resultado::Ok | Resultado::SinCambios => {
            let mut i = t;
            if let Some(x) = op.dejar().anterior() {
                i = i.con("asignado-anterior", x);
            }
            if let Some(l) = destino_de_op(&op) {
                i = i.con("asignado", l);
            }
            Ok(if para_mi {
                i
            } else {
                con_worktree(i, g, &principal, e.dir, id)
            })
        }
        _ => Err(con_rechazo(t, op.dejar())),
    }
}

/// Login de la persona a la que se reasigna.
fn destino_de_op(op: &Dejada) -> Option<String> {
    match op {
        Dejada::Reasignar(r) => r.destino().login().map(str::to_owned),
        Dejada::Liberar(_) => None,
    }
}

/// Un rechazo de `liberar` o `reasignar` con lo que sabe la operacion: quien
/// la lleva, los dias sin actividad y el umbral, o el arreglo de una tarea
/// de la 0.16.
fn con_rechazo(mut i: Informe, d: &Dejar) -> Informe {
    if i.resultado != Resultado::Rechazada {
        return i;
    }
    match i.valor("motivo") {
        Some("activa") => {
            if let Some(k) = d.activa() {
                i = i.con("dias", k.to_string());
            }
            i = i.con("umbral", d.umbral().to_string());
        }
        _ => i = con_arreglo(i),
    }
    if matches!(i.valor("motivo"), Some("activa" | "requiere-persona"))
        && let Some(l) = d.base.dueno.login()
    {
        i = i.con("asignado", l);
    }
    i
}

/// `descartar` de la tarea `id` con `motivo` (ya validado) en el repo de
/// `e`.
pub fn descartar_en(e: &Entorno<'_>, id: &str, motivo: &str) -> Informe {
    let i = match paso_descartar(e, id, motivo) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, DESCARTAR, "id", id)
}

/// `pausa` (o `reanudar`) de la tarea `id` en el repo de `e`; la pausa, con
/// lo de `o` (nota y sesion).
pub fn pausa_en(e: &Entorno<'_>, id: &str, reanudar: bool, o: &OpcionesPausa<'_>) -> Informe {
    let (nombre, paso) = if reanudar {
        (REANUDAR, paso_reanudar(e, id))
    } else {
        (PAUSA, paso_pausa(e, id, o))
    };
    let i = match paso {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, nombre, "id", id)
}

/// Mensaje del commit de trabajo de `tc2 pausa` (TASK-172a): reconocible en
/// la historia de la rama (y en `develop` si la plataforma no aplasta).
fn mensaje_de_trabajo(id: &str) -> String {
    format!("wip({id}): trabajo guardado por tc2 pausa")
}

/// El trabajo del worktree de la tarea que guardo `pausa` (TASK-172a).
struct Trabajo {
    /// SHA completo de la punta de la rama tras guardar.
    commit: String,
    /// Si hubo commit de trabajo (si no, el worktree ya estaba limpio).
    guardado: bool,
    /// Punta antes de guardar: la que vio la revision, si estaba en ella.
    antes: String,
    /// Como acabo el push de la rama.
    push: Informe,
    /// Bytes de stdout de `guardar` + `push` (F8-2 / D3a cifra 2).
    bytes_contrato: u64,
}

impl Trabajo {
    /// La linea de la pausa con `trabajo=guardado|limpio`, `trabajo-commit=`
    /// y el push ([`con_push`]); en revision y con commit nuevo,
    /// `revision=desfasada` y el commit revisado (`revisado=`).
    fn en(&self, i: Informe, en_revision: bool) -> Informe {
        let i = i
            .con("trabajo", if self.guardado { "guardado" } else { "limpio" })
            .con("trabajo-commit", corto(&self.commit));
        let mut i = con_push(i, &self.push, &self.commit);
        if self.guardado && en_revision {
            i = i
                .con("revision", "desfasada")
                .con("revisado", corto(&self.antes));
        }
        i
    }
}

/// El push de la rama de la tarea en la linea de `pausa` o `reanudar`:
/// `push=` ([`valor_push`]), `publicado=si|no` y, si fallo con motivo,
/// `push-motivo=`. Un push rechazado, denegado o con error no lo arregla un
/// reintento (sin force): si la orden habia salido bien, toma el resultado
/// del push (con su codigo de salida) y un diagnostico que dice que el
/// trabajo (`commit`) queda solo en este clon, con lo que diria `tc2 push`
/// (IMP-2 de la ronda 1). Sin red no cambia el resultado: lo publica la
/// siguiente `pausa` o `reanudar` con red.
fn con_push(i: Informe, push: &Informe, commit: &str) -> Informe {
    let publicado = push.resultado.es_exito();
    let mut i = i
        .con("push", valor_push(push.resultado))
        .con("publicado", if publicado { "si" } else { "no" });
    if let (false, Some(m)) = (publicado, push.valor("motivo")) {
        i = i.con("push-motivo", m);
    }
    if !publicado && push.resultado != Resultado::Sinred && i.resultado.es_exito() {
        i.resultado = push.resultado;
        i = i.diagnostico(
            Mensaje::nuevo(&txt::TRABAJO_SIN_PUBLICAR)
                .con("commit", corto(commit))
                .con_mensaje("causa", push.mensaje()),
        );
    }
    i
}

/// `push=` de la linea: `ok`, `al-dia`, `pendiente` (sin red: lo publica la
/// siguiente `pausa` o `reanudar` con red) o el resultado del fallo
/// (`rechazada`, `denegada`, `error`).
fn valor_push(r: Resultado) -> &'static str {
    match r {
        Resultado::Ok => "ok",
        Resultado::SinCambios => "al-dia",
        Resultado::Sinred => "pendiente",
        otro => otro.texto(),
    }
}

/// Guarda todo el trabajo del worktree `wt` en un commit de su rama
/// ([`git::guardar_todo`]) y la publica sin force ([`git::push`]). Un
/// rechazo de `guardar_todo` corta sin escribir nada; un push que falla no:
/// el commit queda en local y la fila se escribe igual (el plan ordena
/// commit, push y fila; quien reanude en otra copia falla cerrado sin el
/// commit, [`commit_disponible`]), pero la linea lo dice ([`con_push`]).
fn guardar_trabajo(g: &Git, wt: &Path, id: &str) -> Result<Trabajo, Informe> {
    let antes = git::commit_de(g, wt, PAUSA, "HEAD")?.unwrap_or_default();
    let guardado_i = git::guardar_todo(g, wt, &mensaje_de_trabajo(id));
    let guardado = match guardado_i.resultado {
        Resultado::Ok => true,
        Resultado::SinCambios => false,
        _ => return Err(guardado_i.renombrado(PAUSA)),
    };
    let commit = git::commit_de(g, wt, PAUSA, "HEAD")?.unwrap_or_default();
    let push = git::push(g, wt, &git::ESPERAS_PUSH);
    let bytes_contrato = guardado_i
        .bytes_stdout()
        .saturating_add(push.bytes_stdout());
    Ok(Trabajo {
        commit,
        guardado,
        antes,
        push,
        bytes_contrato,
    })
}

/// Lo que gasto la sesion `sesion` con la tarea `id` en curso hasta ahora
/// (TASK-172b), como [`Coste`] de la pausa; si no se puede medir, el
/// motivo. Lee la tarea del estado conocido y la transcripcion, antes de
/// la transaccion: la re-ejecucion de la pendiente no vuelve a medir.
fn medir_sesion(
    e: &Entorno<'_>,
    id: &str,
    sesion: &str,
    claude: Option<&Path>,
) -> Result<Coste, &'static str> {
    let vista = estado::leer(e.git, e.dir).map_err(|_| "sin-tarea")?;
    let (t, cuerpo) = estado::tarea_de(&vista, id).map_err(|_| "sin-tarea")?;
    let raiz = git::localizar_principal(e.git, e.dir).map_err(|_| "sin-raiz")?;
    let hasta_ms = i64::try_from(e.ahora)
        .unwrap_or(i64::MAX)
        .saturating_mul(1000);
    let uso = medir(&Medida {
        config: claude,
        sesion,
        cuerpo: &cuerpo,
        rama: t.rama.as_deref(),
        raiz: &raiz,
        hasta_ms,
    })?;
    Ok(Coste {
        sesion: sesion.to_owned(),
        fase: FASE_PAUSA.to_owned(),
        uso,
    })
}

/// El coste en la linea de una pausa que salio bien (o quedo pendiente):
/// `coste-sumado=<n>`, `coste-no-registrado=<motivo>` (medido, pero la
/// tabla no admite sumarlo) o `coste-no-medido=<motivo>`. Sin `--sesion`,
/// nada.
fn con_coste(
    i: Informe,
    medido: Option<&Result<Coste, &'static str>>,
    aplicado: Option<Aplicado>,
) -> Informe {
    if !i.resultado.es_exito() && i.resultado != Resultado::Sinred {
        return i;
    }
    match (medido, aplicado) {
        (Some(Err(m)), _) => {
            let motivo = if crate::metricas::motivo_sin_fuente(m) {
                crate::metricas::SIN_FUENTE
            } else {
                *m
            };
            i.con("coste-no-medido", motivo)
        }
        (Some(Ok(_)), Some(Aplicado::Sumado(n))) => i.con("coste-sumado", n.to_string()),
        (Some(Ok(_)), Some(Aplicado::Omitido(m))) => i.con("coste-no-registrado", m),
        _ => i,
    }
}

/// `pausa` (TASK-172a): con worktree de la tarea en este clon, primero la
/// pausa en seco sobre el estado conocido (sus rechazos, sin tocar nada),
/// despues el trabajo guardado y publicado, y por ultimo la fila con la
/// retomada (commit y nota) por la transaccion. Sin worktree, solo la fila.
/// Con `--sesion` (TASK-172b), antes de la transaccion se mide el coste
/// ([`medir_sesion`]) y la pausa lo registra; si no se puede, la pausa
/// sigue sin el ([`con_coste`]).
fn paso_pausa(e: &Entorno<'_>, id: &str, o: &OpcionesPausa<'_>) -> Result<Informe, Informe> {
    let g = e.git;
    let quien = (e.quien)()?;
    let wt = git::localizar_principal(g, e.dir)?
        .join(git::CARPETA_WORKTREES)
        .join(id);
    let mut trabajo = None;
    let mut en_revision = false;
    if wt.is_dir() {
        let vista = estado::leer(g, e.dir)?;
        let seco = Pausar::nueva(id, &quien, false, e.ahora);
        if let Err(f) = seco.aplicar(&vista) {
            return Err(con_dueno(f.informe(PAUSA), seco.base.dueno.login()));
        }
        en_revision = estado::tarea_de(&vista, id).is_ok_and(|(t, _)| t.estado == EN_REVISION);
        trabajo = Some(guardar_trabajo(g, &wt, id)?);
    }
    let medido = o.sesion.map(|s| medir_sesion(e, id, s, o.claude));
    let mut op = Pausar::nueva(id, &quien, false, e.ahora).con_retomada(Retomada {
        commit: trabajo.as_ref().map(|t| t.commit.clone()),
        nota: o.nota.map(str::to_owned),
    });
    if let Some(Ok(c)) = &medido {
        op = op.con_coste(c.clone());
    }
    if let Some(tr) = &trabajo {
        op = op.con_operaciones_git(tr.bytes_contrato);
    }
    let t = crate::roadmap::transaccion_con_roadmap(g, e.dir, e.catalogo, &op);
    let i = con_dueno(t, op.base.dueno.login());
    let i = con_coste(i, medido.as_ref(), op.aplicado());
    Ok(match &trabajo {
        Some(tr) => tr.en(i, en_revision),
        None => i,
    })
}

/// `reanudar` (TASK-172a): si la pausa dejo commit de trabajo, falla cerrado
/// antes de escribir si no esta ni en la rama local ni en `origin`
/// ([`commit_disponible`]); despues la fila por la transaccion y, levantada
/// una pausa, `fase=` y `nota=` en la linea, la rama y el worktree que
/// falten ([`git::reanudar`]) y el push pendiente de la rama.
fn paso_reanudar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
    let g = e.git;
    let quien = (e.quien)()?;
    // La pausa publicada mas reciente: otra persona puede reanudar en otro
    // clon. Sin red, lo ultimo traido.
    let (vista, _) = estado::leer_fresco(g, e.dir, e.ahora)?;
    let previa = estado::tarea_de(&vista, id)
        .ok()
        .filter(|(_, c)| c.en_pausa());
    let retomada = match previa.as_ref().map(|(_, c)| c.retomada()) {
        Some(Err(malo)) => {
            // MEN-1 de la ronda 1: sin un SHA no hay nada que comprobar en
            // origin; reanudar no sigue a ciegas.
            let malo: String = malo.chars().take(40).collect();
            return Err(Informe::nuevo(REANUDAR, Resultado::Rechazada)
                .con("motivo", "retomada-ilegible")
                .diagnostico(Mensaje::nuevo(&txt::RETOMADA_ILEGIBLE).con("commit", malo)));
        }
        Some(Ok(r)) => r.unwrap_or_default(),
        None => Retomada::default(),
    };
    let rama = previa.as_ref().and_then(|(t, _)| t.rama.clone());
    if let (Some(sha), Some(rama)) = (&retomada.commit, &rama) {
        commit_disponible(g, e.dir, rama, sha)?;
    }
    let op = Pausar::nueva(id, &quien, true, e.ahora);
    let t = crate::roadmap::transaccion_con_roadmap(g, e.dir, e.catalogo, &op);
    let mut i = con_dueno(t, op.base.dueno.login());
    // La pausa levantada: con `ok`, la que acaba de leer la transaccion (si
    // la pausa era una pendiente de este clon sin publicar, no estaba en lo
    // traido antes); `## Retomada` sigue tras la fila `reanudar`. Sin red,
    // la de antes.
    let levantada = match i.resultado {
        Resultado::Ok => estado::leer(g, e.dir)
            .ok()
            .and_then(|v| estado::tarea_de(&v, id).ok()),
        Resultado::Sinred => previa,
        _ => None,
    };
    let Some((t, c)) = levantada else {
        return Ok(i);
    };
    let retomada = c.retomada().ok().flatten().unwrap_or_default();
    let rama = t.rama.clone();
    i = i.con("fase", t.estado.as_str());
    if let Some(n) = &retomada.nota {
        i = i.con("nota", n.as_str());
    }
    // TASK-172b: el coste registrado, la misma cifra que lee el lote.
    let doc = Documento::Formato2(t, c);
    if let Some(n) = crate::metricas::fila("", &doc, &[]).tokens_total() {
        i = i.con("coste", n.to_string());
    }
    Ok(match (&retomada.commit, &rama) {
        (Some(sha), Some(rama)) => con_rama_recuperada(i, g, e.dir, id, (rama, sha)),
        _ => i,
    })
}

/// Falla cerrado si el commit de trabajo `sha` de la pausa no esta en la
/// rama local `rama` ni en `origin/<rama>` (TASK-172a): reanudar sin el
/// seguiria encima de un trabajo que no esta. Si esta en `origin` pero la
/// rama local existe sin el, tambien (`rama-local-atrasada`: lo trae `tc2
/// actualizar-rama`). Sin red y sin el commit en local, el `sinred` del
/// `fetch`. Nada se escribe.
fn commit_disponible(g: &Git, dir: &Path, rama: &str, sha: &str) -> Result<(), Informe> {
    let principal = git::localizar_principal(g, dir)?;
    let contiene = |referencia: &str| git::contiene(g, &principal, REANUDAR, sha, referencia);
    let local = format!("refs/heads/{rama}");
    if contiene(&local)? {
        return Ok(());
    }
    git::traer(g, dir, REANUDAR)?;
    let rechazo = |motivo: &str, m: &'static Texto| {
        Err(Informe::nuevo(REANUDAR, Resultado::Rechazada)
            .con("motivo", motivo)
            .con("commit", corto(sha))
            .diagnostico(
                Mensaje::nuevo(m)
                    .con("commit", corto(sha))
                    .con("rama", rama),
            ))
    };
    if !contiene(&format!("refs/remotes/{}/{rama}", git::REMOTO))? {
        return rechazo("commit-no-publicado", &txt::COMMIT_NO_PUBLICADO);
    }
    if git::commit_de(g, &principal, REANUDAR, &local)?.is_some() {
        return rechazo("rama-local-atrasada", &txt::RAMA_LOCAL_ATRASADA);
    }
    Ok(())
}

/// Tras reanudar una pausa con commit de trabajo: la rama y el worktree de
/// la tarea en este clon ([`git::reanudar`] crea lo que falte:
/// `worktree=recuperado`; si no puede, `worktree=no-recuperado` con
/// `worktree-motivo=`) y el push de la rama que quedo pendiente
/// ([`con_push`], con el commit de trabajo `sha`).
fn con_rama_recuperada(
    i: Informe,
    g: &Git,
    dir: &Path,
    id: &str,
    (rama, sha): (&str, &str),
) -> Informe {
    let no_recuperado = |i: Informe, motivo: &str| {
        i.con("worktree", "no-recuperado")
            .con("worktree-motivo", motivo)
    };
    let Some((tipo, slug)) = git::partes_de_rama(id, rama) else {
        return no_recuperado(i, "rama-invalida");
    };
    let r = git::reanudar(g, dir, id, &tipo, &slug);
    let i = match r.resultado {
        Resultado::Ok => i.con("worktree", "recuperado"),
        Resultado::SinCambios => i,
        _ => {
            let motivo = r.valor("motivo").unwrap_or("error").to_owned();
            return no_recuperado(i, &motivo);
        }
    };
    match git::localizar_principal(g, dir) {
        Ok(p) => {
            let wt = p.join(git::CARPETA_WORKTREES).join(id);
            con_push(i, &git::push(g, &wt, &git::ESPERAS_PUSH), sha)
        }
        Err(_) => i,
    }
}

fn paso_descartar(e: &Entorno<'_>, id: &str, motivo: &str) -> Result<Informe, Informe> {
    let g = e.git;
    // Exige red (D4): lo de ahora del remoto, tambien las ramas, para saber
    // si la de la tarea esta publicada antes de quitar su worktree.
    let principal = git::traer(g, e.dir, DESCARTAR)?;
    let quien = (e.quien)()?;
    let op = Descartar::nueva(id, &quien, motivo, e.ahora);
    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
    match t.resultado {
        // Publicado, o ya descartada (repetir termina de quitar el worktree).
        Resultado::Ok | Resultado::SinCambios => Ok(con_worktree(t, g, &principal, e.dir, id)),
        _ => Err(con_dueno(t, op.base.dueno.login())),
    }
}

/// Tras el descarte, el worktree de la tarea (D3): `worktree=quitado`,
/// `ninguno` (no habia) o `conservado` con `worktree-motivo=` (cambios sin
/// guardar, commits sin publicar, HEAD suelto, lanzado desde dentro o un
/// fallo de git). La rama, local y remota, sigue.
pub(crate) fn con_worktree(i: Informe, g: &Git, principal: &Path, dir: &Path, id: &str) -> Informe {
    let wt = principal.join(git::CARPETA_WORKTREES).join(id);
    if dentro_de(dir, &wt) {
        return i
            .con("worktree", "conservado")
            .con("worktree-motivo", "en-uso");
    }
    let q = git::quitar_worktree(g, principal, id);
    match q.resultado {
        Resultado::Ok => i.con("worktree", "quitado"),
        Resultado::SinCambios => i.con("worktree", "ninguno"),
        _ => {
            let motivo = q.valor("motivo").unwrap_or("error").to_owned();
            i.con("worktree", "conservado")
                .con("worktree-motivo", motivo)
        }
    }
}

/// Si `dir` esta dentro de `wt` (o es el): quitarlo dejaria la orden sin
/// carpeta.
fn dentro_de(dir: &Path, wt: &Path) -> bool {
    match (std::fs::canonicalize(dir), std::fs::canonicalize(wt)) {
        (Ok(d), Ok(w)) => d.starts_with(w),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{cuenta, sin_catalogo};
    use crate::git::prueba::{Carpeta, R, aislar, carpeta, entorno, sh};
    use crate::identidad::Quien;
    use std::path::PathBuf;

    const PERSONAS: &str =
        "---\npersonas:\n  - {id: 1001, login: \"ana\"}\n  - {id: 1002, login: \"beto\"}\n";

    const DIA: u64 = 86_400;

    fn persona(id: u64, login: &str) -> Quien {
        Quien::Persona(cuenta(id, login))
    }

    /// Escenario git de los dos tests: un bare `remoto.git` y su clon.
    struct Repo {
        _borrar: Carpeta,
        raiz: PathBuf,
        clon: PathBuf,
        git: Git,
    }

    /// Monta en `tc2-tests/{nombre}-{pid}` un clon de `develop` con un
    /// primer commit de `ficheros` (ruta relativa, contenido), crea `ramas`
    /// en ese commit y publica `develop` y `ramas` en `origin` (el bare).
    fn repo_con_remoto(nombre: &str, ficheros: &[(&str, &str)], ramas: &[&str]) -> R<Repo> {
        let borrar = carpeta(nombre)?;
        let raiz = borrar.to_path_buf();
        aislar(&raiz)?;
        sh(
            &raiz,
            &raiz,
            &["init", "-q", "--bare", "-b", "develop", "remoto.git"],
        )?;
        sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "clon"])?;
        let (bare, clon) = (raiz.join("remoto.git"), raiz.join("clon"));
        for (ruta, contenido) in ficheros {
            let ruta = clon.join(ruta);
            if let Some(padre) = ruta.parent() {
                std::fs::create_dir_all(padre)?;
            }
            std::fs::write(ruta, contenido)?;
        }
        sh(&raiz, &clon, &["add", "."])?;
        sh(&raiz, &clon, &["commit", "-q", "-m", "inicial"])?;
        for rama in ramas {
            sh(&raiz, &clon, &["branch", rama])?;
        }
        let url = bare.to_str().ok_or("ruta no UTF-8")?;
        sh(&raiz, &clon, &["remote", "add", "origin", url])?;
        let mut push = vec!["push", "-q", "origin", "develop"];
        push.extend_from_slice(ramas);
        sh(&raiz, &clon, &push)?;
        sh(&raiz, &clon, &["fetch", "-q", "origin"])?;
        let git = Git::nuevo().con_entorno(entorno(&raiz));
        Ok(Repo {
            _borrar: borrar,
            raiz,
            clon,
            git,
        })
    }

    /// M-2 de la ronda 1: quien se reasigna a si misma la tarea de otra
    /// persona (inactiva, en un terminal) se la queda con su worktree de
    /// este clon: no se rechaza `sin-publicar` aunque tenga trabajo sin
    /// publicar (`&& !para_mi`) ni se intenta quitar (`if para_mi`).
    #[test]
    fn reasignarse_a_si_misma_no_toca_su_worktree() -> R<()> {
        let Repo {
            _borrar,
            clon,
            git: g,
            ..
        } = repo_con_remoto(
            "ciclo-para-mi",
            &[(crate::plataforma::personas::RUTA, PERSONAS)],
            &["main"],
        )?;
        // TASK-001, de beto y empezada en este clon.
        let entrada = crate::alta::entrada_de_args(&["Uno".to_owned()]).map_err(|i| i.linea())?;
        let alta = crate::alta::Alta::con_entrada(entrada);
        let c = estado::Contexto::nuevo(&g, &clon, &sin_catalogo, None);
        let i = estado::transaccion(&c, &alta);
        assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
        let ahora = crate::fecha::ahora();
        let beto = || -> Result<Quien, Informe> { Ok(persona(1002, "beto")) };
        let e = Entorno {
            dir: &clon,
            git: &g,
            quien: &beto,
            catalogo: &sin_catalogo,
            ahora,
        };
        let i = crate::toma::start_en(&e, "TASK-001");
        assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
        // Trabajo sin publicar en el worktree.
        let wt = clon.join(git::CARPETA_WORKTREES).join("TASK-001");
        std::fs::write(wt.join("a-medias.txt"), "a medias\n")?;
        // Ana, en un terminal y pasado el umbral, se la reasigna a si misma.
        let ana = || -> Result<Quien, Informe> { Ok(persona(1001, "ana")) };
        let e = Entorno {
            quien: &ana,
            ahora: ahora + 30 * DIA,
            ..e
        };
        let i = dejar_en(&e, "TASK-001", Some("ana"));
        assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
        assert_eq!(i.valor("asignado"), Some("ana"), "{}", i.linea());
        assert_eq!(i.valor("asignado-anterior"), Some("beto"), "{}", i.linea());
        assert_eq!(i.valor("worktree"), None, "{}", i.linea());
        assert!(wt.join("a-medias.txt").is_file());
        Ok(())
    }

    /// M-4 de la ronda 1: sin configuracion, el umbral de por defecto; con
    /// una que no vale, el rechazo de la configuracion a nombre de la orden
    /// (no el de por defecto en silencio); con una valida, su valor.
    #[test]
    fn umbral_sin_config_invalida_o_valida() -> R<()> {
        let Repo {
            _borrar,
            raiz,
            clon,
            git: g,
        } = repo_con_remoto("ciclo-umbral", &[("README.md", "linea 1\n")], &[])?;
        assert_eq!(
            umbral_de_inactividad(&g, &clon, LIBERAR).map_err(|i| i.linea()),
            Ok(DIAS_POR_DEFECTO)
        );
        let publicar = |texto: &str| -> R<()> {
            std::fs::create_dir_all(clon.join(".taskcode"))?;
            std::fs::write(clon.join(crate::config::RUTA), texto)?;
            sh(&raiz, &clon, &["add", "."])?;
            sh(&raiz, &clon, &["commit", "-q", "-m", "config"])?;
            sh(&raiz, &clon, &["push", "-q", "origin", "develop"])?;
            sh(&raiz, &clon, &["fetch", "-q", "origin"])?;
            Ok(())
        };
        publicar("---\nformato: 2\ndias_sin_actividad: 0\n")?;
        let i = umbral_de_inactividad(&g, &clon, REASIGNAR)
            .err()
            .ok_or("acepto 0")?;
        assert_eq!(i.comando, REASIGNAR, "{}", i.linea());
        assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
        assert!(
            !matches!(i.valor("motivo"), None | Some("sin-base" | "sin-config")),
            "{}",
            i.linea()
        );
        publicar("---\nformato: 2\ndias_sin_actividad: 3\n")?;
        assert_eq!(
            umbral_de_inactividad(&g, &clon, LIBERAR).map_err(|i| i.linea()),
            Ok(3)
        );
        Ok(())
    }

    /// TASK-151 (4D-02): el rechazo `formato-1` de `liberar` lleva el
    /// arreglo comun ([`con_arreglo`]).
    #[test]
    fn liberar_una_tarea_de_la_016_dice_el_arreglo() {
        let op = Liberar::nueva("TASK-001", &persona(1001, "ana"), 0, None, 3);
        let r = Informe::nuevo(LIBERAR, Resultado::Rechazada).con("motivo", "formato-1");
        assert_eq!(
            con_rechazo(r, op.dejar()).linea(),
            "liberar rechazada motivo=formato-1 arreglo=tc2%20actualizar"
        );
    }
}
