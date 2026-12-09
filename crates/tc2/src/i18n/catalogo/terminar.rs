//! Mensajes de `tc2 finish` (F7-1).

crate::i18n::textos! {
    USO_FINISH {
        es: "uso: finish [--json] TASK-NNN",
        en: "usage: finish [--json] TASK-NNN",
    }
    QUE_FINISH {
        es: "Mergea el PR de la tarea si sus puertas estan en verde y la da por terminada.",
        en: "Merges the task PR if its gates are green and marks the task as finished.",
    }
    CARRIL_NO_SOPORTADO {
        es: "la rama {rama} de la tarea {id} no va contra develop ni es un hotfix/* contra main: finish integra en develop y los hotfix/* en main (los lotes los integra lote)",
        en: "branch {rama} of task {id} neither targets develop nor is a hotfix/* against main: finish merges into develop and hotfix/* into main (batches are merged by lote)",
    }
    SIN_RELEASE_PREVIA {
        es: "main no tiene ningun tag vX.Y.Z: el hotfix {rama} de la tarea {id} no tiene version que parchear; publica antes una release con tc2 release",
        en: "main has no vX.Y.Z tag: hotfix {rama} of task {id} has no version to patch; publish a release first with tc2 release",
    }
    ESPERANDO_VUELTA {
        es: "hotfix {rama} de la tarea {id} en main con el tag {tag}; PR {pr} de vuelta a develop abierto: relanza tc2 finish {id} cuando sus puertas esten en verde",
        en: "hotfix {rama} of task {id} in main with tag {tag}; PR {pr} back to develop open: run tc2 finish {id} again when its gates are green",
    }
    MERGE_NO_ENCONTRADO {
        es: "no hay en main un merge cuyo segundo padre sea {padre}: {orden} no pone el tag sobre la punta a ciegas",
        en: "main has no merge whose second parent is {padre}: {orden} does not put the tag on the tip blindly",
    }
    SIN_PR {
        es: "la rama {rama} de la tarea {id} no tiene PR abierto ni esta integrada en develop: abrelo con tc2 review {id}",
        en: "branch {rama} of task {id} has no open PR and is not merged into develop: open it with tc2 review {id}",
    }
    BASE_DISTINTA {
        es: "el PR {pr} de la rama {rama} va contra {base-pr}, no contra {base}: {orden} no lo mergea; cambia su base en la plataforma o cierralo y abre otro con tc2 review",
        en: "PR {pr} of branch {rama} targets {base-pr}, not {base}: {orden} does not merge it; change its base on the platform or close it and open another with tc2 review",
    }
    PUERTAS_SIN_ORIGEN {
        es: "la configuracion de la base no da el origen de los checks de la puerta de {base} (plataforma y revisor_id): {orden} no mergea sin poder evaluarlos",
        en: "the base configuration does not give the origin of the checks of the {base} gate (plataforma and revisor_id): {orden} does not merge without evaluating them",
    }
}
