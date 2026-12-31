//! Mensajes de `tc2 finish` (F7-1).

crate::i18n::textos! {
    USO_FINISH {
        es: "uso: finish [--json] TASK-NNN [--tokens diseno=N,implementacion=N,revision=N] [--confirmar so|github] (tokens de los subagentes de cada fase)",
        en: "usage: finish [--json] TASK-NNN [--tokens diseno=N,implementacion=N,revision=N] [--confirmar so|github] (tokens of each phase's subagents)",
    }
    QUE_FINISH {
        es: "Mergea el PR de la tarea si sus puertas estan en verde y la da por terminada. Solo la cierra la persona, en su terminal o con --confirmar so; el agente se rechaza con motivo=identidad rol=persona. Con --confirmar so (Windows, solo con modo_revision: local), sin terminal: antes del gesto se trae origin y, si la punta de la rama cambio desde lo que tenia el clon (tambien si el clon aun no la tenia), rechazada motivo=version-cambiada sin pedirlo; sin punta de la rama tras traer, rechazada motivo=sin-punta, y un hotfix (o una rama que finish no integra), rechazada motivo=carril-no-soportado, los dos sin pedir el gesto; si tras el gesto la rama mergeada no es la punta confirmada, rechazada motivo=version-cambiada rama=<r> sin escribir; la persona confirma con Windows Hello y el agente se rechaza (motivo=identidad); con puertas, rechazada motivo=modo-revision. Al cerrar lee las transcripciones de Claude Code de la maquina (CLAUDE_CONFIG_DIR o ~/.claude) y anota los tokens de los subagentes de la tarea (los que llevan su ID, y ningun otro, en la descripcion) en ## Coste, tokens_<fase> y ## Modelos, con la fase del instante en que arrancaron: agentes=<n>, o agentes=omitido:<motivo> (con-tokens si se paso --tokens, que gana).",
        en: "Merges the task PR if its gates are green and marks the task as finished. Only the person closes it, from their terminal or with --confirmar so; the agent is rejected with motivo=identidad rol=persona. With --confirmar so (Windows, only with modo_revision: local), without a terminal: before the gesture origin is fetched and, if the branch tip changed from what the clone had (also if the clone did not have it yet), rechazada motivo=version-cambiada without asking for it; without a branch tip after fetching, rechazada motivo=sin-punta, and a hotfix (or a branch finish does not merge), rechazada motivo=carril-no-soportado, both without asking for the gesture; if after the gesture the merged branch is not the confirmed tip, rechazada motivo=version-cambiada rama=<r> without writing; the person confirms with Windows Hello and the agent is rejected (motivo=identidad); with gates, rechazada motivo=modo-revision. On closing it reads the machine's Claude Code transcripts (CLAUDE_CONFIG_DIR or ~/.claude) and records the tokens of the task's subagents (those with its ID, and no other, in their description) in ## Coste, tokens_<fase> and ## Modelos, with the phase of the moment they started: agentes=<n>, or agentes=omitido:<motivo> (con-tokens when --tokens was given, which wins).",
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
    RAMA_SIN_ORIGEN {
        es: "la rama {rama} de la tarea {id} no esta en origin (la plataforma la borro tras el merge?): finish no puede comprobar que commit se mergeo en {base}; vuelve a publicarla con git push origin {rama} y relanza tc2 finish {id}",
        en: "branch {rama} of task {id} is not on origin (did the platform delete it after the merge?): finish cannot check which commit was merged into {base}; publish it again with git push origin {rama} and run tc2 finish {id} again",
    }
    REVISION_IA_SIN_TERMINAR {
        es: "la rama {rama} de la tarea {id} ya esta mergeada en {base} (PR {pr}), pero el check revision-ia de su commit {commit} no ha terminado (o no lo publico el revisor de la base de antes del merge): finish no la cierra sin el; cuando acabe, relanza tc2 finish {id}",
        en: "branch {rama} of task {id} is already merged into {base} (PR {pr}), but the revision-ia check of its commit {commit} has not finished (or was not published by the reviewer of the base before the merge): finish does not close it without it; when it finishes, run tc2 finish {id} again",
    }
    REVISION_IA_NO_VERDE {
        es: "la rama {rama} de la tarea {id} ya esta mergeada en {base} (PR {pr}), pero el check revision-ia de su commit {commit} no esta en verde (rojo, cancelado o ilegible): finish no la cierra; el merge no se deshace, decide a mano que hacer con la tarea",
        en: "branch {rama} of task {id} is already merged into {base} (PR {pr}), but the revision-ia check of its commit {commit} is not green (red, cancelled or unreadable): finish does not close it; the merge is not undone, decide by hand what to do with the task",
    }
    REVISION_IA_DE_OTRO_COMMIT {
        es: "el PR {pr} de la rama {rama} de la tarea {id} se mergeo con {commit}, pero su check revision-ia es de {sha}: el commit mergeado no esta revisado y finish no la cierra",
        en: "PR {pr} of branch {rama} of task {id} was merged with {commit}, but its revision-ia check is for {sha}: the merged commit is not reviewed and finish does not close it",
    }
    SIN_MERGE_DE_LA_RAMA {
        es: "la punta de la rama {rama} de la tarea {id} ya esta en {base}, pero no por un merge suyo (la rama no tiene commits propios o entro sin merge commit): finish no la da por mergeada; haz el trabajo en la rama y mergeala en {base} con merge commit (sin fast-forward)",
        en: "the tip of branch {rama} of task {id} is already in {base}, but not through a merge of its own (the branch has no commits of its own or was merged without a merge commit): finish does not take it as merged; do the work on the branch and merge it into {base} with a merge commit (no fast-forward)",
    }
    RAMA_SIN_MERGEAR {
        es: "la rama {rama} de la tarea {id} no esta en {base} ni tiene PR abierto contra ella: en modo sin puertas la mergea la persona, con merge commit; si ya se mergeo con squash o rebase, finish no lo puede comprobar: mergea tambien la rama tal cual (git merge --no-ff origin/{rama}) y relanza tc2 finish {id}",
        en: "branch {rama} of task {id} is not in {base} and has no open PR against it: in no-gates mode the person merges it, with a merge commit; if it was already merged with squash or rebase, finish cannot check it: also merge the branch as is (git merge --no-ff origin/{rama}) and run tc2 finish {id} again",
    }
    ESPERANDO_MERGE_SIN_PUERTAS {
        es: "el PR {pr} de la rama {rama} de la tarea {id} sigue abierto: en modo sin puertas lo mergea la persona (con merge commit); relanza tc2 finish {id} despues",
        en: "PR {pr} of branch {rama} of task {id} is still open: in no-gates mode the person merges it (with a merge commit); run tc2 finish {id} again afterwards",
    }
    PUERTAS_SIN_ORIGEN {
        es: "la configuracion de la base no da el origen de los checks de la puerta de {base} (plataforma y revisor_id): {orden} no mergea sin poder evaluarlos",
        en: "the base configuration does not give the origin of the checks of the {base} gate (plataforma and revisor_id): {orden} does not merge without evaluating them",
    }
}
