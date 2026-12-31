//! Mensajes de `tc2 plan` y `tc2 plan guardar` (F4-1) y de `tc2 approve`
//! (F4-2).

crate::i18n::textos! {
    USO_PLAN {
        es: "uso: plan [--json] TASK-NNN [--carril fix|funcionalidad|riesgo-alto] | plan guardar [--json] TASK-NNN <destino> <fichero>",
        en: "usage: plan [--json] TASK-NNN [--carril fix|funcionalidad|riesgo-alto] | plan guardar [--json] TASK-NNN <destination> <file>",
    }
    QUE_PLAN {
        es: "Abre la fase de diseno de una tarea y guarda su plan; antes, tc2 identidad con TC2_TOKEN_PERSONA, en tu terminal, fuera del agente.",
        en: "Opens the design phase of a task and saves its plan; first, tc2 identidad with TC2_TOKEN_PERSONA, in your terminal, outside the agent.",
    }
    DESTINO_INVALIDO {
        es: "el destino {destino} no vale: solo plan-final.md o brainstorm/salida-<rol>-<n>.md, con <rol> uno de {roles}",
        en: "destination {destino} is not valid: only plan-final.md or brainstorm/salida-<rol>-<n>.md, with <rol> one of {roles}",
    }
    DE_OTRA_PERSONA {
        es: "la tarea {id} la lleva {login}: solo ella la planifica (o pide que te la reasigne)",
        en: "task {id} is taken by {login}: only they plan it (or ask to have it reassigned)",
    }
    PAUSADA {
        es: "la tarea {id} esta en pausa: reanudala con tc2 reanudar {id} antes de planificarla",
        en: "task {id} is paused: resume it with tc2 reanudar {id} before planning it",
    }
    OBJETIVO_VACIO {
        es: "la tarea {id} no tiene objetivo (el ## Objetivo esta vacio o es el de la plantilla): escribelo antes de planificarla",
        en: "task {id} has no goal (## Objetivo is empty or the template one): write it before planning it",
    }
    SIN_CRITERIOS {
        es: "la tarea {id} no tiene ningun criterio de aceptacion (- [ ] en ## Criterios de aceptacion): escribelos antes de planificarla",
        en: "task {id} has no acceptance criteria (- [ ] in ## Criterios de aceptacion): write them before planning it",
    }
    CRITERIO_VACIO {
        es: "el criterio {n} de la tarea {id} esta vacio o es el de la plantilla: escribelo o quitalo antes de planificarla",
        en: "criterion {n} of task {id} is empty or the template one: write it or remove it before planning it",
    }
    DEMASIADOS_CRITERIOS {
        es: "la tarea {id} tiene {n} criterios (mas de {max}): es demasiado grande para una tarea; partela en varias",
        en: "task {id} has {n} criteria (more than {max}): it is too big for one task; split it into several",
    }
    CARRIL_BAJA {
        es: "el carril {pedido} esta por debajo del de la tarea {id} ({minimo}): --carril solo sube (ADR F1-10, decision 3)",
        en: "lane {pedido} is below that of task {id} ({minimo}): --carril only raises it (ADR F1-10, decision 3)",
    }
    SIN_PETICION {
        es: "no hay peticion para {destino} en la tarea {id} (falta {peticion}): guarda la salida de un rol que tc2 plan haya lanzado",
        en: "there is no request for {destino} in task {id} ({peticion} is missing): save the output of a role launched by tc2 plan",
    }
    PLAN_APROBADO {
        es: "el plan de la tarea {id} ya esta aprobado: no se cambia su planificacion",
        en: "the plan of task {id} is already approved: its planning is not changed",
    }
    NO_SE_LEE {
        es: "no se pudo leer {ruta} ({error})",
        en: "could not read {ruta} ({error})",
    }
    NO_UTF8 {
        es: "{ruta} no es texto UTF-8",
        en: "{ruta} is not UTF-8 text",
    }
    VACIO {
        es: "{ruta} esta vacio: no se publica un fichero sin contenido",
        en: "{ruta} is empty: a file without content is not published",
    }
    GRANDE {
        es: "{ruta} pasa de {max} bytes: no se publica",
        en: "{ruta} is larger than {max} bytes: it is not published",
    }
    USO_APPROVE {
        es: "uso: approve [--json] TASK-NNN [--pedir-cambios <fichero>] [--confirmar so|github] | approve [--json] TASK-NNN... --confirmar so --vistas TASK-NNN=<version>,... | approve [--json] --hito <n>",
        en: "usage: approve [--json] TASK-NNN [--pedir-cambios <file>] [--confirmar so|github] | approve [--json] TASK-NNN... --confirmar so --vistas TASK-NNN=<version>,... | approve [--json] --hito <n>",
    }
    QUE_APPROVE {
        es: "Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito. Con --confirmar so (Windows), sin terminal: la persona confirma con Windows Hello al firmar con su clave ecdsa-sk; sin confirmacion, rechazada motivo=confirmacion, confirmacion-no-disponible o clave-sin-proteger. Antes del gesto se trae origin: si lo publicado cambio desde lo que tenia el clon (o desde --vistas), rechazada motivo=version-cambiada sin pedirlo. Con --pedir-cambios y --confirmar so, la persona confirma los cambios pedidos (verbo pedir-cambios). Con varios IDs y --vistas (la version vista de cada plan), un lote de hasta 5 con un solo desafio y un commit por tarea: se rechaza entero antes del gesto si un plan cambio (motivo=version-cambiada) y se para en el primer fallo (una linea por tarea y la de cierre lote=N hechas=k).",
        en: "Approves the plan of a task or asks for changes; also approves a milestone. With --confirmar so (Windows), without a terminal: the person confirms with Windows Hello when signing with their ecdsa-sk key; without confirmation, rechazada motivo=confirmacion, confirmacion-no-disponible or clave-sin-proteger. Before the gesture origin is fetched: if what is published changed from what the clone had (or from --vistas), rechazada motivo=version-cambiada without asking for it. With --pedir-cambios and --confirmar so, the person confirms the requested changes (verb pedir-cambios). With several IDs and --vistas (the seen version of each plan), a batch of up to 5 with a single challenge and one commit per task: it is rejected whole before the gesture if a plan changed (motivo=version-cambiada) and it stops at the first failure (one line per task and the closing line lote=N hechas=k).",
    }
    HITO_VACIO {
        es: "el hito {hito} no tiene ninguna tarea abierta: comprueba el numero con tc2 roadmap",
        en: "milestone {hito} has no open task: check the number with tc2 roadmap",
    }
    HITO_DEMASIADAS {
        es: "el hito {hito} tiene {n} planes por aprobar, mas que el tope de {max}: apruebalos uno a uno con tc2 approve TASK-NNN",
        en: "milestone {hito} has {n} plans to approve, more than the limit of {max}: approve them one by one with tc2 approve TASK-NNN",
    }
    HITO_NO_LISTAS {
        es: "{n} tareas del hito {hito} no se pueden aprobar (ver tareas=): no se ha aprobado ninguna; arreglalas y vuelve a lanzar tc2 approve --hito {hito}",
        en: "{n} tasks of milestone {hito} cannot be approved (see tareas=): none was approved; fix them and run tc2 approve --hito {hito} again",
    }
    DECIDIDO_POR {
        es: "approve no admite --decidido-por: aprueba siempre una persona con su firma, en cualquier modo (ADR F1-10, decision 6)",
        en: "approve does not accept --decidido-por: a person always approves with their signature, in any mode (ADR F1-10, decision 6)",
    }
    APROBAR_SIN_PERSONA {
        es: "approve solo lo lanza una persona desde su terminal, con TC2_TOKEN_PERSONA y su clave de firma: el agente no aprueba (RR-04)",
        en: "approve is only run by a person from their terminal, with TC2_TOKEN_PERSONA and their signing key: the agent does not approve (RR-04)",
    }
    PEDIR_CAMBIOS_SIN_PERSONA {
        es: "approve --pedir-cambios --confirmar so solo lo confirma una persona de la lista (token de gh tras la confirmacion); el agente pide cambios sin --confirmar so",
        en: "approve --pedir-cambios --confirmar so is only confirmed by a person on the list (gh token after the confirmation); the agent asks for changes without --confirmar so",
    }
    APROBAR_DE_OTRA_PERSONA {
        es: "la tarea {id} la lleva {login}: solo ella aprueba su plan (o pide que te la reasigne)",
        en: "task {id} is taken by {login}: only they approve its plan (or ask to have it reassigned)",
    }
    APROBAR_PAUSADA {
        es: "la tarea {id} esta en pausa: reanudala con tc2 reanudar {id} antes de aprobar su plan",
        en: "task {id} is paused: resume it with tc2 reanudar {id} before approving its plan",
    }
    SIN_PLAN {
        es: "la tarea {id} no tiene plan-final.md: lanza tc2 plan {id} y publica el plan con tc2 plan guardar",
        en: "task {id} has no plan-final.md: run tc2 plan {id} and publish the plan with tc2 plan guardar",
    }
    PLAN_ESQUELETO {
        es: "el plan-final.md de la tarea {id} es el esqueleto sin rellenar: publica el plan con tc2 plan guardar antes de aprobarlo",
        en: "the plan-final.md of task {id} is the unfilled skeleton: publish the plan with tc2 plan guardar before approving it",
    }
    PLAN_SIN_REUTILIZACION {
        es: "el plan-final.md de la tarea {id} no trae ## Reutilizacion (Regla 4D) rellena: escribe que helper, funcion o script que ya existe se reutiliza (fichero:linea y sus usos) y, si algo se crea nuevo, por que no sirve lo que hay; {despues}",
        en: "the plan-final.md of task {id} has no filled ## Reutilizacion (Regla 4D): write which existing helper, function or script is reused (file:line and its uses) and, if something new is created, why the existing one does not fit; {despues}",
    }
    DESPUES_DE_APROBAR {
        es: "publicalo con tc2 plan guardar y vuelve a aprobar",
        en: "publish it with tc2 plan guardar and approve again",
    }
    DESPUES_DE_GUARDAR {
        es: "vuelve a publicarlo con tc2 plan guardar antes de que la persona lance approve",
        en: "publish it again with tc2 plan guardar before the person runs approve",
    }
    AVISO_WORKFLOWS {
        es: "el plan de la tarea {id} cita {rutas}: si el agente sube la rama con la App de tc2 en GitHub, que no tiene permiso workflows, la rama de esta tarea la sube la persona (git push en su terminal) antes de review",
        en: "the plan of task {id} cites {rutas}: if the agent pushes the branch with the tc2 GitHub App, which lacks the workflows permission, the person pushes this task's branch (git push in their terminal) before review",
    }
    SIN_RONDA {
        es: "la tarea {id} no tiene ninguna ronda de planificacion: lanza tc2 plan {id} antes de pedir cambios",
        en: "task {id} has no planning round: run tc2 plan {id} before requesting changes",
    }
    RONDA_CERRADA {
        es: "la ronda {ronda} de la tarea {id} ya tiene cambios pedidos: lanza tc2 plan {id} para abrir la siguiente",
        en: "round {ronda} of task {id} already has requested changes: run tc2 plan {id} to open the next one",
    }
}
