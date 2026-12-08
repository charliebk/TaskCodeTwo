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
//! columna de PR.
//!
//! Linea: `espejo <resultado> issue=N [actualizado=si] [duplicados=M]
//! commit=<12>`; la frescura de la lectura, como aviso en stderr.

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
    let (i, aviso) = match escribir(e, idioma) {
        Ok(par) => par,
        Err(i) => (i, None),
    };
    let mut s = i.salida_en(json, idioma);
    if let Some(m) = aviso {
        s.stderr.push_str(&tablero::lineas(&[m], idioma));
    }
    s
}

/// Lee, compone y escribe: el informe y el aviso de frescura, si lo hay.
fn escribir(e: &Entorno<'_>, idioma: Idioma) -> Result<(Informe, Option<Mensaje>), Informe> {
    // El estado primero: sin rama de estado no se habla con nadie.
    let l = tablero::tablero_en(e.git, e.dir, NOMBRE, false)?;
    let c = (e.conectar)(&l.personas).map_err(|c| match c {
        Consulta::NoConfigurada => Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "plataforma")
            .diagnostico(&txt::ESPEJO_SIN_PLATAFORMA),
        _ => sin_persona(),
    })?;
    // Solo la persona: el agente no escribe en la plataforma en su nombre.
    if c.rol != Rol::Persona {
        return Err(sin_persona());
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
    let i = if i.resultado.es_exito() {
        i.con("commit", l.tablero.commit.clone())
    } else {
        i
    };
    Ok((i, l.frescura.aviso(l.ahora)))
}

fn sin_persona() -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "identidad")
        .diagnostico(&txt::ESPEJO_SIN_PERSONA)
}
