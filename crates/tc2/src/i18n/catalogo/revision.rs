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
    SIN_ORIGIN {
        es: "el repo no tiene remoto origin: review empuja la rama y abre el PR en la plataforma de origin",
        en: "the repo has no origin remote: review pushes the branch and opens the PR on the origin platform",
    }
}
