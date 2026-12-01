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
        es: "| proyecto | tarea | estado | version | plan a finish (min) | diseno | curso | revision | rondas | tokens diseno | tokens impl. | tokens revision |",
        en: "| project | task | state | version | plan to finish (min) | design | in progress | review | rounds | design tokens | impl. tokens | review tokens |",
    }
    CABECERA_VERSIONES {
        es: "| proyecto | version | tareas | plan a finish (mediana, min) | con revision | rondas medias | tokens diseno | tokens impl. | tokens revision |",
        en: "| project | version | tasks | plan to finish (median, min) | reviewed | mean rounds | design tokens | impl. tokens | review tokens |",
    }
    SIN_VERSION {
        es: "sin version",
        en: "no version",
    }
    NOTA_VERSIONES {
        es: "Solo terminadas, por la version del ultimo finish de ## Transiciones (sin version: nunca se deduce por fecha). Plan a finish: calendario del primer plan al ultimo finish sin pausas ni tope, mediana de las tareas con dato (n). Rondas: mayor N de revision/informe-revision-N, media de las revisadas. Tokens: media en M de las que tienen dato (n). «—» = sin dato.",
        en: "Finished tasks only, by the version of the last finish in ## Transiciones (no version: never inferred from the date). Plan to finish: calendar time from the first plan to the last finish without pauses or cap, median of the tasks with data (n). Rounds: highest N of revision/informe-revision-N, mean over reviewed tasks. Tokens: mean in M of those with data (n). «—» = no data.",
    }
}
