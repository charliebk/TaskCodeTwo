//! Mensajes de `tc2 finish` (F7-1).

crate::i18n::textos! {
    USO_FINISH {
        es: "uso: finish [--json] TASK-NNN",
        en: "usage: finish [--json] TASK-NNN",
    }
    CARRIL_NO_SOPORTADO {
        es: "la rama {rama} de la tarea {id} no va contra develop: finish solo integra en develop por ahora (los lotes los integra lote y los hotfix llegan con F7)",
        en: "branch {rama} of task {id} does not target develop: finish only merges into develop for now (batches are merged by lote and hotfixes come with F7)",
    }
    SIN_PR {
        es: "la rama {rama} de la tarea {id} no tiene PR abierto ni esta integrada en develop: abrelo con tc2 review {id}",
        en: "branch {rama} of task {id} has no open PR and is not merged into develop: open it with tc2 review {id}",
    }
    PUERTAS_SIN_ORIGEN {
        es: "la configuracion de la base no da el origen de los checks de la puerta de {base} (plataforma y revisor_id): {orden} no mergea sin poder evaluarlos",
        en: "the base configuration does not give the origin of the checks of the {base} gate (plataforma and revisor_id): {orden} does not merge without evaluating them",
    }
}
