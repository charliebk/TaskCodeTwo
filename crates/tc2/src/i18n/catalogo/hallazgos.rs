//! Mensajes de `tc2 hallazgos` (F6-4, F6-5 y F6-6).

crate::i18n::textos! {
    USO_HALLAZGOS {
        es: "uso: hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda (--check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] | --tarea TASK-NNN --local [--rutas <fichero-nul>]) --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] [--candidatos <candidatos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> [--head <ref>] | hallazgos [--json] auditorias --anterior <auditoria.md> --nueva <auditoria.md> | hallazgos [--json] instrucciones",
        en: "usage: hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda (--check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] | --tarea TASK-NNN --local [--rutas <nul-file>]) --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] [--candidatos <candidates.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> [--head <ref>] | hallazgos [--json] auditorias --anterior <audit.md> --nueva <audit.md> | hallazgos [--json] instrucciones",
    }
    QUE_HALLAZGOS {
        es: "Herramientas de la revision por pares: valida, agrupa y resume hallazgos.",
        en: "Peer review tools: validates, groups and summarizes findings.",
    }
    AUDITORIA_SIN_TABLA {
        es: "el fichero no trae una tabla de hallazgos 4D con columnas ID, D (o Regla) y Fichero (o fichero:línea): pasa el Markdown de una auditoria de la Regla 4D",
        en: "the file has no 4D findings table with ID, D (or Regla) and Fichero (or fichero:línea) columns: pass the Markdown of a 4D rule audit",
    }
    NO_SE_LEE {
        es: "no se puede leer ni escribir {ruta}: {error}; comprueba la ruta y los permisos y vuelve a lanzar la orden",
        en: "cannot read or write {ruta}: {error}; check the path and permissions and run the command again",
    }
    DEMASIADO_GRANDE {
        es: "{ruta} pasa de {tope} bytes; recorta la entrada (el workflow corta la respuesta a 64 KiB y el diff a tope-diff)",
        en: "{ruta} is larger than {tope} bytes; trim the input (the workflow cuts the response to 64 KiB and the diff to tope-diff)",
    }
    NO_ES_DEL_CONTRATO {
        es: "{ruta} no es {que}: {error}; pasale el fichero tal como lo dejo el paso anterior del workflow (o la API de GitHub), sin editarlo, y vuelve a lanzar la orden",
        en: "{ruta} is not {que}: {error}; pass the file exactly as the previous workflow step (or the GitHub API) left it, unedited, and run the command again",
    }
    ANTERIOR_INCOHERENTE {
        es: "el check revision-ia {check} del commit {sha} no casa con sus anotaciones (titulo, conclusion y hallazgos abiertos): o no se leyo una pagina de anotaciones, o se publico a medias (fallo un lote de anotaciones), o esta alterado. La ronda no se calcula sin el (falla en cerrado). Primero vuelve a lanzar este workflow (si fue la lectura, pasa). Si sigue, vuelve a lanzar (Re-run) el workflow revision-ia del commit {sha}: publica en ese commit un check completo, que pasa delante del roto porque de cada commit cuenta el mas nuevo que no sea incompleta; despues, vuelve a lanzar este. Si el check esta alterado, revisalo en GitHub antes de seguir",
        en: "the revision-ia check {check} on commit {sha} does not match its annotations (title, conclusion and open findings): an annotations page was not read, it was published halfway (an annotations batch failed), or it was altered. The round is not computed without it (fail closed). First re-run this workflow (if it was the read, it passes). If it persists, re-run the revision-ia workflow of commit {sha}: it publishes a complete check on that commit, which takes precedence over the broken one because on each commit the newest one that is not incompleta counts; then re-run this one. If the check was altered, inspect it on GitHub before going on",
    }
    RONDA_LOCAL_SIN_TAREA {
        es: "no se lee la tarea de la rama de estado ({aviso}): `hallazgos ronda --local` saca la ronda anterior de los informes guardados de la tarea; comprueba el ID y que la rama de estado este al dia",
        en: "the task cannot be read from the state branch ({aviso}): `hallazgos ronda --local` takes the previous round from the task's saved reports; check the ID and that the state branch is up to date",
    }
    RONDA_LOCAL_SIN_RAMA {
        es: "la tarea {id} no tiene rama: arrancala con `tc2 start {id}` o pasa los ficheros cambiados con --rutas",
        en: "task {id} has no branch: start it with `tc2 start {id}` or pass the changed files with --rutas",
    }
    RONDA_LOCAL_SIN_DIFF {
        es: "no se pueden calcular los ficheros cambiados desde {sha} hasta la rama {rama}: pasalos con --rutas <fichero-nul> (`git diff --name-only -z {sha} {rama}`)",
        en: "cannot compute the files changed from {sha} to branch {rama}: pass them with --rutas <nul-file> (`git diff --name-only -z {sha} {rama}`)",
    }
}