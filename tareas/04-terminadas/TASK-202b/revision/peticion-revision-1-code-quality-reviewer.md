# Peticion de revision — TASK-202b (ronda 1)

- Tarea: TASK-202b — workflow sin plugin externo y E2E (parte b de TASK-202)
- Rama revisada: fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
- Rama base: develop
- Commit revisado (HEAD): b0e017bd57aa982017b50e46e091047d94904c22
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-202b (criterios de aceptacion y plan)
- Alcance: completa (motivo: primera ronda de revision)

## Instrucciones para el agente revisor

Eres un revisor INDEPENDIENTE del agente que implemento. Tu trabajo es
reproducir empiricamente, no leer el diff y opinar: clona el repo a un
directorio temporal, corre la suite tu mismo (salvo que esta
peticion ya traiga la verificacion de la ronda en verde para el commit revisado;
entonces vale ese resultado) y construye el caso que
rompe el codigo antes de reportarlo. Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. Vuelca tu salida en el
informe de esta ronda (informe-revision-1-code-quality-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-202b/tarea.md
- tareas/03-en-revision/TASK-202b/planificacion/
- .github/workflows/revision-ia.yml
- docs/ci/revision-ia.md

## Commits a revisar (git log develop..HEAD)

````
b0e017bd update(fix): develop -> fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
a63eb273 chore(TASK-202b): criterio y autorrevision
76700bed chore(TASK-202b): E2E trasladado a TASK-204 por decision de la persona
d0f9185d fix(TASK-202b): revision-ia lee las revisoras del plugin de TaskCodeTwo
771b2b39 chore(TASK-202b): tarea en curso
a11315bd merge(TASK-202b): develop en fix/task-202-skills-revisoras-en-el-plugin-de-taskcod para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.github/workflows/revision-ia.yml b/.github/workflows/revision-ia.yml
index e91695c1..eba400a7 100644
--- a/.github/workflows/revision-ia.yml
+++ b/.github/workflows/revision-ia.yml
@@ -10,8 +10,8 @@
 # ronda: `tc2 hallazgos ronda` la decide con el check anterior (F6-6).
 # Cuatro jobs, cada uno en su clase de F1-8:
 #   - preparar (lee, sin secretos ni escritura: contents, actions y checks): saca la
-#     base (nunca el head del PR), el plugin taskcode a un SHA fijado y el
-#     codigo de tc2 a la version de este workflow; trae el head como dato
+#     base (nunca el head del PR) y el codigo de tc2 a la version de este
+#     workflow, con las revisoras de su plugin (`plugin/skills`, TASK-202); trae el head como dato
 #     (`git fetch` de su SHA, sin checkout) para el diff; baja el informe de
 #     verificacion (F5-4) del run de `verificacion` (o, si ese run reutilizo
 #     el perfil de la cache por arbol, del run que lo ejecuto: TASK-137)
@@ -103,24 +103,8 @@ on:
         description: Perfil del informe de verificacion que se cita (artefacto informe-verificacion-<perfil>)
         type: string
         default: completa
-      plugin-repo:
-        description: Repositorio del plugin taskcode
-        type: string
-        default: charliebk/TaskCode
-      plugin-sha:
-        description: SHA fijado del plugin (v0.16.2)
-        type: string
-        default: b044e75ebbfa318c93bd4c864a877fd7f6815c23
-      plugin-ruta:
-        description: Carpeta del plugin dentro de su repositorio
-        type: string
-        default: taskcode-marketplace/plugins/taskcode-plugin
-      plugin-nombre:
-        description: Prefijo de los ids del plugin
-        type: string
-        default: taskcode-plugin
       tc2-sha:
-        description: SHA de TaskCodeTwo con el que se compila tc2; vacio, el de este workflow
+        description: SHA de TaskCodeTwo con el que se compila tc2 y del que salen las revisoras; vacio, el de este workflow
         type: string
         default: ""
       tope-diff:
@@ -160,7 +144,7 @@ jobs:
           fi
           case "$sha" in
             [0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]*) ;;
-            *) echo "revision-ia: version de tc2 desconocida ($sha); pasa tc2-sha" >&2; exit 1 ;;
+            *) echo "revision-ia: version de tc2 desconocida ($sha); pasa tc2-sha (fija tambien las revisoras)" >&2; exit 1 ;;
           esac
           echo "sha=$sha" >> "$GITHUB_OUTPUT"
       # La base, con historia para el merge-base; nunca el head del PR.
@@ -170,12 +154,6 @@ jobs:
           ref: ${{ inputs.base }}
           fetch-depth: 0
           path: base
-      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
-        with:
-          persist-credentials: false
-          repository: ${{ inputs.plugin-repo }}
-          ref: ${{ inputs.plugin-sha }}
-          path: plugin
       - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
         with:
           persist-credentials: false
@@ -357,8 +335,10 @@ jobs:
           RAMA: ${{ inputs.rama }}
           PR: ${{ inputs.pr }}
           PERFIL: ${{ inputs.perfil }}
-          PLUGIN: ${{ github.workspace }}/plugin/${{ inputs.plugin-ruta }}
-          PLUGIN_NOMBRE: ${{ inputs.plugin-nombre }}
+          # Las revisoras salen del plugin de TaskCodeTwo, al mismo SHA que tc2
+          # (TASK-202): un repo externo no entra en la seleccion.
+          PLUGIN: ${{ github.workspace }}/tc2-src/plugin
+          PLUGIN_NOMBRE: taskcodetwo
           TOPE: ${{ inputs.tope-diff }}
         run: |
           set -eu
@@ -446,7 +426,7 @@ jobs:
             head -c "$TOPE" "$RUNNER_TEMP/diff-$i.txt" > "$RUNNER_TEMP/diff-$i-cortado.txt"
             # F6-4: el diff tal como lo ve el modelo, para anclar sus hallazgos.
             cp "$RUNNER_TEMP/diff-$i-cortado.txt" "$salida/diffs/$i.txt"
-            # SKILL.md de la base: del plugin fijado o de la rama base.
+            # SKILL.md de la revisora: del plugin de tc2-src o de la rama base.
             partes=()
             if [ -f "$skill" ]; then
               partes+=(--skill "$skill")
diff --git a/docs/ci/revision-ia.md b/docs/ci/revision-ia.md
index 3edf8cc8..da16c28c 100644
--- a/docs/ci/revision-ia.md
+++ b/docs/ci/revision-ia.md
@@ -17,7 +17,7 @@ cada ronda: `tc2 hallazgos ronda` (F6-6, «Rondas»). Clases de jobs y secretos:
 
 | Job | Clase (F1-8) | Permisos | Qué hace |
 |---|---|---|---|
-| `preparar` | ejecuta | `contents: read`, `actions: read`; sin secretos | saca la base (`base`, por defecto `develop`), el plugin taskcode a un SHA fijado y el código de `tc2` a la versión del workflow, y compila `tc2`; trae el head del PR **como dato** (`git fetch` de su SHA, sin checkout, autenticado con el `GITHUB_TOKEN` del job; ver «Credenciales del fetch»); baja `informe-verificacion-<perfil>` del run de `verificacion`, o del run que ejecutó el perfil si ese run lo reutilizó de la caché (ver «Informe de una verificación reutilizada»), con tope de 1 MiB del zip y 64 KiB del JSON; saca las rutas con `git -c core.quotepath=false diff --name-only -z` y corre `tc2 revisoras --rutas <fichero> --nul` (rutas literales separadas por NUL, también las no ASCII), y escribe un prompt por revisora; sube el artefacto `revision-ia-prompts` (prompts, el diff recortado que vio cada revisora en `diffs/<i>.txt` y el informe) |
+| `preparar` | ejecuta | `contents: read`, `actions: read`; sin secretos | saca la base (`base`, por defecto `develop`) y el código de `tc2` a la versión del workflow, y compila `tc2`; las revisoras salen de su plugin (`tc2-src/plugin`, prefijo `taskcodetwo`; TASK-202); trae el head del PR **como dato** (`git fetch` de su SHA, sin checkout, autenticado con el `GITHUB_TOKEN` del job; ver «Credenciales del fetch»); baja `informe-verificacion-<perfil>` del run de `verificacion`, o del run que ejecutó el perfil si ese run lo reutilizó de la caché (ver «Informe de una verificación reutilizada»), con tope de 1 MiB del zip y 64 KiB del JSON; saca las rutas con `git -c core.quotepath=false diff --name-only -z` y corre `tc2 revisoras --rutas <fichero> --nul` (rutas literales separadas por NUL, también las no ASCII), y escribe un prompt por revisora; sube el artefacto `revision-ia-prompts` (prompts, el diff recortado que vio cada revisora en `diffs/<i>.txt` y el informe) |
 | `consultar` | privilegio, por el entorno `revisor` | `actions: read`; sin checkout; solo `CLAUDE_CODE_OAUTH_TOKEN` | llama al CLI de Claude Code (`claude -p`, sin herramientas) una vez por revisora, con la suscripción de la persona, y pasa cada respuesta a `validar` por `outputs` (ver «Hallazgos con evidencia») |
 | `validar` | ejecuta | `contents: read`, `actions: read`; sin secretos | compila `tc2` de la misma versión que `preparar` (no se pasan binarios entre jobs), pasa cada respuesta por `tc2 hallazgos validar` contra el diff de su revisora, las junta con `tc2 hallazgos veredicto` (`check.json` y lotes `anotaciones-<k>.json`) y sube `revision-ia-hallazgos` |
 | `publicar` (`revision-ia`) | privilegio, por el entorno `revisor` | `actions: read`; sin checkout; solo la App del revisor | lee `revision-ia-hallazgos` como dato y publica tal cual su `check.json` como check-run `revision-ia` con la App del revisor (conclusión `success` o `failure`), y después cada lote de anotaciones con un `PATCH`; sin `check.json` legible, `failure` con veredicto `incompleta` |
@@ -188,10 +188,16 @@ daría ejecuciones sin check.
 | `rama` | `""` | rama del PR; solo para sacar `TASK-NNN` con una expresión fija |
 | `base` | `develop` | rama base: configuración y skills del proyecto |
 | `perfil` | `completa` | perfil del informe que se cita |
-| `plugin-repo`, `plugin-sha`, `plugin-ruta`, `plugin-nombre` | `charliebk/TaskCode`, `b044e75...` (v0.16.2), `taskcode-marketplace/plugins/taskcode-plugin`, `taskcode-plugin` | el plugin con las revisoras |
-| `tc2-sha` | `""` | commit de TaskCodeTwo para compilar `tc2`; vacío, el del workflow |
+| `tc2-sha` | `""` | commit de TaskCodeTwo para compilar `tc2` y del que salen las revisoras (`plugin/skills`); vacío, el del workflow |
 | `tope-diff` | `120000` | bytes de diff por revisora |
 
+Desde TASK-202 ya no hay entradas `plugin-repo`, `plugin-sha`, `plugin-ruta`
+ni `plugin-nombre`: el plugin con las revisoras es el de TaskCodeTwo, al mismo
+SHA que `tc2`, y el lint (`revisoras_del_propio_tc2` en
+`xtask/src/workflows.rs`) rechaza que vuelva un checkout de otro repositorio.
+**Al subir el `@sha` del llamador a uno posterior, quita esas entradas del
+`with:`**: GitHub rechaza una entrada no declarada y el PR se queda sin check.
+
 ## Probarlo de punta a punta (repo E2E)
 
 `workflow_run` toma el llamador de la rama por defecto, así que el E2E se
@@ -453,6 +459,13 @@ deja en el título, el resumen, las anotaciones y el informe de la carpeta de
 la tarea. La ejecución de la evidencia (adenda F6-4 de F1-8) no entra en
 F6-6 (decisión 3 de TASK-052).
 
+**Cambio de prefijo de las revisoras (TASK-202).** Los ids pasaron de
+`taskcode-plugin:<n>-reviewer` a `taskcodetwo:<n>-reviewer`. Un hallazgo
+abierto con el prefijo viejo no lo cierra la revisora con el nuevo: en un PR
+que ya tenía rondas antes de subir el `@sha` del llamador, la ronda siguiente
+se hace **completa** (sin equivalencia entre prefijos; decisión de la persona
+en TASK-202, adenda de [F1-15](../adr/F1-15-seleccion-de-skills-agentes-y-modelo.md)).
+
 ## Límites conocidos
 
 - Con la cuota de la suscripción agotada (o el token caducado),
````

## Excluido del diff (9 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-202b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202b/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202b/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202b/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202b/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202b/tarea.md                                                       | 16 ++++++++++++----
 9 files changed, 12 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

