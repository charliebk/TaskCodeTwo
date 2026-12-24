//! Mensajes de `tc2 review` (F6-2).

crate::i18n::textos! {
    USO_REVIEW {
        es: "uso: review [--json] TASK-NNN [--informe <dir>]; --informe, solo con modo_revision: local, guarda la salida de tc2 hallazgos veredicto --salida <dir>",
        en: "usage: review [--json] TASK-NNN [--informe <dir>]; --informe, only with modo_revision: local, saves the output of tc2 hallazgos veredicto --salida <dir>",
    }
    REVISION_NO_LOCAL {
        es: "review --informe de la tarea {id} solo vale sin puertas: la configuracion de origin/develop no declara modo_revision: local, y la revision la publica el check revision-ia de la CI; quita --informe o declara modo_revision: local (sin plataforma.revisor_id)",
        en: "review --informe of task {id} only works without gates: the origin/develop configuration does not declare modo_revision: local, and the review is published by the CI revision-ia check; drop --informe or declare modo_revision: local (without plataforma.revisor_id)",
    }
    INFORME_LOCAL_INVALIDO {
        es: "{ruta} no es la salida de tc2 hallazgos veredicto --salida para la tarea {id} ({causa}): valida cada respuesta con tc2 hallazgos validar, juntalas con tc2 hallazgos veredicto --salida <dir> y repite review --informe <dir>; no se escribio nada",
        en: "{ruta} is not the output of tc2 hallazgos veredicto --salida for task {id} ({causa}): validate each answer with tc2 hallazgos validar, join them with tc2 hallazgos veredicto --salida <dir> and repeat review --informe <dir>; nothing was written",
    }
    QUE_REVIEW {
        es: "Empuja la rama de la tarea y abre su PR para la revision.",
        en: "Pushes the task branch and opens its PR for review.",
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
    METODO_SIN_DATO {
        es: "la tarea {id} toca rutas del metodo (rutas_metodo) y su tarea.md no trae ## Dato que lo motiva con una linea que cite la version (vX.Y.Z) y una cifra: saca el dato con tc2 metricas --informe vX.Y.Z, anotalo y repite",
        en: "task {id} touches method paths (rutas_metodo) and its tarea.md has no ## Dato que lo motiva with a line citing the version (vX.Y.Z) and a figure: get the figure with tc2 metricas --informe vX.Y.Z, add it and try again",
    }
    METODO_SIN_DIFF {
        es: "no se pudo leer el diff de la rama de la tarea {id} y el proyecto declara rutas_metodo: sin diff no se sabe si toca el metodo; trae la base y repite",
        en: "could not read the diff of the branch of task {id} and the project declares rutas_metodo: without the diff it is unknown whether it touches the method; fetch the base and try again",
    }
    AUTORREVISION_4D_FUERA_DE_RAMA {
        es: "el commit {commit} de la linea 4D de la tarea {id} no esta en la rama {rama} o ya esta en {base}: cita un commit de la rama de la tarea",
        en: "commit {commit} in the 4D line of task {id} is not on branch {rama} or is already on {base}: cite a commit of the task branch",
    }
    SIN_ORIGIN {
        es: "el repo no tiene remoto origin: review empuja la rama y abre el PR en la plataforma de origin",
        en: "the repo has no origin remote: review pushes the branch and opens the PR on the origin platform",
    }
    RONDA_REPETIDA {
        es: "la revision local de la tarea {id} sale como ronda {ronda} y ya hay guardada la ronda {anterior} de otro commit ({sha}): sin los pasos de la ronda los abiertos no llegan a la revisora. Hazlos en este orden: (1) `tc2 hallazgos ronda --tarea {id} --local --salida <carpeta>`; (2) `tc2 revisoras --rutas <rutas> --tarea {id} --detalle <carpeta>/detalle.json`, con las rutas del cambio como en la ronda 1; (3) `tc2 hallazgos abiertos --ronda <carpeta>/ronda.json --detalle <carpeta>/detalle.json --salida <carpeta>/abiertos`; (4) por cada revisora, `tc2 hallazgos validar --respuesta <respuesta> --diff <diff> --revisora <revisora> --abiertos <carpeta>/abiertos/abiertos-<i>.json --salida <validados>`; (5) `tc2 hallazgos veredicto --salida <informe> --hallazgos <validados> --ronda <carpeta>/ronda.json`; (6) `tc2 review {id} --informe <informe>`",
        en: "the local review of task {id} comes out as round {ronda} and round {anterior} of another commit ({sha}) is already saved: without the round steps the open findings do not reach the reviewer. Do them in this order: (1) `tc2 hallazgos ronda --tarea {id} --local --salida <folder>`; (2) `tc2 revisoras --rutas <paths> --tarea {id} --detalle <folder>/detalle.json`, with the paths of the change as in round 1; (3) `tc2 hallazgos abiertos --ronda <folder>/ronda.json --detalle <folder>/detalle.json --salida <folder>/abiertos`; (4) for each reviewer, `tc2 hallazgos validar --respuesta <response> --diff <diff> --revisora <reviewer> --abiertos <folder>/abiertos/abiertos-<i>.json --salida <validated>`; (5) `tc2 hallazgos veredicto --salida <report> --hallazgos <validated> --ronda <folder>/ronda.json`; (6) `tc2 review {id} --informe <report>`",
    }}
