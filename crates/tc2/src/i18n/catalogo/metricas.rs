//! Mensajes de `tc2 metricas` (F8-1).

crate::i18n::textos! {
    USO_METRICAS {
        es: "uso: metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo DIR]...",
        en: "usage: metricas [--json] [--por-version] [--hasta YYYY-MM-DD] [--repo DIR]...",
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
}
