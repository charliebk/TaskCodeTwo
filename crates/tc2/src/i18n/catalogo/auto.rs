//! Mensajes de `tc2 auto` (F4-4).

crate::i18n::textos! {
    USO_AUTO {
        es: "uso: auto [--json] TASK-NNN",
        en: "usage: auto [--json] TASK-NNN",
    }
    QUE_AUTO {
        es: "Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas.",
        en: "Takes a task through its whole cycle in automatic mode, stopping at the human gates.",
    }
    GUARDA {
        es: "el modo automatico para aqui: falta un dato o algo fallo (motivo={motivo}); arreglalo y repite tc2 auto, o sigue con las ordenes sueltas",
        en: "automatic mode stops here: something is missing or failed (motivo={motivo}); fix it and run tc2 auto again, or go on with the individual commands",
    }
}
