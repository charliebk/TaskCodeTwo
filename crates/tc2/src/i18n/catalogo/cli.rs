//! Mensajes del borde del CLI (`main.rs` y `lib.rs`).

crate::i18n::textos! {
    ARGUMENTO_NO_UTF8 {
        es: "tc2: argumento que no es UTF-8",
        en: "tc2: argument is not valid UTF-8",
    }
    NO_SE_PUDO_ESCRIBIR {
        es: "tc2: no se pudo escribir la salida: {error}",
        en: "tc2: could not write the output: {error}",
    }
    USO {
        es: "Uso: tc2 --version | tc2 --help | tc2 {ordenes}",
        en: "Usage: tc2 --version | tc2 --help | tc2 {ordenes}",
    }
    FALTA_LA_ORDEN {
        es: "tc2: falta la orden. {uso}",
        en: "tc2: missing command. {uso}",
    }
    ORDEN_DESCONOCIDA {
        es: "tc2: orden desconocida «{orden}». {uso}",
        en: "tc2: unknown command «{orden}». {uso}",
    }
    CARPETA_ACTUAL {
        es: "no se puede leer la carpeta actual: {error}",
        en: "cannot read the current folder: {error}",
    }
    USO_GUARDAR {
        es: "uso: guardar \"<mensaje>\" <rutas...> [--json]",
        en: "usage: guardar \"<message>\" <paths...> [--json]",
    }
    QUE_GUARDAR {
        es: "Commitea las rutas indicadas con su mensaje.",
        en: "Commits the given paths with their message.",
    }
    USO_ACTUALIZAR_RAMA {
        es: "uso: actualizar-rama [--json]",
        en: "usage: actualizar-rama [--json]",
    }
    QUE_ACTUALIZAR_RAMA {
        es: "Trae a la rama de la tarea lo nuevo de su base.",
        en: "Brings the new changes of its base into the task branch.",
    }
    RAMA_EDITADA {
        es: "la rama {rama} lleva el ID de {id}, pero su tarea.md dice rama: {declarada}: vuelve a {declarada} o corrige la clave rama: de {id}; no se adivina la base",
        en: "branch {rama} carries the ID of {id}, but its tarea.md says rama: {declarada}: go back to {declarada} or fix the rama: key of {id}; the base is not guessed",
    }
    TITULO_INVALIDO {
        es: "el titulo no puede estar vacio ni llevar saltos de linea, tabuladores ni otros caracteres de control",
        en: "the title cannot be empty or contain line breaks, tabs or other control characters",
    }
    TITULO_ENTRE_COMILLAS {
        es: "pon el titulo entre comillas: new [--json] \"<titulo>\"",
        en: "put the title in quotes: new [--json] \"<title>\"",
    }
}
