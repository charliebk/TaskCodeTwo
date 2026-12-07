//! Mensajes de `tc2 review` (F6-2).

crate::i18n::textos! {
    USO_REVIEW {
        es: "uso: review [--json] TASK-NNN",
        en: "usage: review [--json] TASK-NNN",
    }
    DE_OTRA_PERSONA {
        es: "la tarea {id} la lleva {login}: solo quien la lleva la pasa a revision",
        en: "task {id} is taken by {login}: only whoever has it sends it to review",
    }
    SIN_RAMA {
        es: "la tarea {id} no tiene rama: empiezala con tc2 start {id}",
        en: "task {id} has no branch: start it with tc2 start {id}",
    }
    CARRIL_NO_SOPORTADO {
        es: "la rama {rama} de la tarea {id} va contra main sin ser hotfix/*: review abre PR contra develop, contra el lote de la tarea o, solo desde hotfix/*, contra main",
        en: "branch {rama} of task {id} targets main without being hotfix/*: review opens PRs against develop, against the task batch or, only from hotfix/*, against main",
    }
    SIN_WORKTREE {
        es: "la tarea {id} no tiene su worktree en {ruta} con la rama {rama}: lanza tc2 start {id} para recrearlo y repite",
        en: "task {id} has no worktree at {ruta} on branch {rama}: run tc2 start {id} to recreate it and try again",
    }
    SIN_AUTORREVISION_4D {
        es: "la tarea {id} no tiene en ## Autorrevision la linea `- 4D — <sha>: ... N tests mutados` (o `- 4D ronda K — ...`): anotala tras la autorrevision 4D y repite",
        en: "task {id} has no `- 4D — <sha>: ... N tests mutados` line (or `- 4D ronda K — ...`) in ## Autorrevision: add it after the 4D self-review and try again",
    }
    AUTORREVISION_4D_FUERA_DE_RAMA {
        es: "el commit {commit} de la linea 4D de la tarea {id} no esta en la rama {rama} o ya esta en {base}: cita un commit de la rama de la tarea",
        en: "commit {commit} in the 4D line of task {id} is not on branch {rama} or is already on {base}: cite a commit of the task branch",
    }
    SIN_ORIGIN {
        es: "el repo no tiene remoto origin: review empuja la rama y abre el PR en la plataforma de origin",
        en: "the repo has no origin remote: review pushes the branch and opens the PR on the origin platform",
    }
}
