//! Mensajes de `tc2 revisoras` (F6-3), `tc2 seleccion` (F4-6) y `tc2 carril`
//! (TASK-180a).

crate::i18n::textos! {
    USO_CARRIL {
        es: "uso: carril [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN] [--base <rama> --rama <rama> [--firma <fichero>] [--revision <fichero>] [--reviews <fichero> --head <sha>]]",
        en: "usage: carril [--json] --rutas <file|-> [--nul] [--tarea TASK-NNN] [--base <branch> --rama <branch> [--firma <file>] [--revision <file>] [--reviews <file> --head <sha>]]",
    }
    QUE_CARRIL {
        es: "Da el carril efectivo de un cambio (rutas y tarea) con la politica de la base y, con --base, impone las puertas del carril; es lo que publica el check carril, desde un llamador en workflow_run de verificacion (docs/ci/carril.md).",
        en: "Gives the effective lane of a change (paths and task) with the base policy and, with --base, enforces the lane gates; it is what the carril check publishes, from a caller on workflow_run of verificacion (docs/ci/carril.md).",
    }
    CARRIL_PUERTA {
        es: "una puerta del carril no se cumple (plan sin aprobar, firma que no vale, revision IA del hotfix que no esta en verde, D6a sin la aprobacion de otra persona sobre el head, o un dato de la plataforma sin leer): el check sale en rojo",
        en: "a lane gate is not met (plan not approved, signature that does not count, hotfix AI review not green, D6a without another person's approval on the head, or platform data not read): the check goes red",
    }
    CARRIL_RUTA_INVALIDA {
        es: "una ruta del cambio no vale (con `..` o vacia): no se calcula el carril",
        en: "a path of the change is not valid (with `..` or empty): the lane is not computed",
    }
    USO_REVISORAS {
        es: "uso: revisoras [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN] [--carril <carril>] [--complejidad <nivel>] [--plugin <nombre>=<carpeta>]... [--informe <fichero> --seccion <salida> [--artefacto <nombre>]] [--ronda <n>] [--detalle <salida.json>]",
        en: "usage: revisoras [--json] --rutas <file|-> [--nul] [--tarea TASK-NNN] [--carril <lane>] [--complejidad <level>] [--plugin <name>=<folder>]... [--informe <file> --seccion <output> [--artefacto <name>]] [--ronda <n>] [--detalle <output.json>]",
    }
    QUE_REVISORAS {
        es: "Elige las revisoras que tocan segun las rutas cambiadas.",
        en: "Picks the reviewers that apply to the changed paths.",
    }
    USO_SELECCION {
        es: "uso: seleccion [--json] TASK-NNN | --tarea-fichero <tarea.md> [--rutas <fichero>]; da la tarea por su ID (rama de estado) o por fichero",
        en: "usage: seleccion [--json] TASK-NNN | --tarea-fichero <tarea.md> [--rutas <file>]; give the task by its ID (state branch) or by file",
    }
    QUE_SELECCION {
        es: "Muestra los roles que corresponden a una tarea, sin escribir nada.",
        en: "Shows the roles that apply to a task, without writing anything.",
    }
    NO_SE_LEE {
        es: "no se puede leer ni escribir {ruta}: {error}",
        en: "cannot read or write {ruta}: {error}",
    }
    TABLA_ILEGIBLE {
        es: "las tablas del ADR F1-15 compiladas en tc2 no se leen: {error}",
        en: "the ADR F1-15 tables compiled into tc2 cannot be read: {error}",
    }
}
