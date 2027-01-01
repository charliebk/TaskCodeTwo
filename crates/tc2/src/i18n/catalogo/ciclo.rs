//! Mensajes de `tc2 descartar`, `tc2 pausa` y `tc2 reanudar` (F3-7) y de
//! `tc2 liberar` y `tc2 reasignar` (F3-10), y los rechazos de la operacion
//! de `tc2 finish` (F7-1 y F7-2, con la Regla 4D de TASK-055c).

crate::i18n::textos! {
    USO_LIBERAR {
        es: "uso: liberar [--json] TASK-NNN [--confirmar so]",
        en: "usage: liberar [--json] TASK-NNN [--confirmar so]",
    }
    QUE_LIBERAR {
        es: "Suelta una tarea asignada para que otra persona pueda tomarla. Con --confirmar so (Windows), sin terminal: la persona confirma con Windows Hello; antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo.",
        en: "Releases an assigned task so someone else can take it. With --confirmar so (Windows), without a terminal: the person confirms with Windows Hello; before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it.",
    }
    USO_REPLANIFICAR {
        es: "uso: replanificar [--json] TASK-NNN",
        en: "usage: replanificar [--json] TASK-NNN",
    }
    QUE_REPLANIFICAR {
        es: "Devuelve una tarea en curso al plan (sin aprobar) para rehacerlo, conservando su rama y su worktree.",
        en: "Sends a task in progress back to its plan (unapproved) to redo it, keeping its branch and worktree.",
    }
    SIN_PUBLICAR_REPLANIFICAR {
        es: "el worktree de {id} tiene trabajo sin proteger ({que}): guardalo y publica la rama (tc2 guardar y tc2 actualizar-rama) antes de devolver la tarea al plan",
        en: "the worktree of {id} has unprotected work ({que}): save it and publish the branch (tc2 guardar and tc2 actualizar-rama) before sending the task back to its plan",
    }
    USO_DEPENDENCIAS {
        es: "uso: dependencias [--json] TASK-NNN [--quitar TASK-AAA]... [--poner TASK-BBB]... [--confirmar so]",
        en: "usage: dependencias [--json] TASK-NNN [--quitar TASK-AAA]... [--poner TASK-BBB]... [--confirmar so]",
    }
    QUE_DEPENDENCIAS {
        es: "Cambia las dependencias de una tarea sin aprobar (--quitar y --poner, repetibles); exige a la persona, en su terminal (TC2_TOKEN_PERSONA) o con --confirmar so (antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo): un agente sale rechazada motivo=identidad rol=persona, codigo 3.",
        en: "Changes the dependencies of an unapproved task (--quitar and --poner, repeatable); it requires the person, at their terminal (TC2_TOKEN_PERSONA) or with --confirmar so (before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it): an agent gets rechazada motivo=identidad rol=persona, exit code 3.",
    }
    DEPENDENCIAS_SIN_PERSONA {
        es: "dependencias solo lo lanza una persona, desde su terminal con TC2_TOKEN_PERSONA o con --confirmar so: cambiar lo que bloquea tc2 start no lo decide el agente (RR-04)",
        en: "dependencias is only run by a person, from their terminal with TC2_TOKEN_PERSONA or with --confirmar so: changing what blocks tc2 start is not decided by the agent (RR-04)",
    }
    DEPENDENCIA_INEXISTENTE {
        es: "la dependencia {referencia} no existe en la rama de estado. No se ha cambiado nada",
        en: "the dependency {referencia} does not exist in the state branch. Nothing was changed",
    }
    DEPENDENCIAS_CICLO {
        es: "las dependencias formarian un ciclo: {ciclo}. No se ha cambiado nada",
        en: "the dependencies would form a cycle: {ciclo}. Nothing was changed",
    }
    USO_REASIGNAR {
        es: "uso: reasignar [--json] TASK-NNN <login> [--confirmar so]",
        en: "usage: reasignar [--json] TASK-NNN <login> [--confirmar so]",
    }
    QUE_REASIGNAR {
        es: "Pasa una tarea a otra persona. Solo la lanza una persona, en su terminal o con --confirmar so (antes del gesto se trae origin: un login fuera de la lista o la tarea cambiada salen rechazada sin pedirlo); el agente se rechaza con requiere-persona.",
        en: "Hands a task over to another person. Only a person runs it, at their terminal or with --confirmar so (before the gesture origin is fetched: a login off the list or a changed task are rejected without asking for it); the agent is rejected with requiere-persona.",
    }
    ACTIVA {
        es: "la tarea {id} la lleva {login} y tuvo actividad hace {dias} dias (filas de Transiciones o commits de su rama publicada): solo su dueno puede lanzar tc2 {orden} sobre ella antes de {umbral} dias sin actividad (clave dias_sin_actividad)",
        en: "task {id} is taken by {login} and had activity {dias} days ago (Transitions rows or commits on its published branch): only its owner can run tc2 {orden} on it before {umbral} days without activity (dias_sin_actividad key)",
    }
    REQUIERE_PERSONA {
        es: "la tarea {id} la lleva {quien}: quitarsela a otra persona lo decide una persona en un terminal (tc2 {orden} con TC2_TOKEN_PERSONA), no el agente",
        en: "task {id} is taken by {quien}: taking it from someone else is decided by a person at a terminal (tc2 {orden} with TC2_TOKEN_PERSONA), not by the agent",
    }
    REASIGNAR_SIN_PERSONA {
        es: "reasignar {id} lo decide una persona en su terminal (tc2 reasignar con TC2_TOKEN_PERSONA), no el agente: el agente nunca asigna, tampoco su propia tarea (decision 6 del ADR F11-2); para soltar la tuya, tc2 liberar {id}",
        en: "reassigning {id} is decided by a person at their terminal (tc2 reasignar with TC2_TOKEN_PERSONA), not by the agent: the agent never assigns, not even its own task (decision 6 of ADR F11-2); to drop yours, tc2 liberar {id}",
    }
    LIBERAR_SIN_PERSONA {
        es: "liberar --confirmar so solo lo confirma una persona de la lista (token de gh tras la confirmacion); el agente suelta su tarea sin --confirmar so",
        en: "liberar --confirmar so is only confirmed by a person on the list (gh token after the confirmation); the agent releases its task without --confirmar so",
    }
    REASIGNAR_CONFIRMADO_SIN_PERSONA {
        es: "reasignar solo lo lanza una persona, desde su terminal con TC2_TOKEN_PERSONA o con --confirmar so (token de gh tras la confirmacion): el agente nunca asigna (decision 6 del ADR F11-2)",
        en: "reasignar is only run by a person, from their terminal with TC2_TOKEN_PERSONA or with --confirmar so (gh token after the confirmation): the agent never assigns (decision 6 of ADR F11-2)",
    }
    FUERA_DE_LISTA {
        es: "{login} no es una persona de {ruta} en {base}: reasigna a un login de la lista (un bot o un login mal escrito no valen)",
        en: "{login} is not a person in {ruta} on {base}: reassign to a login on the list (a bot or a misspelt login are not valid)",
    }
    SIN_PUBLICAR {
        es: "el worktree de {id} tiene trabajo que se perderia ({que}): guardalo y publica la rama (tc2 guardar y tc2 actualizar-rama) antes de dejar la tarea",
        en: "the worktree of {id} has work that would be lost ({que}): save it and publish the branch (tc2 guardar and tc2 actualizar-rama) before leaving the task",
    }
    USO_RESULTADO {
        es: "uso: resultado [--json] TASK-NNN <fichero>",
        en: "usage: resultado [--json] TASK-NNN <file>",
    }
    QUE_RESULTADO {
        es: "Escribe el ## Resultado de una tarea en revision con el texto de un fichero.",
        en: "Writes the ## Resultado of a task under review with the text of a file.",
    }
    RESULTADO_VACIO {
        es: "el resultado esta vacio: escribe que se hizo y que no antes de publicarlo",
        en: "the result is empty: write what was done and what was not before publishing it",
    }
    SECCION_DENTRO {
        es: "el resultado lleva otra seccion (una linea que empieza por ## ): quitala, partiria el tarea.md",
        en: "the result contains another section (a line starting with ## ): remove it, it would split tarea.md",
    }
    USO_AUTORREVISION {
        es: "uso: autorrevision [--json] TASK-NNN <linea 4D>",
        en: "usage: autorrevision [--json] TASK-NNN <4D line>",
    }
    QUE_AUTORREVISION {
        es: "Anota una linea de la autorrevision 4D en ## Autorrevision de una tarea en curso o en revision.",
        en: "Adds a 4D self-review line to ## Autorrevision of a task in progress or under review.",
    }
    LINEA_4D_INVALIDA {
        es: "la linea no tiene la forma de la autorrevision 4D (falla la parte {parte}): `- 4D — <sha>: <detalle libre, con parentesis si quieres> N tests mutados` (o `- 4D ronda K — ...`, `- 4D menores — ...`), p. ej. `- 4D — e4dd026f: usos buscados (helper X), 2 tests mutados`",
        en: "the line does not have the 4D self-review form (part {parte} fails): `- 4D — <sha>: <free detail, parentheses allowed> N tests mutados` (or `- 4D ronda K — ...`, `- 4D menores — ...`), e.g. `- 4D — e4dd026f: usos buscados (helper X), 2 tests mutados`",
    }
    USO_MODELOS {
        es: "uso: modelos [--json] TASK-NNN",
        en: "usage: modelos [--json] TASK-NNN",
    }
    QUE_MODELOS {
        es: "Anota en ## Modelos el modelo que uso cada agente y sesion de ## Coste, leido de su transcripcion.",
        en: "Records in ## Modelos the model each agent and session of ## Coste used, read from its transcript.",
    }
    USO_RELLENAR_COSTE {
        es: "uso: rellenar-coste [--json] [--simular]",
        en: "usage: rellenar-coste [--json] [--simular]",
    }
    QUE_RELLENAR_COSTE {
        es: "Rellena el coste de las tareas terminadas sin tokens de diseno, implementacion ni revision con sus subagentes de Claude Code (filas agente: hasta su finish), en un solo commit; las que no tienen subagentes legibles quedan sin cifra y salen en sin-agentes=. Con --simular, solo cuenta.",
        en: "Fills in the cost of finished tasks with no design, implementation or review tokens from their Claude Code subagents (agente: rows up to their finish), in a single commit; those without readable subagents stay without a figure and are listed in sin-agentes=. With --simular, it only counts.",
    }
    USO_DESCARTAR {
        es: "uso: descartar [--json] TASK-NNN \"<motivo>\"",
        en: "usage: descartar [--json] TASK-NNN \"<reason>\"",
    }
    QUE_DESCARTAR {
        es: "Descarta una tarea con su motivo, sin borrarla.",
        en: "Discards a task with its reason, without deleting it.",
    }
    USO_PAUSA {
        es: "uso: pausa [--json] TASK-NNN [--nota \"<texto>\"] [--sesion <id>]",
        en: "usage: pausa [--json] TASK-NNN [--nota \"<text>\"] [--sesion <id>]",
    }
    QUE_PAUSA {
        es: "Pausa una tarea en curso y guarda una nota para retomarla.",
        en: "Pauses a task in progress and saves a note to resume it.",
    }
    NOTA_INVALIDA {
        es: "la nota de retomada no puede estar vacia ni llevar saltos de linea, caracteres de control o |, y tiene como mucho {max} caracteres",
        en: "the resume note cannot be empty or contain line breaks, control characters or |, and has at most {max} characters",
    }
    TRABAJO_SIN_PUBLICAR {
        es: "el trabajo de la pausa queda en el commit {commit} solo en este clon, sin publicar: {causa}",
        en: "the work saved by the pause stays in commit {commit} only in this clone, not published: {causa}",
    }
    RETOMADA_ILEGIBLE {
        es: "la seccion ## Retomada no tiene un SHA de commit completo ({commit}): reanudar no puede comprobar que el trabajo de la pausa esta publicado; vuelve a pausar desde el clon que lo tiene",
        en: "the ## Retomada section does not hold a full commit SHA ({commit}): resuming cannot check that the work saved by the pause is published; pause again from the clone that has it",
    }
    COMMIT_NO_PUBLICADO {
        es: "el trabajo de la pausa (commit {commit}) no esta en origin/{rama} ni en este clon: publicalo con tc2 pausa o tc2 reanudar desde el clon que lo tiene antes de reanudar aqui",
        en: "the work saved by the pause (commit {commit}) is neither on origin/{rama} nor in this clone: publish it with tc2 pausa or tc2 reanudar from the clone that has it before resuming here",
    }
    RAMA_LOCAL_ATRASADA {
        es: "la rama local {rama} no tiene el trabajo de la pausa (commit {commit}), que si esta en origin: traelo con tc2 actualizar-rama en su worktree y vuelve a reanudar",
        en: "the local branch {rama} does not have the work saved by the pause (commit {commit}), which is on origin: bring it with tc2 actualizar-rama in its worktree and resume again",
    }
    USO_REANUDAR {
        es: "uso: reanudar [--json] TASK-NNN",
        en: "usage: reanudar [--json] TASK-NNN",
    }
    QUE_REANUDAR {
        es: "Retoma una tarea pausada.",
        en: "Resumes a paused task.",
    }
    MOTIVO_INVALIDO {
        es: "el motivo del descarte no puede estar vacio ni llevar saltos de linea o caracteres de control, y tiene como mucho {max} caracteres",
        en: "the reason for discarding cannot be empty or contain line breaks or control characters, and has at most {max} characters",
    }
    DE_OTRA_PERSONA {
        es: "la tarea {id} la lleva {login}: solo quien la lleva (o cualquiera, si no la lleva nadie) puede descartarla, pausarla, reanudarla o terminarla",
        en: "task {id} is taken by {login}: only whoever has it (or anyone, if nobody has it) can discard, pause, resume or finish it",
    }
    RESULTADO_SIN_RELLENAR {
        es: "la tarea {id} no tiene la seccion ## Resultado rellena: escribe en su tarea.md que se hizo, las divergencias con el plan y los hallazgos no corregidos y por que (sin el texto de la plantilla) y vuelve a lanzar tc2 finish",
        en: "task {id} has no filled-in ## Resultado section: write in its tarea.md what was done, the deviations from the plan and the findings not fixed and why (without the template text) and run tc2 finish again",
    }
    REGLA_4D_SIN_INFORME {
        es: "la tarea {id} no tiene guardado ningun informe de su revision IA en la rama de estado: vuelve a lanzar tc2 review {id} (lee el check revision-ia terminado y lo guarda) y despues tc2 finish",
        en: "task {id} has no AI review report saved on the state branch: run tc2 review {id} again (it reads the finished revision-ia check and saves it) and then tc2 finish",
    }
    REGLA_4D_SIN_INFORME_LOCAL {
        es: "la tarea {id} no tiene guardado en la rama de estado el informe de revision del commit de su rama que se integra (modo sin puertas): saca la revision con tc2 hallazgos veredicto --salida <dir>, guardala con tc2 review {id} --informe <dir> y despues tc2 finish",
        en: "task {id} has no review report saved on the state branch for the commit of its branch being merged (no-gates mode): produce the review with tc2 hallazgos veredicto --salida <dir>, save it with tc2 review {id} --informe <dir> and then tc2 finish",
    }
    DEPENDENCIA_INVALIDA {
        es: "la dependencia «{dependencia}» de la tarea {id} no tiene la forma TASK-NNN (o TASK-NNNa)",
        en: "the dependency «{dependencia}» of task {id} does not have the form TASK-NNN (or TASK-NNNa)",
    }
    REGLA_4D_SIN_SECCION {
        es: "el informe de la ultima ronda de la revision IA de la tarea {id} no trae la seccion ## Regla 4D con una linea por cada D: vuelve a lanzar tc2 review {id} para republicarlo y despues tc2 finish",
        en: "the report of the last AI review round of task {id} has no ## Regla 4D section with one line per D: run tc2 review {id} again to republish it and then tc2 finish",
    }
    USO_CRITERIOS {
        es: "uso: criterios [--json] TASK-NNN --criterio \"<texto>\"... [--confirmar so]",
        en: "usage: criterios [--json] TASK-NNN --criterio \"<text>\"... [--confirmar so]",
    }
    QUE_CRITERIOS {
        es: "Reescribe los criterios de aceptacion de una tarea no empezada (planificada, o en diseno sin plan aprobado ni ronda abierta) en un commit firmado; exige a la persona por su terminal o con --confirmar so (antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo): un agente sale rechazada motivo=identidad rol=persona, codigo 3.",
        en: "Rewrites the acceptance criteria of a task not yet started (planned, or in design without an approved plan or an open round) in a signed commit; it requires the person at their terminal or with --confirmar so (before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it): an agent gets rechazada motivo=identidad rol=persona, exit code 3.",
    }
    CRITERIOS_SIN_PERSONA {
        es: "criterios solo lo lanza una persona, desde su terminal con TC2_TOKEN_PERSONA o con --confirmar so: cambiar lo que se acepta de una tarea no lo decide el agente (RR-04)",
        en: "criterios is only run by a person, from their terminal with TC2_TOKEN_PERSONA or with --confirmar so: changing what a task accepts is not decided by the agent (RR-04)",
    }
    CRITERIOS_NO_LISTOS {
        es: "los criterios nuevos de {id} no estan listos: {causa}. No se ha cambiado nada",
        en: "the new criteria of {id} are not ready: {causa}. Nothing was changed",
    }
    RONDA_ABIERTA {
        es: "la tarea {id} tiene la ronda de diseno {ronda} abierta: el plan que sale de ella seria de los criterios viejos. Cierrala con tc2 approve {id} --pedir-cambios y vuelve a lanzar criterios. No se ha cambiado nada",
        en: "task {id} has design round {ronda} open: the plan coming out of it would be for the old criteria. Close it with tc2 approve {id} --pedir-cambios and run criterios again. Nothing was changed",
    }
    USO_RONDA_EXTRA {
        es: "uso: ronda-extra [--json] TASK-NNN \"<motivo>\" [--confirmar so]",
        en: "usage: ronda-extra [--json] TASK-NNN \"<reason>\" [--confirmar so]",
    }
    QUE_RONDA_EXTRA {
        es: "Anota en ## Rondas extra una ronda de revision mas para una tarea en curso o en revision, con quien la autoriza; exige a la persona por su terminal o con --confirmar so (antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo): un agente sale rechazada motivo=identidad rol=persona, codigo 3.",
        en: "Adds to ## Rondas extra one more review round for a task in progress or under review, with who authorizes it; it requires the person at their terminal or with --confirmar so (before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it): an agent gets rechazada motivo=identidad rol=persona, exit code 3.",
    }
    RONDA_EXTRA_SIN_PERSONA {
        es: "ronda-extra solo lo lanza una persona, desde su terminal con TC2_TOKEN_PERSONA o con --confirmar so: subir el tope de rondas de revision no lo decide el agente (RR-04)",
        en: "ronda-extra is only run by a person, from their terminal with TC2_TOKEN_PERSONA or with --confirmar so: raising the review round limit is not decided by the agent (RR-04)",
    }
    MOTIVO_RONDA_INVALIDO {
        es: "el motivo de la ronda extra no puede estar vacio ni llevar saltos de linea o caracteres de control, y tiene como mucho {max} caracteres",
        en: "the reason for the extra round cannot be empty or contain line breaks or control characters, and has at most {max} characters",
    }
    TAREA_CAMBIADA {
        es: "la tarea {id} cambio entre la confirmacion y la escritura: se confirmo {confirmada} y ahora es {actual}; vuelve a lanzar {orden} para confirmar lo de ahora. No se ha cambiado nada",
        en: "task {id} changed between the confirmation and the write: {confirmada} was confirmed and it is now {actual}; run {orden} again to confirm the current one. Nothing was changed",
    }
}
