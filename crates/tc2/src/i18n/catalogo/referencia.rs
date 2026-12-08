//! Mensajes de `tc2 ayuda` y de la referencia generada (F8-5).

crate::i18n::textos! {
    USO_AYUDA {
        es: "uso: ayuda [--json] [<orden>]",
        en: "usage: ayuda [--json] [<command>]",
    }
    QUE_AYUDA {
        es: "Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md.",
        en: "Lists the tc2 commands or explains one; it is the same as docs/referencia.en.md.",
    }
    TITULO {
        es: "Referencia de tc2",
        en: "tc2 reference",
    }
    GENERADO {
        es: "Generado desde el catalogo de tc2 (tc2::referencia): no lo edites a mano. Regeneralo con TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia.",
        en: "Generated from the tc2 catalog (tc2::referencia): do not edit it by hand. Regenerate it with TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia.",
    }
    INTRO {
        es: "Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para empezar, la [guia de una pagina](guia.md).",
        en: "All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To get started, the [one-page guide](guia.en.md).",
    }
    CABECERA_TABLA {
        es: "| Orden | Que hace |",
        en: "| Command | What it does |",
    }
}
