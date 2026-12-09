# Peticion de revision — TASK-180a (ronda 1)

- Tarea: TASK-180a — tc2 carril y workflow que publica el check carril (parte a de TASK-180)
- Rama revisada: fix/task-180-publicar-el-check-carril-en-ci
- Rama base: develop
- Commit revisado (HEAD): 28aa5f5552f0c34327fc314f84f31ef2c268d8ca
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-180a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-180a/tarea.md
- tareas/03-en-revision/TASK-180a/planificacion/
- .github/workflows/carril.yml
- docs/ci/carril.md
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
28aa5f55 chore(TASK-180a): autorrevision
b19216a4 test(TASK-180a): carril con rutas por encima de la tarea y sin nada
40797500 feat(TASK-180a): tc2 carril y workflow que publica el check carril
22fa57cb chore(TASK-180a): tarea en curso
````

## Diff de tu dominio (4 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.github/workflows/carril.yml b/.github/workflows/carril.yml
new file mode 100644
index 00000000..bd501646
--- /dev/null
+++ b/.github/workflows/carril.yml
@@ -0,0 +1,211 @@
+# Workflow reutilizable del check `carril` (TASK-180a; ADR F1-5, F1-10
+# decision 1 y F1-8 D1b).
+#
+# `puertas.rs` exige `carril` en `main` y `develop`, publicado por la App de
+# Actions (15368): este workflow lo publica con el carril efectivo del PR.
+# El carril no lo decide el workflow: lo da `tc2 carril` con las rutas del
+# cambio, la tarea de la rama de estado y la politica de la base. Dos jobs,
+# cada uno en su clase de F1-8:
+#   - calcular (ejecuta: contents y actions de lectura, sin secretos): saca
+#     la base (nunca el head del PR) y el codigo de tc2 a la version de este
+#     workflow; trae el head como dato (`git fetch` de su SHA, sin checkout)
+#     para el diff de nombres y corre `tc2 carril --json`. No ejecuta nada
+#     del PR. Una politica de la base que no vale, o una ruta que no vale,
+#     dan `rechazada`: el check sale en rojo con el diagnostico.
+#   - publicar (privilegio: checks write, sin checkout): publica el check-run
+#     `carril` en el head con GITHUB_TOKEN (`success` con el carril en el
+#     titulo; `failure` si calcular no dio carril).
+# Imponer las puertas de cada carril (aprobacion del plan, revision-ia en
+# hotfix) es de TASK-180b: hoy el check dice el carril y falla cerrado.
+#
+# Uso desde el proyecto (fijado por SHA; `pull_request_target` corre el
+# llamador de la base, que el PR no puede cambiar, y el reutilizable nunca
+# saca el head):
+#   on:
+#     pull_request_target:
+#       branches: [develop, main]
+#       types: [opened, synchronize, reopened]
+#   permissions: {}
+#   jobs:
+#     carril:
+#       permissions: { contents: read, actions: read, checks: write }
+#       uses: charliebk/TaskCodeTwo/.github/workflows/carril.yml@<sha>
+#       with:
+#         head-sha: ${{ github.event.pull_request.head.sha }}
+#         base: ${{ github.event.pull_request.base.ref }}
+#         rama: ${{ github.event.pull_request.head.ref }}
+# Guia: docs/ci/carril.md. El lint de lista blanca (perfil carril) esta en
+# xtask/src/workflows.rs.
+name: carril
+
+on:
+  workflow_call:
+    inputs:
+      head-sha:
+        description: SHA del head del PR (github.event.pull_request.head.sha); solo como dato
+        type: string
+        required: true
+      base:
+        description: Rama base del PR, de la que sale la politica de carriles
+        type: string
+        default: develop
+      rama:
+        description: Rama del PR (dato del autor; solo se usa para sacar TASK-NNN con una expresion fija)
+        type: string
+        default: ""
+      tc2-sha:
+        description: SHA de TaskCodeTwo con el que se compila tc2; vacio, el de este workflow
+        type: string
+        default: ""
+
+permissions: {}
+
+jobs:
+  calcular:
+    name: calcular
+    runs-on: ubuntu-latest
+    timeout-minutes: 30
+    permissions:
+      contents: read
+      actions: read
+    outputs:
+      conclusion: ${{ steps.carril.outputs.conclusion }}
+      titulo: ${{ steps.carril.outputs.titulo }}
+      resumen: ${{ steps.carril.outputs.resumen }}
+    steps:
+      - name: Version de tc2
+        id: version
+        env:
+          GH_TOKEN: ${{ github.token }}
+          REPO: ${{ github.repository }}
+          RUN_ID: ${{ github.run_id }}
+          FORZADA: ${{ inputs.tc2-sha }}
+        run: |
+          set -eu
+          if [ -n "$FORZADA" ]; then
+            sha="$FORZADA"
+          else
+            # Como en revision-ia.yml: `github.job_workflow_sha` llega vacio
+            # en el reutilizable; se lee de la propia ejecucion.
+            sha=$(gh api --method GET "repos/$REPO/actions/runs/$RUN_ID" --jq '[.referenced_workflows[]? | select(.path | startswith("charliebk/TaskCodeTwo/.github/workflows/carril.yml@")) | .sha] | unique | if length == 1 then .[0] else "" end') || sha=""
+          fi
+          case "$sha" in
+            [0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]*) ;;
+            *) echo "carril: version de tc2 desconocida ($sha); pasa tc2-sha" >&2; exit 1 ;;
+          esac
+          echo "sha=$sha" >> "$GITHUB_OUTPUT"
+      # La base, con historia para el merge-base; nunca el head del PR.
+      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
+        with:
+          persist-credentials: false
+          ref: ${{ inputs.base }}
+          fetch-depth: 0
+          path: base
+      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
+        with:
+          persist-credentials: false
+          repository: charliebk/TaskCodeTwo
+          ref: ${{ steps.version.outputs.sha }}
+          path: tc2-src
+      - name: Compilar tc2
+        working-directory: tc2-src
+        run: |
+          set -eu
+          rustup toolchain install
+          cargo build --locked -p tc2
+          echo "$PWD/target/debug" >> "$GITHUB_PATH"
+      # Como en revision-ia.yml: el GITHUB_TOKEN (solo lectura) va en la
+      # cabecera por variables de entorno de git, ni en argv ni en el log.
+      - name: Head del PR como dato
+        env:
+          HEAD_SHA: ${{ inputs.head-sha }}
+          BASE: ${{ inputs.base }}
+          TOKEN: ${{ github.token }}
+          SERVIDOR: ${{ github.server_url }}
+        run: |
+          set -eu
+          case "$HEAD_SHA" in
+            *[!0-9a-f]*|'') echo "carril: head-sha no valido" >&2; exit 1 ;;
+          esac
+          auth=$(printf 'x-access-token:%s' "$TOKEN" | base64 -w0)
+          echo "::add-mask::$auth"
+          export GIT_CONFIG_COUNT=1
+          export GIT_CONFIG_KEY_0="http.$SERVIDOR/.extraheader"
+          export GIT_CONFIG_VALUE_0="AUTHORIZATION: basic $auth"
+          git -C base fetch --no-tags -q origin "$HEAD_SHA"
+          git -C base fetch --no-tags -q origin '+refs/heads/taskcodetwo/tareas:refs/remotes/origin/taskcodetwo/tareas' || echo "sin rama de estado: el carril va sin tarea"
+          git -C base rev-parse -q --verify "origin/$BASE" > /dev/null
+      - name: Carril efectivo
+        id: carril
+        env:
+          HEAD_SHA: ${{ inputs.head-sha }}
+          BASE: ${{ inputs.base }}
+          RAMA: ${{ inputs.rama }}
+        run: |
+          set -eu
+          salida="$RUNNER_TEMP/carril"
+          mkdir -p "$salida"
+          # Rutas literales separadas por NUL (sin -z git escapa lo no ASCII).
+          git -c core.quotepath=false --literal-pathspecs -C base diff --name-only -z --no-renames "origin/$BASE...$HEAD_SHA" > "$salida/rutas.txt"
+          tarea=()
+          id=$(printf '%s' "$RAMA" | sed -nE 's#^(feature|fix|hotfix)/task-([0-9]{3,}[a-z]?)-.*#TASK-\2#p')
+          if [ -n "$id" ]; then tarea=(--tarea "$id"); fi
+          codigo=0
+          (cd base && tc2 carril --json --rutas "$salida/rutas.txt" --nul "${tarea[@]}") > "$salida/carril.json" || codigo=$?
+          cat "$salida/carril.json"
+          resultado=$(jq -r '.resultado // "sin-informe"' "$salida/carril.json" 2>/dev/null || echo sin-informe)
+          if [ "$codigo" = 0 ] && [ "$resultado" = ok ]; then
+            conclusion=success
+            titulo=$(jq -r '"carril: \(.claves.carril)"' "$salida/carril.json")
+            resumen=$(jq -r '.claves | "carril=\(.carril) minimo=\(.minimo) declarado=\(.declarado) ruta=\(.ruta // "-") avisos=\(.avisos | join(","))"' "$salida/carril.json")
+          else
+            conclusion=failure
+            titulo="carril: sin carril ($resultado)"
+            resumen=$(jq -r '"\(.claves.motivo // "-"): \(.diagnostico // "")"' "$salida/carril.json" 2>/dev/null || echo "tc2 carril salio con $codigo sin informe")
+          fi
+          {
+            echo "conclusion=$conclusion"
+            echo "titulo=$titulo"
+            echo "resumen<<FIN_CARRIL"
+            printf '%s\n' "$resumen"
+            echo "FIN_CARRIL"
+          } >> "$GITHUB_OUTPUT"
+
+  publicar:
+    name: publicar
+    needs: [calcular]
+    if: always()
+    runs-on: ubuntu-latest
+    timeout-minutes: 5
+    permissions:
+      checks: write
+    steps:
+      - name: Publicar el check carril
+        env:
+          GH_TOKEN: ${{ github.token }}
+          REPO: ${{ github.repository }}
+          HEAD_SHA: ${{ inputs.head-sha }}
+          RESULTADO: ${{ needs.calcular.result }}
+          CONCLUSION: ${{ needs.calcular.outputs.conclusion }}
+          TITULO: ${{ needs.calcular.outputs.titulo }}
+          RESUMEN: ${{ needs.calcular.outputs.resumen }}
+          EJECUCION: ${{ github.server_url }}/${{ github.repository }}/actions/runs/${{ github.run_id }}
+        run: |
+          set -eu
+          case "$HEAD_SHA" in
+            *[!0-9a-f]*|'') echo "carril: head-sha no valido" >&2; exit 1 ;;
+          esac
+          # Solo `success` de calcular con su conclusion `success` da verde:
+          # cualquier otra cosa (job caido, sin salida) es rojo.
+          if [ "$RESULTADO" = success ] && [ "$CONCLUSION" = success ]; then
+            conclusion=success
+          else
+            conclusion=failure
+            if [ -z "$TITULO" ]; then TITULO="carril: incompleto (calcular: $RESULTADO)"; fi
+          fi
+          gh api --method POST "repos/$REPO/check-runs" \
+            -f name=carril -f head_sha="$HEAD_SHA" -f status=completed \
+            -f conclusion="$conclusion" -f details_url="$EJECUCION" \
+            -f "output[title]=$TITULO" \
+            -f "output[summary]=${RESUMEN:-sin resumen}" --jq '"check-run \(.id) app_id=\(.app.id) \(.name) \(.conclusion)"'
+          [ "$conclusion" = success ]
diff --git a/docs/ci/carril.md b/docs/ci/carril.md
new file mode 100644
index 00000000..517a5c35
--- /dev/null
+++ b/docs/ci/carril.md
@@ -0,0 +1,60 @@
+# El check `carril` (TASK-180a)
+
+`tc2 finish` y `tc2 release` miran las puertas de la base del PR, y en
+GitHub `main` y `develop` exigen el check `carril`, publicado por la App de
+Actions (ADR F1-5 y F1-10). Sin un workflow que lo publique, se quedan en
+`esperando` con `falta=carril`. El reutilizable
+[`carril.yml`](../../.github/workflows/carril.yml) lo publica.
+
+## Que hace
+
+1. **calcular** (solo lectura, sin secretos): saca la base (nunca el head
+   del PR) y compila tc2 a la version del workflow. Trae el head como dato,
+   para el `git diff --name-only` contra la base, y corre:
+
+   ```text
+   tc2 carril --json --rutas <rutas> --nul [--tarea TASK-NNN]
+   ```
+
+   La tarea sale del nombre de la rama (`feature|fix|hotfix/task-NNN-...`) y
+   se lee de la rama de estado.
+2. **publicar** (`checks: write`, sin checkout): publica el check-run
+   `carril` en el head con `GITHUB_TOKEN`.
+   - En verde, con el carril en el titulo y
+     `carril=... minimo=... declarado=...` en el resumen.
+   - En rojo si no hay carril: una politica de la base que no vale (falla
+     cerrado), una ruta que no vale o un job caido.
+
+El carril efectivo es el mayor entre el minimo por las rutas (con
+`rutas_carril` de la configuracion de la base) y el de la tarea. Imponer las
+puertas de cada carril (la aprobacion del plan en funcionalidad y riesgo
+alto, `revision-ia` en hotfix) es de TASK-180b.
+
+## Llamador
+
+En el proyecto, fijado por SHA. `pull_request_target` corre el llamador de la
+base, que el PR no puede cambiar (F1-8 D1b), y el reutilizable nunca saca el
+head:
+
+```yaml
+name: carril
+on:
+  pull_request_target:
+    branches: [develop, main]
+    types: [opened, synchronize, reopened]
+permissions: {}
+jobs:
+  carril:
+    permissions: { contents: read, actions: read, checks: write }
+    uses: charliebk/TaskCodeTwo/.github/workflows/carril.yml@<sha>
+    with:
+      head-sha: ${{ github.event.pull_request.head.sha }}
+      base: ${{ github.event.pull_request.base.ref }}
+      rama: ${{ github.event.pull_request.head.ref }}
+```
+
+## Limites
+
+- Solo GitHub. En GitLab, `carril` es un job del pipeline y queda fuera.
+- Un repo de la 0.16, sin la configuracion de la 2.0, da el check en rojo:
+  su `.taskcode/config.yml` no vale para tc2.
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index b0b122ec..5c89f264 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -13,6 +13,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 | [`autorrevision`](#autorrevision) | Adds a 4D self-review line to ## Autorrevision of a task in progress or under review. |
 | [`ayuda`](#ayuda) | Lists the tc2 commands or explains one; it is the same as docs/referencia.en.md. |
 | [`board`](#board) | Shows the task board by state. |
+| [`carril`](#carril) | Gives the effective lane of a change (paths and task) with the base policy; it is what the carril check publishes. |
 | [`compatible`](#compatible) | Says whether this tc2 supports a range of protocol versions. |
 | [`confiar`](#confiar) | Trusts a command from the repo configuration so tc2 can run it. |
 | [`descartar`](#descartar) | Discards a task with its reason, without deleting it. |
@@ -102,6 +103,14 @@ Shows the task board by state.
 tc2 board [--sin-plataforma] [--json]
 ```
 
+## carril
+
+Gives the effective lane of a change (paths and task) with the base policy; it is what the carril check publishes.
+
+```text
+tc2 carril [--json] --rutas <file|-> [--nul] [--tarea TASK-NNN]
+```
+
 ## compatible
 
 Says whether this tc2 supports a range of protocol versions.
diff --git a/docs/referencia.md b/docs/referencia.md
index b17eda96..3d062dcd 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -13,6 +13,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 | [`autorrevision`](#autorrevision) | Anota una linea de la autorrevision 4D en ## Autorrevision de una tarea en curso o en revision. |
 | [`ayuda`](#ayuda) | Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md. |
 | [`board`](#board) | Muestra el tablero de tareas por estado. |
+| [`carril`](#carril) | Da el carril efectivo de un cambio (rutas y tarea) con la politica de la base; es lo que publica el check carril. |
 | [`compatible`](#compatible) | Dice si este tc2 admite un rango de versiones del protocolo. |
 | [`confiar`](#confiar) | Confia en una orden de la configuracion del repo para que tc2 pueda ejecutarla. |
 | [`descartar`](#descartar) | Descarta una tarea con su motivo, sin borrarla. |
@@ -102,6 +103,14 @@ Muestra el tablero de tareas por estado.
 tc2 board [--sin-plataforma] [--json]
 ```
 
+## carril
+
+Da el carril efectivo de un cambio (rutas y tarea) con la politica de la base; es lo que publica el check carril.
+
+```text
+tc2 carril [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN]
+```
+
 ## compatible
 
 Dice si este tc2 admite un rango de versiones del protocolo.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-180a/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-180a/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-180a/tarea.md                                          | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Entorno` (crates/tc2/src/seleccion/carril.rs:36) ~ `Entorno` (crates/tc2/src/doctor/mod.rs:340), `Entorno` (crates/tc2/src/estimacion/mod.rs:184), `entorno` (crates/tc2/src/git/prueba.rs:50) y 14 mas
- `Args` (crates/tc2/src/seleccion/carril.rs:46) ~ `args` (crates/tc2/src/alta.rs:932), `Args` (crates/tc2/src/hallazgos/orden.rs:100), `args` (crates/tc2/src/hallazgos/orden.rs:187) y 4 mas
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/alta.rs:140), `uso` (crates/tc2/src/ciclo/mod.rs:96), `uso` (crates/tc2/src/git/guardar.rs:220) y 9 mas
- `args` (crates/tc2/src/seleccion/carril.rs:58) ~ `args` (crates/tc2/src/alta.rs:932), `Args` (crates/tc2/src/hallazgos/orden.rs:100), `args` (crates/tc2/src/hallazgos/orden.rs:187) y 4 mas
- `orden` (crates/tc2/src/seleccion/carril.rs:79) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 24 mas
- `paso` (crates/tc2/src/seleccion/carril.rs:85) ~ `Paso` (crates/tc2/src/auto/fase.rs:44), `paso` (crates/tc2/src/auto/mod.rs:171), `paso` (crates/tc2/src/estado/montaje.rs:161) y 12 mas
- `rutas_de` (crates/tc2/src/seleccion/orden.rs:445) ~ `ruta_de` (crates/tc2/src/instalacion.rs:249), `ruta_de` (crates/tc2/src/plataforma/http.rs:232)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Args` (crates/tc2/src/seleccion/carril.rs:46) ~ `args` (crates/tc2/src/seleccion/carril.rs:58)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/hallazgos/orden.rs:111): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/importar/mod.rs:261): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/metricas/mod.rs:89): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/plan/mod.rs:76): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/seleccion/orden.rs:368): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso_seleccion` (crates/tc2/src/seleccion/orden.rs:526): 100 %
- `orden` (crates/tc2/src/seleccion/carril.rs:79) ~ `orden` (crates/tc2/src/seleccion/orden.rs:436): 100 %
- `orden` (crates/tc2/src/seleccion/carril.rs:79) ~ `orden_seleccion` (crates/tc2/src/seleccion/orden.rs:558): 100 %
- `orden_carril` (crates/tc2/src/lib.rs:754) ~ `orden_revisoras` (crates/tc2/src/lib.rs:731): 92 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso_approve` (crates/tc2/src/plan/mod.rs:173): 86 %

