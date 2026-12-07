//! Soporte comun de los tests unitarios de las operaciones sobre la rama de
//! estado (A8-18): el doble [`EnMemoria`] y los ayudantes para montarlo y
//! leer lo que devuelve una operacion, el catalogo vacio de los escenarios
//! con git real (4D-30), y el instante fijo, la persona de los escenarios, el
//! `tarea.md` de partida y la fila de transicion que anade una operacion
//! (A7-04; aqui desde 4D-31, antes en `ciclo::prueba`), y un informe de
//! revision IA guardado (TASK-055c).

use std::collections::BTreeMap;

use super::{Cambio, Estado, Fallo, Operacion};
use crate::hallazgos::{Dictamen, InformeTarea};
use crate::identidad::{Cuenta, Quien};
use crate::plataforma::Proveedor;
use crate::revision::GuardarRevision;
use crate::tarea::{Asignado, Cuerpo, DESCARTADA, Tarea};

/// Catalogo de anotaciones que no reconoce ninguna.
pub(crate) fn sin_catalogo(_: &str) -> Option<Box<dyn Operacion>> {
    None
}

/// 2026-11-17T10:20:30Z.
pub(crate) const AHORA: u64 = 1_794_910_830;

/// Cuenta de GitHub con ese id y login.
pub(crate) fn cuenta(id: u64, login: &str) -> Cuenta {
    Cuenta {
        proveedor: Proveedor::GitHub,
        id,
        login: login.to_owned(),
    }
}

/// Ana desde su agente (sin terminal).
pub(crate) fn ana() -> Quien {
    Quien::Agente(cuenta(7, "ana"))
}

/// Lo que cambia entre los `tarea.md` de partida de cada modulo.
#[derive(Default)]
pub(crate) struct Extra {
    /// `plan_aprobado: true`.
    pub(crate) plan_aprobado: bool,
    /// Una fila de transicion `start` de hace tantos segundos (respecto a
    /// [`AHORA`]); sin ella, la tabla de transiciones queda vacia.
    pub(crate) hace: Option<u64>,
}

/// Un `tarea.md` con ese estado y asignado, su rama y lo que diga `extra`.
/// Una descartada lleva el motivo `el de entonces`.
pub(crate) fn md(id: &str, estado: &str, asignado: Option<Asignado>, extra: Extra) -> String {
    let mut t = Tarea::nueva(id, &format!("Tarea {id}"), "2026-11-01");
    t.estado = estado.to_owned();
    if estado == DESCARTADA {
        t.motivo = Some("el de entonces".to_owned());
    }
    t.plan_aprobado = extra.plan_aprobado;
    t.asignado_a = asignado;
    t.rama = Some(crate::alta::rama_de(id, &t.tipo, &t.titulo));
    let fila = extra.hace.map_or_else(String::new, |hace| {
        format!(
            "| {} | start | manual | persona | 0.1 |\n",
            crate::fecha::instante(AHORA - hace)
        )
    });
    t.escribir(&Cuerpo::plantilla()) + &fila
}

/// La fila de transicion de `fase` que anade `por` en [`AHORA`].
pub(crate) fn fila(fase: &str, por: &str) -> String {
    format!(
        "| 2026-11-17T10:20:30Z | {fase} | manual | {por} | {} |\n",
        crate::VERSION
    )
}

/// El informe en verde, sin hallazgos, de la ronda `ronda` de la tarea `id`
/// sobre el commit de 40 caracteres `c` (TASK-055c).
pub(crate) fn informe(id: &str, c: char, ronda: u32) -> InformeTarea {
    InformeTarea::nuevo(
        id,
        (1, &c.to_string().repeat(40), ronda),
        ("success", Dictamen::Verde),
        "r",
        Vec::new(),
    )
}

/// El JSON y el `.md` de [`informe`] con sus rutas, como los publica
/// [`GuardarRevision`] (Ana).
pub(crate) fn guardado(id: &str, c: char, ronda: u32) -> [(String, String); 2] {
    GuardarRevision::nueva(id, &ana(), &informe(id, c, ronda))
        .ficheros()
        .map(|(r, t)| (r, t.to_owned()))
}

/// Estado en memoria: ruta -> contenido.
pub(crate) struct EnMemoria(pub(crate) BTreeMap<String, String>);

impl EnMemoria {
    /// Estado con los ficheros dados por su ruta.
    pub(crate) fn de_rutas(ficheros: &[(&str, String)]) -> Self {
        EnMemoria(
            ficheros
                .iter()
                .map(|(r, t)| ((*r).to_owned(), t.clone()))
                .collect(),
        )
    }
}

impl Estado for EnMemoria {
    fn rutas(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }
    fn leer(&self, ruta: &str) -> Result<Option<String>, Fallo> {
        Ok(self.0.get(ruta).cloned())
    }
}

/// Estado con cada tarea guardada en `{id}/tarea.md`.
pub(crate) fn estado(tareas: &[(&str, String)]) -> EnMemoria {
    EnMemoria(
        tareas
            .iter()
            .map(|(id, t)| (format!("{id}/tarea.md"), t.clone()))
            .collect(),
    )
}

/// Motivo del rechazo, si la operacion se rechazo.
pub(crate) fn motivo(r: &Result<Vec<Cambio>, Fallo>) -> Option<&str> {
    match r {
        Err(Fallo::Rechazada { motivo, .. }) => Some(motivo),
        _ => None,
    }
}

/// Contenido del unico cambio, o el resultado en `Debug` si no es uno.
pub(crate) fn texto(r: &Result<Vec<Cambio>, Fallo>) -> String {
    match r.as_deref() {
        Ok([c]) => c.contenido.clone(),
        otro => format!("{otro:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// El `tarea.md` de partida: una descartada lleva siempre el motivo
    /// `el de entonces` (un solo literal en los dos modulos, A7-04); `extra`
    /// solo cambia `plan_aprobado` y la fila de transicion.
    #[test]
    fn md_de_partida() {
        let liberar = Extra {
            plan_aprobado: true,
            hace: Some(0),
        };
        for extra in [Extra::default(), liberar] {
            let (aprobado, con_fila) = (extra.plan_aprobado, extra.hace.is_some());
            let t = md("TASK-001", DESCARTADA, None, extra);
            assert!(t.contains("\nmotivo: \"el de entonces\"\n"), "{t}");
            assert!(t.contains(&format!("\nplan_aprobado: {aprobado}\n")), "{t}");
            assert_eq!(
                t.ends_with("| start | manual | persona | 0.1 |\n"),
                con_fila
            );
        }
        let t = md("TASK-001", "planificada", None, Extra::default());
        assert!(t.contains("\nmotivo: null\n"), "{t}");
    }
}
