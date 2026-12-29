//! Mensajes de `tc2 board` y `tc2 status` (F3-5).

crate::i18n::textos! {
    USO_STATUS {
        es: "uso: status [--json] | status --seguir",
        en: "usage: status [--json] | status --seguir",
    }
    QUE_STATUS {
        es: "Resume el estado del proyecto en pocas lineas.",
        en: "Summarizes the state of the project in a few lines.",
    }
    USO_BOARD {
        es: "uso: board [--sin-plataforma] [--json]",
        en: "usage: board [--sin-plataforma] [--json]",
    }
    QUE_BOARD {
        es: "Muestra el tablero de tareas por estado.",
        en: "Shows the task board by state.",
    }
    USO_ESPEJO {
        es: "uso: espejo [--json]",
        en: "usage: espejo [--json]",
    }
    QUE_ESPEJO {
        es: "Copia el tablero en un issue de la plataforma para quien no usa tc2.",
        en: "Copies the board into a platform issue for people who do not use tc2.",
    }
    ESPEJO_SIN_PERSONA {
        es: "espejo escribe el issue del tablero con la identidad de una persona: lanzalo desde tu terminal con TC2_TOKEN_PERSONA",
        en: "espejo writes the board issue with a person's identity: run it from your terminal with TC2_TOKEN_PERSONA",
    }
    ESPEJO_SIN_PLATAFORMA {
        es: "espejo necesita la plataforma de origin: configura la clave plataforma",
        en: "espejo needs the platform of origin: set the plataforma key",
    }
    ESPEJO_API_OTRO_HOST {
        es: "espejo no habla con la plataforma: la API de la clave plataforma no esta en el host de origin y los tokens irian a otro servidor; si es tuyo, declara su host (o host:puerto) en esta maquina con TC2_API_HOSTS",
        en: "espejo does not talk to the platform: the API in the plataforma key is not on the origin host and tokens would go to another server; if it is yours, declare its host (or host:port) on this machine with TC2_API_HOSTS",
    }
    ESPEJO_SIN_FRESCURA {
        es: "espejo no escribe sin traer antes la rama de estado de origin (el aviso de arriba dice por que no se pudo): el issue podria quedar con un tablero mas viejo que el que ya tiene; reintentalo cuando se pueda traer",
        en: "espejo does not write without fetching the state branch from origin first (the warning above says why it could not): the issue could end up with an older board than the one it has; try again once it can be fetched",
    }
    TITULO_ESPEJO {
        es: "Tablero de TaskCode",
        en: "TaskCode board",
    }
    FUENTE_ESPEJO {
        es: "Copia de tc2 board desde la rama de estado taskcodetwo/tareas. No lo edites aqui: tc2 espejo lo sobrescribe.",
        en: "Copy of tc2 board from the taskcodetwo/tareas state branch. Do not edit it here: tc2 espejo overwrites it.",
    }
    AVISO_PLATAFORMA_NO_CONFIGURADA {
        es: "aviso: no se consultaron los PR: no se reconoce la plataforma de origin; configura la clave plataforma o usa --sin-plataforma",
        en: "warning: pull requests were not read: the platform of origin is not recognised; set the plataforma key or use --sin-plataforma",
    }
    AVISO_PLATAFORMA_API_OTRO_HOST {
        es: "aviso: no se consultaron los PR: la API de la clave plataforma no esta en el host de origin y los tokens irian a otro servidor; si es tuyo, declara su host (o host:puerto) en esta maquina con TC2_API_HOSTS",
        en: "warning: pull requests were not read: the API in the plataforma key is not on the origin host and tokens would go to another server; if it is yours, declare its host (or host:port) on this machine with TC2_API_HOSTS",
    }
    AVISO_PLATAFORMA_SIN_CREDENCIALES {
        es: "aviso: no se consultaron los PR: falta un token que valga (TC2_TOKEN_AGENTE, o TC2_TOKEN_PERSONA en un terminal)",
        en: "warning: pull requests were not read: no valid token (TC2_TOKEN_AGENTE, or TC2_TOKEN_PERSONA in a terminal)",
    }
    AVISO_PLATAFORMA_SIN_RED {
        es: "aviso: no se consultaron los PR: sin red; el estado de las tareas es el que conoce este clon",
        en: "warning: pull requests were not read: no network; task state is the one this clone knows",
    }
    AVISO_PLATAFORMA_ERROR {
        es: "aviso: no se pudieron leer los PR de la plataforma; el estado de las tareas sale completo",
        en: "warning: the platform pull requests could not be read; task state is shown in full",
    }
    AVISO_REVISION_SIN_PR {
        es: "aviso: en revision sin PR abierto listo: {ids}",
        en: "warning: in review without an open ready pull request: {ids}",
    }
    AVISO_TAREAS_CON_CAMBIOS {
        es: "aviso: {carpeta}/ tiene cambios sin publicar y no esta en lo publicado; la siguiente escritura no podra adelantarla: publicalos o deshazlos",
        en: "warning: {carpeta}/ has unpublished changes and is behind what was published; the next write will not be able to fast-forward it: publish or undo them",
    }
    AVISO_TAREAS_SIN_GUARDAR {
        es: "aviso: {carpeta}/ tiene cambios sin guardar ({borrados} borrados, {modificados} modificados), p. ej. tras cambiar el principal a un commit anterior; el arreglo no destruye nada (restaura lo borrado, hasta 20 ficheros, y deja lo demas para revisar): {arreglo}",
        en: "warning: {carpeta}/ has unsaved changes ({borrados} deleted, {modificados} modified), e.g. after switching the main checkout to an earlier commit; the fix destroys nothing (it restores what was deleted, up to 20 files, and leaves the rest to review): {arreglo}",
    }
    AVISO_TAREAS_DIVERGE {
        es: "aviso: la rama local {rama} tiene commits que no estan en lo publicado; {carpeta}/ no se adelanta: revisalos",
        en: "warning: the local branch {rama} has commits that are not in what was published; {carpeta}/ is not fast-forwarded: review them",
    }
    AVISO_YA_NO_TUYA {
        es: "aviso: {id} ya no es tuya: la lleva {quien}; tu worktree sigue en {ruta} y la rama no se ha tocado",
        en: "warning: {id} is no longer yours: {quien} has it; your worktree is still at {ruta} and the branch was not touched",
    }
    AVISO_YA_NO_TUYA_LIBRE {
        es: "aviso: {id} ya no es tuya: esta libre para quien la empiece; tu worktree sigue en {ruta} y la rama no se ha tocado",
        en: "warning: {id} is no longer yours: it is free for whoever starts it; your worktree is still at {ruta} and the branch was not touched",
    }
    AVISO_LOTES_RECIENTES {
        es: "aviso: aprobacion por lote {lote} ({origen}, {hechas} de {n}) el {cuando} por {quien}: {ids}; si no la lanzaste tu, guarda un plan nuevo de cada tarea (tc2 plan guardar) para anularla",
        en: "warning: batch approval {lote} ({origen}, {hechas} of {n}) on {cuando} by {quien}: {ids}; if you did not launch it, save a new plan for each task (tc2 plan guardar) to void it",
    }
    AVISO_PR_SIN_REVISION {
        es: "aviso: con PR abierto listo y sin pasar a revision: {ids}",
        en: "warning: with an open ready pull request but not in review: {ids}",
    }
    // TASK-124 (C4): etiquetas del texto de `board` y `status` sin `--json`.
    GRUPO_EN_DISENO {
        es: "En diseño",
        en: "In design",
    }
    GRUPO_EN_CURSO {
        es: "En curso",
        en: "In progress",
    }
    GRUPO_EN_REVISION {
        es: "En revisión",
        en: "In review",
    }
    GRUPO_LISTAS {
        es: "Listas para empezar",
        en: "Ready to start",
    }
    CABECERA_BOARD {
        es: "Tablero · commit {commit} · plataforma {plataforma}",
        en: "Board · commit {commit} · platform {plataforma}",
    }
    SINCRONIZADO {
        es: "sincronizado {hora}",
        en: "synced {hora}",
    }
    GRUPO_VACIO {
        es: "ninguna",
        en: "none",
    }
    SIN_ACTIVIDAD_HACE {
        es: "· sin actividad hace {dias} días",
        en: "· no activity for {dias} days",
    }
    RECUENTO_CERRADAS {
        es: "Terminadas: {terminadas} · Descartadas: {descartadas}",
        en: "Done: {terminadas} · Discarded: {descartadas}",
    }
    ILEGIBLES {
        es: "Ilegibles: {ids}",
        en: "Unreadable: {ids}",
    }
    PR_BORRADOR {
        es: "#{numero} (borrador)",
        en: "#{numero} (draft)",
    }
    NADA_EN_MARCHA {
        es: "nada en marcha ni listo para empezar",
        en: "nothing in progress or ready to start",
    }
    PENDIENTES {
        es: "pendientes {n}",
        en: "pending {n}",
    }
    SIN_ACTIVIDAD {
        es: "sin actividad {n}",
        en: "inactive {n}",
    }
}
