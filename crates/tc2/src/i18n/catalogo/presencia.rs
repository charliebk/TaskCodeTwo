//! Mensajes de la confirmacion personal (TASK-245, F11-9b): `presencia.rs`
//! (el camino `--confirmar so` de `approve` y `finish`) y la accion del panel
//! (`panel/accion.rs`).

crate::i18n::textos! {
    CONFIRMACION_DENEGADA {
        es: "{op} {id}: la confirmacion personal no se concedio (cancelada, denegada o con una firma que no verifica); no se ha escrito nada",
        en: "{op} {id}: the personal confirmation was not granted (cancelled, denied or with a signature that does not verify); nothing was written",
    }
    CONFIRMACION_ERROR {
        es: "{op} {id}: no se pudo pedir la confirmacion personal ({error}); no se ha escrito nada",
        en: "{op} {id}: the personal confirmation could not be requested ({error}); nothing was written",
    }
    CONFIRMACION_NO_DISPONIBLE {
        es: "{op} {id}: la confirmacion personal solo existe en Windows, con Windows Hello y el OpenSSH del sistema; aqui el panel es de solo lectura y {op} se lanza desde la terminal de la persona",
        en: "{op} {id}: personal confirmation only exists on Windows, with Windows Hello and the system OpenSSH; here the panel is read-only and {op} is run from the person's terminal",
    }
    CLAVE_SIN_PROTEGER {
        es: "{op} {id}: la clave de firma (user.signingkey) no es una clave FIDO: sin frase, con la frase en ssh-agent o con una frase que puede contestar cualquier proceso del usuario, firmaria sin tu gesto. Usa una clave ecdsa-sk con Windows Hello (adenda TASK-245 del ADR F11-1)",
        en: "{op} {id}: the signing key (user.signingkey) is not a FIDO key: without a passphrase, with the passphrase in ssh-agent or with a passphrase any process of the user can answer, it would sign without your gesture. Use an ecdsa-sk key with Windows Hello (TASK-245 addendum to ADR F11-1)",
    }
    SIN_TOKEN_GH {
        es: "tras la confirmacion no se pudo leer el token de la persona con gh auth token --hostname {host}: {error}",
        en: "after the confirmation the person's token could not be read with gh auth token --hostname {host}: {error}",
    }
    CONFIRMAR_INVALIDO {
        es: "--confirmar solo admite el valor so (approve y finish, tambien github), una vez: {op} TASK-NNN --confirmar so",
        en: "--confirmar only takes the value so (approve and finish, also github), once: {op} TASK-NNN --confirmar so",
    }
    CREDENCIAL_EN_MAQUINA {
        es: "{op} {id} --confirmar github: en esta maquina hay credenciales de la persona que podrian aprobar el PR de confirmacion por ella ({credenciales}); no se ha creado nada en la plataforma. Quitalas como dice D7 del ADR F11-3 (nota TASK-296) o usa --confirmar so",
        en: "{op} {id} --confirmar github: this machine holds credentials of the person that could approve the confirmation PR on their behalf ({credenciales}); nothing was created on the platform. Remove them as D7 of ADR F11-3 says (TASK-296 note) or use --confirmar so",
    }
    CONFIRMACION_REMOTA_NO_DISPONIBLE {
        es: "{op} {id} --confirmar github: la confirmacion remota aun no pide la review (llega con T-C del ADR F11-3) y solo existe en Windows; no se ha creado nada en la plataforma. Usa --confirmar so o la terminal de la persona",
        en: "{op} {id} --confirmar github: remote confirmation does not request the review yet (it comes with T-C of ADR F11-3) and only exists on Windows; nothing was created on the platform. Use --confirmar so or the person's terminal",
    }
    CONFIRMAR_INVALIDO_REPO {
        es: "--confirmar solo admite el valor so, una vez: confiar <clave> --confirmar so, init --plan <hash> --confirmar so o actualizar --plan <hash> --confirmar so ({op})",
        en: "--confirmar only takes the value so, once: confiar <key> --confirmar so, init --plan <hash> --confirmar so or actualizar --plan <hash> --confirmar so ({op})",
    }
    CONFIRMAR_SOLO_PLAN {
        es: "{op} --confirmar so solo vale con --plan <hash>, el hash que pinto {op} --simular (sin --simular, --desde, --deshacer, --informe ni --aplicar-puertas)",
        en: "{op} --confirmar so only works with --plan <hash>, the hash that {op} --simular printed (without --simular, --desde, --deshacer, --informe or --aplicar-puertas)",
    }
    CONFIRMAR_SOLO_TAREA {
        es: "--confirmar so solo vale con approve TASK-NNN, un lote de IDs o approve TASK-NNN --pedir-cambios <fichero> (no con --hito)",
        en: "--confirmar so only works with approve TASK-NNN, a batch of IDs or approve TASK-NNN --pedir-cambios <file> (not with --hito)",
    }
    VERSION_CAMBIADA {
        es: "el plan de {id} cambio entre la confirmacion y el sello: se confirmo {confirmada} y ahora es {actual}; vuelve a lanzar approve para confirmar el plan de ahora",
        en: "the plan of {id} changed between the confirmation and the seal: {confirmada} was confirmed and it is now {actual}; run approve again to confirm the current plan",
    }
    VERSION_REMOTA_CAMBIADA {
        es: "{op} --confirmar so de {id}: lo publicado en origin cambio desde lo que tenia este clon: era {vista} y ahora es {actual}; no se ha pedido el gesto ni escrito nada; revisa lo nuevo y vuelve a lanzar {op}",
        en: "{op} --confirmar so of {id}: what is published in origin changed from what this clone had: it was {vista} and it is now {actual}; no gesture was requested and nothing was written; review what is new and run {op} again",
    }
    FINISH_SIN_PERSONA {
        es: "finish solo lo cierra una persona de la lista: en su terminal con TC2_TOKEN_PERSONA o con --confirmar so (token de gh tras la confirmacion); el agente no cierra (RR-04)",
        en: "finish is only closed by a person on the list: from their terminal with TC2_TOKEN_PERSONA or with --confirmar so (gh token after the confirmation); the agent does not close (RR-04)",
    }
    MODO_REVISION_CI {
        es: "finish --confirmar so solo se admite con modo_revision: local; con puertas (ci) finish espera la CI y mergea en develop, y eso se lanza desde la terminal de la persona",
        en: "finish --confirmar so is only allowed with modo_revision: local; with gates (ci) finish waits for CI and merges into develop, and that is run from the person's terminal",
    }
    PUNTA_CAMBIADA {
        es: "la rama {rama} de {id} cambio entre la confirmacion y el cierre: se confirmo {confirmada} y la mergeada es {actual}; no se ha escrito nada, vuelve a lanzar finish para confirmar la punta de ahora",
        en: "the branch {rama} of {id} changed between the confirmation and the close: {confirmada} was confirmed and the merged one is {actual}; nothing was written, run finish again to confirm the current tip",
    }
    SIN_PUNTA {
        es: "finish --confirmar so de {id}: no se ve la punta de su rama (ni origin/<rama> ni la rama local), asi que no hay nada que confirmar; no se ha pedido el gesto ni escrito nada",
        en: "finish --confirmar so of {id}: the tip of its branch is not visible (neither origin/<branch> nor the local branch), so there is nothing to confirm; no gesture was requested and nothing was written",
    }
    HOTFIX_CONFIRMADO {
        es: "finish --confirmar so de {id}: un hotfix ({rama} contra {base}) se cierra desde la terminal de la persona; no se ha escrito nada",
        en: "finish --confirmar so of {id}: a hotfix ({rama} against {base}) is closed from the person's terminal; nothing was written",
    }
    ACCION_ID_INVALIDO {
        es: "la accion del panel necesita IDs de tarea (TASK-NNN) validos y sin repetir, y finish uno solo",
        en: "the panel action needs valid task IDs (TASK-NNN) without repeats, and finish only one",
    }
    ACCION_NO_SE_LANZA {
        es: "no se pudo lanzar tc2 {orden} {id}: {error}",
        en: "tc2 {orden} {id} could not be started: {error}",
    }
    ACCION_SIN_RESPUESTA {
        es: "tc2 {orden} {id} no respondio en {segundos} s y se detuvo",
        en: "tc2 {orden} {id} did not answer within {segundos} s and was stopped",
    }
    CONFIRMACION_OCUPADA {
        es: "{op} {id}: otra confirmacion personal (un lote del panel u otro --confirmar so) de tu usuario esta en marcha en esta maquina (en este u otro clon); no se ha pedido ningun gesto ni se ha escrito nada: espera a que acabe",
        en: "{op} {id}: another personal confirmation (a panel batch or another --confirmar so) of your user is running on this machine (in this or another clone); no gesture was requested and nothing was written: wait for it to finish",
    }
    CONFIRMACION_SIN_CARPETA {
        es: "{op} {id}: no hay carpeta de datos del usuario (LOCALAPPDATA, XDG_CACHE_HOME o HOME) para el cerrojo de la confirmacion personal; no se ha pedido ningun gesto ni se ha escrito nada",
        en: "{op} {id}: there is no user data folder (LOCALAPPDATA, XDG_CACHE_HOME or HOME) for the personal confirmation lock; no gesture was requested and nothing was written",
    }
    LOTE_DEMASIADAS {
        es: "un lote de approve --confirmar so admite como mucho {max} tareas",
        en: "an approve --confirmar so batch takes at most {max} tasks",
    }
    LOTE_REPETIDAS {
        es: "un lote de approve --confirmar so no admite IDs repetidos",
        en: "an approve --confirmar so batch does not take repeated IDs",
    }
    LOTE_VISTAS {
        es: "un lote de approve --confirmar so necesita --vistas TASK-NNN=<version>,... con la version vista de cada tarea, ni mas ni menos",
        en: "an approve --confirmar so batch needs --vistas TASK-NNN=<version>,... with the seen version of every task, no more and no less",
    }
    LOTE_ORIGEN {
        es: "--origen solo admite panel (sin ella, cli), una vez y con --confirmar so",
        en: "--origen only accepts panel (without it, cli), once and with --confirmar so",
    }
    LOTE_NO_PENDIENTE {
        es: "{id} ya no espera approve (ya aprobada o en otro estado): no se ha pedido ningun gesto ni se ha escrito nada; recarga la bandeja",
        en: "{id} no longer waits for approve (already approved or in another state): no gesture was requested and nothing was written; reload the inbox",
    }
    LOTE_VERSION_VISTA {
        es: "el plan de {id} cambio desde que lo viste: viste {vista} y ahora es {actual}; no se ha pedido ningun gesto ni se ha escrito nada; recarga la bandeja",
        en: "the plan of {id} changed since you saw it: you saw {vista} and it is now {actual}; no gesture was requested and nothing was written; reload the inbox",
    }
    LOTE_NO_TOCADA {
        es: "{id} no se ha tocado: el lote se paro antes",
        en: "{id} was not touched: the batch stopped earlier",
    }
    LOTE_PARADO {
        es: "el lote se paro: {hechas} de {de} tareas hechas; mira la linea de cada tarea",
        en: "the batch stopped: {hechas} of {de} tasks done; see the line of each task",
    }
}
