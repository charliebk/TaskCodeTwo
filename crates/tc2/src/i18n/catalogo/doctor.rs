//! Mensajes de `tc2 doctor` (F3-8).

crate::i18n::textos! {
    USO_DOCTOR {
        es: "uso: doctor [--recursos] [--json]",
        en: "usage: doctor [--recursos] [--json]",
    }
    QUE_DOCTOR {
        es: "Comprueba que la maquina y el proyecto estan listos para trabajar.",
        en: "Checks that the machine and the project are ready to work.",
    }
    CON_FALLOS {
        es: "doctor encontro {n} fallo(s); el primero: {primero}. Detalle: {detalle}",
        en: "doctor found {n} failure(s); the first one: {primero}. Details: {detalle}",
    }
}
