# Peticion de revision — TASK-196a (ronda 3)

- Tarea: TASK-196a — ADR, workflow, lint y tests en el repo (parte a de TASK-196)
- Rama revisada: feature/task-196-revision-ia-sin-api-de-pago-subagente-o
- Rama base: develop
- Commit revisado (HEAD): 49bac0cc39d9f79107a208c883f4a9a9e71b1ce4
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-196a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 56a9b08311b325bc2ae4ea56f5d935b388191dc4 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (3 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-3.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-196a/tarea.md
- tareas/03-en-revision/TASK-196a/planificacion/
- .github/workflows/revision-ia.yml
- docs/ci/revision-ia.md

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 2 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-3 | IMPORTANTE | corregido | .github/workflows/revision-ia.yml:556 (jq de `motivo`) | informe-revision-2-code-quality-reviewer.md |

## Commits a revisar (git log 56a9b08311b325bc2ae4ea56f5d935b388191dc4..HEAD)

````
49bac0cc fix(TASK-196a): ronda 2, sin is_error false nunca sale ok
dd1c3b48 chore(TASK-196a): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 56a9b08311b325bc2ae4ea56f5d935b388191dc4..HEAD)

````diff
diff --git a/.github/workflows/revision-ia.yml b/.github/workflows/revision-ia.yml
index 06565807..9ecbbbde 100644
--- a/.github/workflows/revision-ia.yml
+++ b/.github/workflows/revision-ia.yml
@@ -552,8 +552,9 @@ jobs:
               # no se copia (podria traer datos del PR) ni cuenta como
               # respuesta. Una negativa (stop_reason refusal) se distingue de
               # un error de la API (terminal_reason y su estado HTTP: la
-              # cuota agotada sale como http-429).
-              motivo=$(jq -r 'if .is_error == false then "" elif .stop_reason == "refusal" then "negativa" else ([.subtype, .terminal_reason, (if .api_error_status then "http-\(.api_error_status)" else null end)] | map(select(. != null) | tostring | gsub("[^a-zA-Z0-9_-]"; "") | .[0:40]) | join(" ")) end' "$respuesta" 2>/dev/null || echo "sin-json")
+              # cuota agotada sale como http-429). Solo `is_error: false`
+              # expreso cuenta como respuesta: sin el, nunca sale `ok`.
+              motivo=$(jq -r 'if .stop_reason == "refusal" then "negativa" elif .is_error == false then "" else ([.subtype, .terminal_reason, (if .api_error_status then "http-\(.api_error_status)" else null end)] | map(select(. != null) | tostring | gsub("[^a-zA-Z0-9_-]"; "") | .[0:40]) | join(" ") | if . == "" then "sin-subtipo" else . end) end' "$respuesta" 2>/dev/null || echo "sin-json")
               if [ ! -s "$respuesta" ]; then
                 motivo="sin-salida"
               fi
diff --git a/docs/ci/revision-ia.md b/docs/ci/revision-ia.md
index a92cce89..3ffb464b 100644
--- a/docs/ci/revision-ia.md
+++ b/docs/ci/revision-ia.md
@@ -49,7 +49,8 @@ consultar=<r>` (`preparar=success` va fijo: `validar` solo corre si
 `preparar` terminó bien) y una línea por revisora: `<id>: <estado>; hallazgos ok revisora=<id>
 aceptados=N rechazados=M motivos=<quien:motivo,...>`, con el estado de la
 llamada (`ok tokens=...`, `negativa`, `error-cli-<código> <subtipo>
-[<terminal_reason>] [http-<n>]`, `sin-clave-del-modelo` o `sin-respuesta`; `cortada=<bytes>` si pasó de 64
+[<terminal_reason>] [http-<n>]`, `error-cli-<código> sin-salida|sin-json|sin-subtipo`
+(`error-cli-124` si pasó de 900 s), `sin-clave-del-modelo` o `sin-respuesta`; `cortada=<bytes>` si pasó de 64
 KiB). El texto lleva, por revisora, las tablas de aceptados y rechazados y
 después el informe del modelo. Si `publicar` no encuentra o no puede leer el
 artefacto `revision-ia-hallazgos` (o su `check.json`), lo avisa en el log y
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 56a9b08311b325bc2ae4ea56f5d935b388191dc4..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-196a/revision/informe-revision-1-code-quality-reviewer.md  |  78 ++++++++++++++++---
 tareas/03-en-revision/TASK-196a/revision/informe-revision-1-rust-wasm-reviewer.md     |  52 ++++++++++---
 tareas/03-en-revision/TASK-196a/revision/informe-revision-2-code-quality-reviewer.md  |  28 +++++++
 tareas/03-en-revision/TASK-196a/revision/informe-revision-2-rust-wasm-reviewer.md     |  28 +++++++
 tareas/03-en-revision/TASK-196a/revision/peticion-revision-2-code-quality-reviewer.md | 449 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-196a/revision/peticion-revision-2-rust-wasm-reviewer.md    | 444 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-196a/tarea.md                                              |   8 +-
 7 files changed, 1062 insertions(+), 25 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

