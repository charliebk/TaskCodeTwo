# Peticion de revision — TASK-196a (ronda 1)

- Tarea: TASK-196a — ADR, workflow, lint y tests en el repo (parte a de TASK-196)
- Rama revisada: feature/task-196-revision-ia-sin-api-de-pago-subagente-o
- Rama base: develop
- Commit revisado (HEAD): 7feaf4749d0b149617c5dcda81aab14d57d0d6a8
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-196a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-196a/tarea.md
- tareas/03-en-revision/TASK-196a/planificacion/
- .github/workflows/revision-ia.yml
- docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md
- docs/ci/revision-ia.md

## Commits a revisar (git log develop..HEAD)

````
7feaf474 chore(TASK-196a): criterios y autorrevision
2b2b2bab feat(TASK-196a): revision IA con la suscripcion, sin la API de pago
cd3ae175 chore(TASK-196a): tarea en curso
````

## Diff de tu dominio (4 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.github/workflows/revision-ia.yml b/.github/workflows/revision-ia.yml
index 792f7181..a7bd649c 100644
--- a/.github/workflows/revision-ia.yml
+++ b/.github/workflows/revision-ia.yml
@@ -28,7 +28,8 @@
 #     (`abiertos/abiertos-<i>.json`); en `ligera` y `tope` no hay prompts y
 #     `consultar` no llama al modelo.
 #   - consultar (privilegio por el entorno `revisor`, sin checkout, solo
-#     ANTHROPIC_API_KEY): llama a la API de Anthropic (Messages, curl) una
+#     CLAUDE_CODE_OAUTH_TOKEN, la suscripcion de la persona: TASK-196a):
+#     llama al CLI de Claude Code (`claude -p`, sin herramientas) una
 #     vez por revisora con el modelo elegido y pasa cada respuesta, cortada
 #     a 64 KiB y en base64, por `outputs` (un hueco por revisora, hasta 6).
 #     Un job con privilegio no sube artefactos (lint).
@@ -497,13 +498,19 @@ jobs:
       e4: ${{ steps.modelo.outputs.e4 }}
       e5: ${{ steps.modelo.outputs.e5 }}
     steps:
+      # El CLI de Claude Code, fijado a una version, en un paso sin secretos:
+      # lo que ejecute la instalacion no ve el token (TASK-196a).
+      - name: Instalar el CLI de Claude Code
+        run: npm install -g --no-fund --no-audit @anthropic-ai/claude-code@2.1.346
       - name: Consultar al modelo
         id: modelo
         env:
           GH_TOKEN: ${{ github.token }}
           REPO: ${{ github.repository }}
           RUN_ID: ${{ github.run_id }}
-          ANTHROPIC_API_KEY: ${{ secrets.ANTHROPIC_API_KEY }}
+          # La suscripcion de la persona (`claude setup-token`), no la API de
+          # pago: sin gasto extra (TASK-196a, adenda en F1-8).
+          CLAUDE_CODE_OAUTH_TOKEN: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}
         run: |
           set -euo pipefail
           dir="$RUNNER_TEMP/revision-ia"
@@ -514,6 +521,10 @@ jobs:
             echo "::warning::revision-ia: no se lee el artefacto revision-ia-prompts; validar lo dira como sin-respuesta"
             exit 0
           fi
+          # El modelo lee el diff del PR: ni el token de GitHub ni otra clave
+          # llegan a su proceso, y una clave de API nunca (el CLI la
+          # preferiria al token y cobraria).
+          unset GH_TOKEN ANTHROPIC_API_KEY
           huecos=6
           tope=65536
           while IFS="$(printf '\t')" read -r i rid modelo; do
@@ -524,36 +535,25 @@ jobs:
             fi
             texto="$RUNNER_TEMP/texto-$i.md"
             : > "$texto"
-            if [ -z "$ANTHROPIC_API_KEY" ]; then
+            if [ -z "$CLAUDE_CODE_OAUTH_TOKEN" ]; then
               estado="sin-clave-del-modelo"
             else
-              # Messages API (anthropic-version 2026-10-21). Con sonnet y opus,
-              # fallbacks "default" ante una negativa del clasificador; haiku
-              # no tiene fallback del servidor.
-              cuerpo="$RUNNER_TEMP/cuerpo-$i.json"
-              cabeceras=(-H "content-type: application/json" -H "x-api-key: $ANTHROPIC_API_KEY" -H "anthropic-version: 2026-10-21")
-              case "$modelo" in
-                claude-haiku-*)
-                  jq -n --arg m "$modelo" --rawfile p "$dir/prompts/$i.md" '{model: $m, max_tokens: 16000, output_config: {effort: "high"}, messages: [{role: "user", content: $p}]}' > "$cuerpo" ;;
-                *)
-                  cabeceras+=(-H "anthropic-beta: server-side-fallback-2026-07-01")
-                  jq -n --arg m "$modelo" --rawfile p "$dir/prompts/$i.md" '{model: $m, max_tokens: 16000, output_config: {effort: "high"}, fallbacks: "default", messages: [{role: "user", content: $p}]}' > "$cuerpo" ;;
-              esac
+              # Sin herramientas (ni las integradas ni MCP) y en un turno: el
+              # modelo solo devuelve texto, aunque el diff le pida otra cosa.
               respuesta="$RUNNER_TEMP/respuesta-$i.json"
-              codigo=$(curl -sS --max-time 900 -o "$respuesta" -w '%{http_code}' "${cabeceras[@]}" --data-binary "@$cuerpo" https://api.anthropic.com/v1/messages) || codigo=000
-              parada=$(jq -r '.stop_reason // ""' "$respuesta" 2>/dev/null || echo "")
-              if [ "$codigo" != 200 ]; then
-                # Tipo y mensaje de error de la API, en una linea, con la clave
-                # sustituida si apareciera (jq la lee del entorno, no de argv) y
-                # recortado a 200 caracteres, no bytes.
-                motivo=$(jq -r '[.error.type, .error.message] | map(select(type == "string" and . != "")) | join(": ") | gsub("[\r\n]"; " ") | split(env.ANTHROPIC_API_KEY) | join("***") | .[0:200]' "$respuesta" 2>/dev/null || true)
-                estado="error-http-$codigo ${motivo:-sin-cuerpo}"
-              elif [ "$parada" = refusal ]; then
-                estado="negativa"
+              codigo=0
+              claude -p --model "$modelo" --output-format json --tools "" \
+                --disallowedTools "mcp__*" --strict-mcp-config --max-turns 1 \
+                < "$dir/prompts/$i.md" > "$respuesta" 2> "$RUNNER_TEMP/cli-$i.err" || codigo=$?
+              error=$(jq -r 'if .is_error == false then "" else (.subtype // "sin-subtipo") end' "$respuesta" 2>/dev/null || echo "sin-json")
+              if [ "$codigo" != 0 ] || [ -n "$error" ]; then
+                # Solo el codigo y el subtipo: el texto del CLI no se copia
+                # (podria traer datos del PR) ni cuenta como respuesta.
+                estado="error-cli-$codigo ${error:-sin-subtipo}"
               else
-                estado="ok($parada) tokens=$(jq -r '"\(.usage.input_tokens)+\(.usage.output_tokens)"' "$respuesta")"
+                estado="ok tokens=$(jq -r '"\(.usage.input_tokens)+\(.usage.output_tokens)"' "$respuesta")"
                 completo="$RUNNER_TEMP/completo-$i.md"
-                jq -r '[.content[] | select(.type == "text") | .text] | join("\n")' "$respuesta" > "$completo"
+                jq -r '.result // ""' "$respuesta" > "$completo"
                 bytes=$(wc -c < "$completo")
                 if [ "$bytes" -le "$tope" ]; then
                   cp "$completo" "$texto"
diff --git a/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md b/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
index 4ba75a84..ebc9db68 100644
--- a/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
+++ b/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
@@ -980,3 +980,14 @@ La comparación juzga, por tanto, los agentes de diseño, la revisión y los
 modelos, no las skills de implementación ni de diseño; el orquestador
 (F4-4) consumiendo la selección; el revisor en CI con dominios en un PR real
 (E2E).
+
+## Adenda (TASK-196a) — el modelo se consulta con el CLI de Claude Code
+
+`modelo-api` (`claude-haiku-5-5`, `claude-sonnet-5-5`, `claude-opus-5-5`)
+pasa ahora a `claude -p --model` en el job `consultar`, autenticado con la
+suscripción de la persona, no a la Messages API: la decisión y su
+contención están en la adenda TASK-196a de
+[F1-8](F1-8-seguridad-modelo-de-amenazas.md). Se pierden `effort: high` y
+el `fallbacks: "default"` del servidor ante una negativa: el CLI no los
+expone, y una negativa queda como respuesta sin bloque válido (la revisora
+sale `incompleta` en `validar`).
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index aaf3871d..904d4579 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -1035,3 +1035,48 @@ Tests: `git::puerto::tests::los_hooks_de_la_persona_solo_en_commit_y_push` y
 `tests/git_push.rs::guardar_y_push_corren_los_hooks_del_proyecto`;
 `tests/seguridad.rs` (SEG-05) sigue en verde.
 
+
+## Adenda (TASK-196a) — revisión IA con la suscripción, sin la API de pago
+
+Decisión de Carlos (2026-12-14): el revisor de CI **no usa la API de pago**
+de Anthropic. El job `consultar` de `revision-ia.yml` llama al CLI de Claude
+Code (`claude -p`, versión fijada e instalada con npm en un paso sin
+secretos) autenticado con `CLAUDE_CODE_OAUTH_TOKEN`, el token de la
+suscripción de la persona (`claude setup-token`), guardado en el entorno
+`revisor`. La rama `curl` a la Messages API con `ANTHROPIC_API_KEY` se
+quita, no queda de respaldo. Motivo: la regla de no gastar (el lote de
+TASK-091 no podía integrar nada) y que, si estuvieran la clave y el token,
+el CLI usaría la clave y cobraría sin avisar.
+
+| Vía | Decisión |
+|---|---|
+| **A. `consultar` con el CLI y el token de la suscripción** | **Elegida**: cambia solo el transporte de un paso; el contrato `r<i>`/`e<i>`, `validar`, `publicar` y la puerta de `tc2 review`, `auto` y `lote` (el check `revision-ia` de la App revisora, por su origen) no cambian |
+| B. Un subagente local revisa y la máquina publica el check con la clave de la App revisora | Descartada: es la D5b que F1-6 ya descartó (el agente leería la clave y publicaría `revision-ia` como revisor: se autoaprobaría) y la adenda 3 de esta F1-8; duplicaría `preparar` y `validar` en local y ataría `lote`, que corre desatendido, al arnés de Claude Code |
+| C. `anthropics/claude-code-action` en `consultar` | Descartada: ampliar `ACCIONES_ADMITIDAS` con código de terceros en un job con privilegio, que además trae herramientas y acceso al repo que `consultar` no debe tener |
+
+Contención, porque el token de la suscripción tiene más alcance que una
+clave de API y el modelo lee el diff del PR (inyección de prompt):
+
+- El CLI corre sin herramientas (`--tools ""`, `--disallowedTools "mcp__*"`,
+  `--strict-mcp-config`) y en un solo turno (`--max-turns 1`): solo devuelve
+  texto, que sigue entrando únicamente por `tc2 hallazgos validar`.
+- Antes de la llamada se quitan del entorno `GH_TOKEN` y `ANTHROPIC_API_KEY`;
+  el job sigue sin checkout y con `actions: read`.
+- Una respuesta con código de salida distinto de 0 o `is_error` no cuenta:
+  el estado es `error-cli-<código> <subtipo>` y el hueco queda vacío (la
+  revisión sale `incompleta`), sin copiar el texto del CLI.
+- Sin el token, `sin-clave-del-modelo`: nunca hay un camino que pague.
+
+El coste pasa de «por token» a la cuota de la suscripción (ventanas de 5 h),
+que escala con tareas × revisoras × rondas de un lote; si se agota, la
+revisión sale `incompleta` y la puerta no se abre (falla cerrada).
+
+Comprobación en el repo, no en la configuración de un entorno: el lint
+(`xtask/src/workflows.rs`, `sin_api_de_pago`) da error si vuelve
+`ANTHROPIC_API_KEY` (variable o secreto) o una llamada a `api.anthropic.com`
+en cualquier job (test `la_api_de_pago_no_vuelve_al_revisor`), y
+`el_workflow_del_revisor_pasa_el_lint` fija que solo `consultar` lee
+`CLAUDE_CODE_OAUTH_TOKEN`. La puerta solo cuenta un `revision-ia` de la App
+revisora configurada (`revisor_id`): `tests/lote.rs::una_revision_de_otra_app_no_integra`.
+El ensayo real (token en el entorno `revisor` del repo E2E y un lote de 2
+tareas) es TASK-196b.
diff --git a/docs/ci/revision-ia.md b/docs/ci/revision-ia.md
index b1921f86..8171d7da 100644
--- a/docs/ci/revision-ia.md
+++ b/docs/ci/revision-ia.md
@@ -18,7 +18,7 @@ cada ronda: `tc2 hallazgos ronda` (F6-6, «Rondas»). Clases de jobs y secretos:
 | Job | Clase (F1-8) | Permisos | Qué hace |
 |---|---|---|---|
 | `preparar` | ejecuta | `contents: read`, `actions: read`; sin secretos | saca la base (`base`, por defecto `develop`), el plugin taskcode a un SHA fijado y el código de `tc2` a la versión del workflow, y compila `tc2`; trae el head del PR **como dato** (`git fetch` de su SHA, sin checkout, autenticado con el `GITHUB_TOKEN` del job; ver «Credenciales del fetch»); baja `informe-verificacion-<perfil>` del run de `verificacion`, o del run que ejecutó el perfil si ese run lo reutilizó de la caché (ver «Informe de una verificación reutilizada»), con tope de 1 MiB del zip y 64 KiB del JSON; saca las rutas con `git -c core.quotepath=false diff --name-only -z` y corre `tc2 revisoras --rutas <fichero> --nul` (rutas literales separadas por NUL, también las no ASCII), y escribe un prompt por revisora; sube el artefacto `revision-ia-prompts` (prompts, el diff recortado que vio cada revisora en `diffs/<i>.txt` y el informe) |
-| `consultar` | privilegio, por el entorno `revisor` | `actions: read`; sin checkout; solo `ANTHROPIC_API_KEY` | llama a la API de Anthropic una vez por revisora y pasa cada respuesta a `validar` por `outputs` (ver «Hallazgos con evidencia») |
+| `consultar` | privilegio, por el entorno `revisor` | `actions: read`; sin checkout; solo `CLAUDE_CODE_OAUTH_TOKEN` | llama al CLI de Claude Code (`claude -p`, sin herramientas) una vez por revisora, con la suscripción de la persona, y pasa cada respuesta a `validar` por `outputs` (ver «Hallazgos con evidencia») |
 | `validar` | ejecuta | `contents: read`, `actions: read`; sin secretos | compila `tc2` de la misma versión que `preparar` (no se pasan binarios entre jobs), pasa cada respuesta por `tc2 hallazgos validar` contra el diff de su revisora, las junta con `tc2 hallazgos veredicto` (`check.json` y lotes `anotaciones-<k>.json`) y sube `revision-ia-hallazgos` |
 | `publicar` (`revision-ia`) | privilegio, por el entorno `revisor` | `actions: read`; sin checkout; solo la App del revisor | lee `revision-ia-hallazgos` como dato y publica tal cual su `check.json` como check-run `revision-ia` con la App del revisor (conclusión `success` o `failure`), y después cada lote de anotaciones con un `PATCH`; sin `check.json` legible, `failure` con veredicto `incompleta` |
 
@@ -79,19 +79,20 @@ en ese paso. Así no aparece en la línea de órdenes, no se escribe en
 
 ## Cómo se invoca el modelo
 
-`curl` a la Messages API (`POST https://api.anthropic.com/v1/messages`) en
-el job `consultar`, con `x-api-key: $ANTHROPIC_API_KEY` y
-`anthropic-version: 2026-10-21` (decisión D1 de TASK-049: clave de API como
-secreto del entorno, no Claude Code en el runner). Cuerpo:
-`{model, max_tokens: 16000, output_config: {effort: "high"}, messages}`,
-sin `temperature` (la versión 2026-10-21 la rechaza). Con Sonnet y Opus va
-además `fallbacks: "default"` con `anthropic-beta:
-server-side-fallback-2026-07-01`, por si el clasificador del modelo se
-niega; Haiku no tiene fallback del servidor. Se comprueba `stop_reason`
-antes de leer el texto (`refusal` sale como `negativa`).
+El CLI de Claude Code en el job `consultar` (adenda TASK-196a de F1-8: la
+suscripción de la persona, nunca la API de pago). Se instala con npm a una
+versión fijada en un paso sin secretos y se llama una vez por revisora:
+`claude -p --model <id> --output-format json --tools "" --disallowedTools
+"mcp__*" --strict-mcp-config --max-turns 1`, con el prompt por la entrada
+estándar y autenticado con `CLAUDE_CODE_OAUTH_TOKEN`. Antes se quitan del
+entorno `GH_TOKEN` y `ANTHROPIC_API_KEY` (el CLI preferiría la clave y
+cobraría). El texto sale de `.result`; un código de salida distinto de 0 o
+`is_error` da `error-cli-<código> <subtipo>` y el hueco vacío. El lint
+(`sin_api_de_pago`) da error si `ANTHROPIC_API_KEY` o `api.anthropic.com`
+vuelven al workflow.
 
 Modelo: la columna «Revisión» de `tabla-modelo` (carril efectivo y
-complejidad de la tarea) y S15. Ids de la API: `haiku` →
+complejidad de la tarea) y S15. Ids del modelo: `haiku` →
 `claude-haiku-5-5`, `sonnet` → `claude-sonnet-5-5`, `opus` →
 `claude-opus-5-5`. La tarea sale de la rama del PR (`feature/task-NNN-...`)
 leída en `taskcodetwo/tareas`; sin tarea, complejidad `media` con aviso.
@@ -107,7 +108,9 @@ leída en `taskcodetwo/tareas`; sin tarea, complejidad `media` con aviso.
    entorno:
    - `TC2_APP_REVISOR_ID`: id numérico de la App;
    - `TC2_APP_REVISOR_CLAVE`: su clave privada PEM completa;
-   - `ANTHROPIC_API_KEY`: la clave de la API de Anthropic.
+   - `CLAUDE_CODE_OAUTH_TOKEN`: el token de la suscripción de la persona,
+     que saca ella con `claude setup-token` (no el agente). Nunca
+     `ANTHROPIC_API_KEY`: el lint lo rechaza.
    Las claves no pasan por el chat ni por ningún fichero del repo.
 3. **El llamador** en la rama por defecto, con `secrets: inherit`. Es la
    única excepción a la regla R9 de F1-8 (adenda F6-3): GitHub solo entrega
@@ -166,7 +169,7 @@ commit (o del de la entrada `tc2-sha`).
 
 **Sin secretos sale limpio**: sin `TC2_APP_REVISOR_ID` o
 `TC2_APP_REVISOR_CLAVE`, `publicar` termina en verde con un aviso y no
-publica nada. Con la App y sin `ANTHROPIC_API_KEY`, publica el check
+publica nada. Con la App y sin `CLAUDE_CODE_OAUTH_TOKEN`, publica el check
 en `failure` (veredicto `incompleta`: no hubo revisión) con la selección y, por revisora, `sin-clave-del-modelo` y su
 respuesta vacía rechazada (`respuesta:sin-bloque`). Este repo
 no activa aún el llamador: hasta que existan la App y el entorno, solo
@@ -449,8 +452,8 @@ F6-6 (decisión 3 de TASK-052).
 
 ## Límites conocidos
 
-- Sin saldo en la API de Anthropic, `revision-ia` sale siempre en rojo
-  `incompleta` (es lo honesto: no hubo revisión); el título lo distingue de
+- Con la cuota de la suscripción agotada (o el token caducado),
+  `revision-ia` sale en rojo `incompleta` (es lo honesto: no hubo revisión); el título lo distingue de
   un rojo por hallazgos.
 - Si un `PATCH` de un lote falla a medias, el check ya está publicado con su
   conclusión y le faltan anotaciones; el job `publicar` sale en rojo.
````

## Excluido del diff (9 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-196a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196a/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196a/tarea.md                                                       | 15 +++++++++++----
 9 files changed, 11 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

