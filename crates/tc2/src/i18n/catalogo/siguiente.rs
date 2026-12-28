//! Mensajes de `tc2 next` (F3-3) y de su reparto en cadenas por persona
//! (`--personas N`, ADR F11-2 pieza 6, TASK-273).

crate::i18n::textos! {
    USO_NEXT {
        es: "uso: next [--json] [--personas N]",
        en: "usage: next [--json] [--personas N]",
    }
    QUE_NEXT {
        es: "Dice que tarea esta lista para empezar, por dependencias y prioridad; con --personas N (1 a 20) propone el reparto en N cadenas, con las esperas entre personas y los solapes por las zonas del plan.",
        en: "Says which task is ready to start, by dependencies and priority; with --personas N (1 to 20) it proposes the split into N chains, with the waits between people and the overlaps by the plan zones.",
    }
    AVISO_CHOCA_CON_TODAS {
        es: "aviso: {tareas} sin zonas en su plan (seccion ## Zonas): chocan con todas y van en serie en el reparto",
        en: "warning: {tareas} without zones in their plan (section ## Zonas): they clash with all and go in series in the split",
    }
}
