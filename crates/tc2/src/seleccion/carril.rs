//! `tc2 carril [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN]`
//! (TASK-180a): el carril efectivo de un cambio, lo que publica el check
//! `carril` en CI (ADR F1-5 y F1-10, decision 1).
//!
//! Las rutas se leen como en `tc2 revisoras` ([`super::orden::rutas_de`]);
//! en CI, del `git diff --name-only -z --no-renames base...head` sobre el
//! checkout de la base. La politica (`rutas_carril`) es siempre la de
//! `origin/develop` ([`crate::config::BASE`]), tambien en un PR contra `main`: sin base o sin configuracion, el suelo; una
//! configuracion que no vale **falla cerrado** con su informe (F1-10,
//! decision 2), y el check sale en rojo.
//!
//! El carril efectivo es el mayor entre el minimo por las rutas
//! ([`crate::carril::minimo`]) y, con `--tarea`, el de la tarea en la rama de
//! estado ([`super::orden::de_tarea`]: el declarado por el tipo y el
//! congelado; de una tarea troceada, el mayor de sus partes, que comparten
//! su rama). Sin rutas ni tarea, funcionalidad. Una tarea que no se lee no
//! para la orden: sale el aviso `tarea-no-leida:<motivo>`.
//!
//! Linea: `carril ok carril=<c> minimo=<c|ninguno> declarado=<c|ninguno>
//! [ruta=<la que da el minimo>] avisos=<...>`. Imponer las puertas del carril
//! es de TASK-180b.

use std::path::Path;

use crate::carril::{self, Carril};
use crate::contrato::{Informe, Resultado, valor_de};
use crate::git::Git;
use crate::i18n::catalogo::seleccion as txt;

/// Nombre de la orden.
pub const NOMBRE: &str = "carril";

/// Lo que no se sabe (sin minimo o sin tarea) en la linea.
const NINGUNO: &str = "ninguno";

/// Puertos de la orden.
pub struct Entorno<'a> {
    /// Carpeta del repo (el checkout de la base en CI).
    pub dir: &'a Path,
    /// Puerto Git.
    pub git: &'a Git,
    /// Lee la entrada estandar (para `--rutas -`) con tope.
    pub stdin: &'a dyn Fn() -> std::io::Result<Option<String>>,
}

#[derive(Default)]
struct Args {
    rutas: Option<String>,
    nul: bool,
    tarea: Option<String>,
}

fn uso(motivo: &str) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(&txt::USO_CARRIL)
}

fn args(a: &[String]) -> Result<Args, Informe> {
    let mut r = Args::default();
    let mut it = a.iter();
    while let Some(x) = it.next() {
        match x.as_str() {
            "--rutas" if r.rutas.is_none() => r.rutas = Some(valor_de(&mut it, uso)?),
            "--nul" if !r.nul => r.nul = true,
            "--tarea" if r.tarea.is_none() => {
                let v = valor_de(&mut it, uso)?;
                if !crate::tarea::id_valido(&v) {
                    return Err(uso("id-invalido"));
                }
                r.tarea = Some(v);
            }
            _ => return Err(uso("argumento-desconocido")),
        }
    }
    Ok(r)
}

/// `carril ...` (sin `--json`, que quita `lib.rs`).
pub fn orden(a: &[String], e: &Entorno<'_>) -> Informe {
    match paso(a, e) {
        Ok(i) | Err(i) => i,
    }
}

fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
    let a = args(a)?;
    let Some(r) = a.rutas.as_deref() else {
        return Err(uso("sin-rutas"));
    };
    let rutas = super::orden::rutas_de(NOMBRE, r, a.nul, e.stdin)?;
    let config = crate::config::de_base_o_suelo(e.git, e.dir, NOMBRE)?;
    let minimo = match carril::minimo(&rutas, &config) {
        Ok(m) => Some(m),
        Err("sin-ficheros") => None,
        Err(motivo) => {
            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                .con("motivo", motivo)
                .diagnostico(&txt::CARRIL_RUTA_INVALIDA));
        }
    };
    let mut avisos = Vec::new();
    let declarado = a.tarea.as_deref().and_then(|id| match declarado_de(e, id) {
        Ok(c) => Some(c),
        Err(m) => {
            avisos.push(format!("tarea-no-leida:{m}"));
            None
        }
    });
    let efectivo = match (declarado, minimo.as_ref().map(|m| m.0)) {
        (Some(d), Some(m)) => carril::efectivo(d, m),
        (Some(c), None) | (None, Some(c)) => c,
        (None, None) => Carril::Funcionalidad,
    };
    let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("carril", efectivo.nombre())
        .con("minimo", minimo.as_ref().map_or(NINGUNO, |m| m.0.nombre()))
        .con("declarado", declarado.map_or(NINGUNO, Carril::nombre));
    if let Some((_, ruta)) = &minimo {
        i = i.con("ruta", ruta.as_str());
    }
    Ok(i.con_lista("avisos", avisos))
}

/// El carril de la tarea `id` en la rama de estado. Una tarea troceada ya no
/// esta y sus partes (`TASK-NNNa`, `TASK-NNNb`...) comparten su rama, que es
/// de la que sale el id en CI: entonces, el mayor de las partes. Sin tarea
/// ni partes, el motivo de no leer `id`.
fn declarado_de(e: &Entorno<'_>, id: &str) -> Result<Carril, String> {
    let de = |id: &str| {
        super::orden::tarea_de_estado(e.git, e.dir, id)
            .map(|(t, c)| super::orden::de_tarea(&t, &c).0)
    };
    let motivo = match de(id) {
        Ok(c) => return Ok(c),
        Err(m) => m,
    };
    if id.ends_with(|c: char| c.is_ascii_lowercase()) {
        return Err(motivo);
    }
    ('a'..='z')
        .map_while(|l| de(&format!("{id}{l}")).ok())
        .max()
        .ok_or(motivo)
}
