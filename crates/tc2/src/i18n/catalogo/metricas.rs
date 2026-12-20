//! Mensajes de `tc2 metricas` (F8-1).

crate::i18n::textos! {
    USO_METRICAS {
        es: "uso: metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta AAAA-MM-DD] [--repo DIR]...",
        en: "usage: metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta YYYY-MM-DD] [--repo DIR]...",
    }
    QUE_METRICAS {
        es: "Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version.",
        en: "Measures time per phase, rounds, findings and tokens per task and per version.",
    }
    REPO_INEXISTENTE {
        es: "--repo {repo}: no es una carpeta; pasa la raiz de un repo git (no se ha leido nada)",
        en: "--repo {repo}: not a folder; pass the root of a git repo (nothing was read)",
    }
    SIN_COMMIT {
        es: "{repo} no tiene develop ni HEAD con commits: no hay tareas que medir",
        en: "{repo} has neither develop nor HEAD with commits: there are no tasks to measure",
    }
    CABECERA_FILAS {
        es: "| proyecto | tarea | estado | version | plan a finish (min) | diseno | curso | revision | rondas | a la primera | hallazgos (C/I/M) | tokens diseno | tokens impl. | tokens revision |",
        en: "| project | task | state | version | plan to finish (min) | design | in progress | review | rounds | first time | findings (C/I/M) | design tokens | impl. tokens | review tokens |",
    }
    CABECERA_VERSIONES {
        es: "| proyecto | version | tareas | plan a finish (mediana, min) | con revision | a la primera | rondas medias | tokens diseno | tokens impl. | tokens revision |",
        en: "| project | version | tasks | plan to finish (median, min) | reviewed | first time | mean rounds | design tokens | impl. tokens | review tokens |",
    }
    CABECERA_HALLAZGOS_VERSIONES {
        es: "| proyecto | version | con tabla | sin tabla | CRITICO | IMPORTANTE | MENOR | desconocida |",
        en: "| project | version | with table | without table | CRITICAL | IMPORTANT | MINOR | unknown |",
    }
    SIN_VERSION {
        es: "sin version",
        en: "no version",
    }
    NOTA_VERSIONES {
        es: "Solo terminadas, por la version del ultimo finish de ## Transiciones (sin version: nunca se deduce por fecha). Plan a finish: calendario del primer plan al ultimo finish sin pausas ni tope, mediana de las tareas con dato (n). «A la primera» y rondas medias, de las revisadas (una ronda y veredicto aprobada o verde en ronda 1). Hallazgos: suma de las tareas con tabla en todos los informes (una vez por revisor+ID); «sin tabla» aparte, no como cero. Tokens: media en M de las que tienen dato (n). «—» = sin dato.",
        en: "Finished tasks only, by the version of the last finish in ## Transiciones (no version: never inferred from the date). Plan to finish: calendar time from the first plan to the last finish without pauses or cap, median of the tasks with data (n). «First time» and mean rounds over reviewed tasks (one round and approved verdict or green in round 1). Findings: sum over tasks with a findings table in every report (once per reviewer+ID); «without table» counted separately, not as zero. Tokens: mean in M of those with data (n). «—» = no data.",
    }
    CABECERA_CI {
        es: "| proyecto | tarea | pr | pares (arbol, perfil) con mas de una ejecutada |",
        en: "| project | task | pr | (tree, profile) pairs with more than one executed |",
    }
    CABECERA_CI_REPO {
        es: "| proyecto | pares (arbol, perfil) con mas de una ejecutada |",
        en: "| project | (tree, profile) pairs with more than one executed |",
    }
    NOTA_CI {
        es: "CI repetidos: pares (arbol, perfil) con mas de una linea «ejecutada» en check-run verdes verificacion (app Actions) leidos por la API. No son minutos de reloj. «—» = no se leyo (sin credencial, sin PR, GitLab o fallo).",
        en: "Repeated CI: (tree, profile) pairs with more than one «ejecutada» line in green verificacion check-runs (Actions app) read via the API. Not wall-clock minutes. «—» = not read (no credential, no PR, GitLab, or failure).",
    }
    CABECERA_ACIERTO {
        es: "| dimension | rol | estrato | valor | tareas | tokens medios | puntos medios | indice |",
        en: "| dimension | role | stratum | value | tasks | mean tokens | mean points | index |",
    }
    CABECERA_VEREDICTO {
        es: "| dimension | rol | estrato | peor | veredicto |",
        en: "| dimension | role | stratum | worst | verdict |",
    }
    CABECERA_ESCAPADOS {
        es: "| proyecto | tarea | escapados |",
        en: "| project | task | escaped |",
    }
    FUENTE_MODELO {
        es: "Fuente del modelo por grupo (usado: ## Modelos; anotado: la tarea):",
        en: "Model source per group (used: ## Modelos; written: the task):",
    }
    NOTA_ACIERTO {
        es: "Acierto de la eleccion (F8-6), solo tareas terminadas: por (dimension, valor, rol, estrato), tokens y puntos medios de las tareas con dato (hallazgos CRITICO 5, IMPORTANTE 3, MENOR 1; en diseno e implementacion solo los que llegaron a la ronda 1). Indice (en M, como los tokens): tokens / (1 + puntos) en revision, tokens x (1 + puntos) en diseno e implementacion; mayor, peor. Peor con diferencia clara si su indice es al menos 1,5 veces el del mejor, entre grupos con 3 tareas o mas. El modelo de un rol es el usado (## Modelos, que anota tc2 modelos) si todas las fuentes de su fase lo tienen, mixto si son varios; si no, el anotado en la tarea. Los tokens de una fase cuentan enteros para cada agente o skill del rol: se comparan tareas con X frente a tareas con Y, no un coste marginal. Escapados: IMPORTANTES o CRITICOS de puerta-seguridad sin el rol de riesgos en el diseno o sin revisora del dominio (solo tareas 2.0).",
        en: "Choice accuracy (F8-6), finished tasks only: per (dimension, value, role, stratum), mean tokens and points of the tasks with data (findings CRITICAL 5, IMPORTANT 3, MINOR 1; in design and implementation only those that reached round 1). Index (in M, like the tokens): tokens / (1 + points) in review, tokens x (1 + points) in design and implementation; higher is worse. Worst with a clear difference if its index is at least 1.5 times the best one, among groups with 3 tasks or more. A role's model is the one used (## Modelos, recorded by tc2 modelos) if every source of its phase has it, mixto if there are several; otherwise the one written in the task. A phase's tokens count in full for each agent or skill of the role: tasks with X are compared with tasks with Y, not a marginal cost. Escaped: IMPORTANT or CRITICAL puerta-seguridad findings without the risk role in design or without a domain reviewer (2.0 tasks only).",
    }
    CABECERA_RESUMEN {
        es: "Resumen de {id} (F8-7): la estimacion guardada frente al real",
        en: "Summary of {id} (F8-7): the saved estimate against the actual",
    }
    CABECERA_RESUMEN_FASES {
        es: "| fase | estimado_min | real_min | error_min | relativo |",
        en: "| phase | estimated_min | actual_min | error_min | relative |",
    }
    RESUMEN_SIN_DURACION {
        es: "sin cifras de duracion: {motivo}",
        en: "no duration figures: {motivo}",
    }
    RESUMEN_TOKENS_POR_FASE {
        es: "tokens por fase: {fases}",
        en: "tokens per phase: {fases}",
    }
    CABECERA_RESUMEN_COSTE {
        es: "| tokens | rondas | critico | importante | menor |",
        en: "| tokens | rounds | critical | important | minor |",
    }
    VERSION_SIN_TAREAS {
        es: "ningun proyecto tiene tareas terminadas con la version de cierre {version}: mira las versiones con --por-version",
        en: "no project has finished tasks with closing version {version}: see the versions with --por-version",
    }
    CABECERA_INFORME {
        es: "| proyecto | cifra | anterior | actual | diferencia |",
        en: "| project | figure | previous | current | difference |",
    }
    NOTA_INFORME {
        es: "Version del metodo (la del ultimo finish) frente a la anterior en semver con tareas terminadas, prereleases incluidas; el grupo sin version nunca es la anterior. Cifras de --por-version; por carril, la mediana de plan a finish de las de ese carril (sin_carril: las que no lo tienen, como las de la 0.16); ci_repetidas, suma por PR distinto. «—» = sin dato (nunca 0). Auditorias en docs/auditoria/ (AUDITORIA-vX.Y.Z[-AAAA-MM-DD].md; la externa, AUDITORIA-EXTERNA-..., solo si sube el primer numero): pendiente es un aviso, no bloquea.",
        en: "Method version (that of the last finish) against the previous semver version with finished tasks, prereleases included; the no-version group is never the previous one. Figures from --por-version; per lane, the plan-to-finish median of that lane (sin_carril: tasks without one, such as 0.16 ones); ci_repetidas, sum per distinct PR. «—» = no data (never 0). Audits in docs/auditoria/ (AUDITORIA-vX.Y.Z[-YYYY-MM-DD].md; the external one, AUDITORIA-EXTERNA-..., only when the first number goes up): pending is a warning, it does not block.",
    }
}
