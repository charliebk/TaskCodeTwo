//! `tc2 espejo [--json]` (F8-4, TASK-061c): copia el texto de `board` en un
//! unico issue de la plataforma, «Tablero de TaskCode», para quien sigue el
//! proyecto desde la web.
//!
//! Es opcional y la lanza una persona desde su terminal, con su token
//! (`TC2_TOKEN_PERSONA`): sin clave de configuracion ni hooks. Lee el estado
//! como `board` (trae antes la rama de estado) y escribe solo en la
//! plataforma, con [`crate::plataforma::Plataforma::espejo_tablero`]: no toca
//! la rama de estado ni `tareas/`, y lo leido del issue no vuelve al estado
//! (una edicion hecha en la web se sobrescribe).
//!
//! El cuerpo sale de [`tablero::cuerpo_espejo`], sin hora ni marcas de
//! inactividad: el mismo estado da los mismos bytes y el issue no se
//! reescribe. Va en el idioma de quien la lanza (decision de la persona en el
//! plan); el issue se busca por la marca, no por el titulo. Si no se pueden
//! leer los PR, falla sin escribir: el cuerpo no alterna entre con y sin
//! columna de PR. Si no se pudo traer la rama de estado (sin red, `origin`
//! que no responde o que ya no la tiene), tambien: `espejo rechazada motivo=sin-frescura` con
//! `remoto=` y `sincronizado=`, sin hablar con la plataforma, para no pisar
//! con un tablero viejo el que otra persona ya publico (ronda 1 de TASK-061c,
//! decision de la persona).
//!
//! Linea: `espejo <resultado> issue=N [actualizado=si] [duplicados=M]
//! commit=<12>`.

use crate::Salida;
use crate::contrato::{Informe, Resultado};
use crate::i18n::catalogo::tablero as txt;
use crate::i18n::{Idioma, Mensaje};
use crate::plataforma::Rol;
use crate::tablero::{self, Consulta, Entorno};

/// Nombre de la orden.
pub const NOMBRE: &str = "espejo";

/// `espejo [--json]` (sin `--json`, que quita `lib.rs`).
pub fn orden(args: &[String], json: bool, idioma: Idioma, e: &Entorno<'_>) -> Salida {
    if !args.is_empty() {
        return Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", "argumentos")
            .diagnostico(&txt::USO_ESPEJO)
            .salida_en(json, idioma);
    }
    match escribir(e, idioma) {
        Ok(i) | Err(Fallo::Informe(i)) => i.salida_en(json, idioma),
        Err(Fallo::SinFrescura(i, aviso)) => i.salida_en(json, idioma).con_avisos(
            &tablero::textos(
                std::slice::from_ref(&aviso),
                crate::idioma_de_avisos(json, idioma),
            ),
            json,
        ),
    }
}

/// Por que no se escribe.
enum Fallo {
    /// El informe del fallo.
    Informe(Informe),
    /// La rama de estado no se pudo traer: el informe y el aviso de
    /// frescura para stderr.
    SinFrescura(Informe, Mensaje),
}

impl From<Informe> for Fallo {
    fn from(i: Informe) -> Self {
        Self::Informe(i)
    }
}

/// Lee, compone y escribe.
fn escribir(e: &Entorno<'_>, idioma: Idioma) -> Result<Informe, Fallo> {
    // El estado primero: sin rama de estado no se habla con nadie.
    let l = tablero::tablero_en(e.git, e.dir, NOMBRE, false)?;
    // Sin el estado recien traido no se escribe (ni se habla con la
    // plataforma): el issue quedaria por detras del que ya publico otro.
    if let Some(aviso) = l.frescura.aviso(l.ahora) {
        let i = Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "sin-frescura")
            .diagnostico(&txt::ESPEJO_SIN_FRESCURA);
        return Err(Fallo::SinFrescura(l.frescura.anotar(i), aviso));
    }
    let c = (e.conectar)(&l.personas).map_err(|c| match c {
        Consulta::NoConfigurada => Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "plataforma")
            .diagnostico(&txt::ESPEJO_SIN_PLATAFORMA),
        // TASK-191: la clave esta; lo que falta es declarar el host.
        Consulta::ApiOtroHost => Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "plataforma")
            .con("causa", "api-otro-host")
            .diagnostico(&txt::ESPEJO_API_OTRO_HOST),
        _ => sin_persona(),
    })?;
    // Solo la persona: el agente no escribe en la plataforma en su nombre.
    if c.rol != Rol::Persona {
        return Err(sin_persona().into());
    }
    let prs = c
        .plataforma
        .prs_abiertos(c.rol)
        .map_err(|i| i.renombrado(NOMBRE))?;
    let cuerpo = tablero::cuerpo_espejo(&l.tablero, &Consulta::Hecha(prs), idioma);
    let titulo = Mensaje::nuevo(&txt::TITULO_ESPEJO).texto(idioma);
    let i = c
        .plataforma
        .espejo_tablero(&titulo, &cuerpo)
        .renombrado(NOMBRE);
    Ok(if i.resultado.es_exito() {
        i.con("commit", l.tablero.commit.clone())
    } else {
        i
    })
}

fn sin_persona() -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "identidad")
        .diagnostico(&txt::ESPEJO_SIN_PERSONA)
}
