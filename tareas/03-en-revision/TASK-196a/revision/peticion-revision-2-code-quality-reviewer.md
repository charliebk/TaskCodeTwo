# Peticion de revision — TASK-196a (ronda 2)

- Tarea: TASK-196a — ADR, workflow, lint y tests en el repo (parte a de TASK-196)
- Rama revisada: feature/task-196-revision-ia-sin-api-de-pago-subagente-o
- Rama base: develop
- Commit revisado (HEAD): 56a9b08311b325bc2ae4ea56f5d935b388191dc4
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-196a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 7feaf4749d0b149617c5dcda81aab14d57d0d6a8 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (9 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-196a/tarea.md
- tareas/03-en-revision/TASK-196a/planificacion/
- .github/workflows/revision-ia.yml
- crates/tc2/tests/lote.rs
- docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md
- docs/ci/revision-ia.md
- xtask/src/workflows.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 4 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | docs/ci/revision-ia.md:51, 216, 523 (tambien 208, 320, 475, 502) | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | .github/workflows/revision-ia.yml:545-552 (y adenda F1-15:164-167) | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 7feaf4749d0b149617c5dcda81aab14d57d0d6a8..HEAD)

````
56a9b083 fix(TASK-196a): ronda 1, diagnostico del CLI, guia y lint ampliado
9909a6b5 chore(TASK-196a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 7feaf4749d0b149617c5dcda81aab14d57d0d6a8..HEAD)

````diff
diff --git a/.github/workflows/revision-ia.yml b/.github/workflows/revision-ia.yml
index a7bd649c..06565807 100644
--- a/.github/workflows/revision-ia.yml
+++ b/.github/workflows/revision-ia.yml
@@ -511,6 +511,8 @@ jobs:
           # La suscripcion de la persona (`claude setup-token`), no la API de
           # pago: sin gasto extra (TASK-196a, adenda en F1-8).
           CLAUDE_CODE_OAUTH_TOKEN: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}
+          # La version fijada no se actualiza sola con el token en su entorno.
+          DISABLE_AUTOUPDATER: "1"
         run: |
           set -euo pipefail
           dir="$RUNNER_TEMP/revision-ia"
@@ -524,7 +526,7 @@ jobs:
           # El modelo lee el diff del PR: ni el token de GitHub ni otra clave
           # llegan a su proceso, y una clave de API nunca (el CLI la
           # preferiria al token y cobraria).
-          unset GH_TOKEN ANTHROPIC_API_KEY
+          unset GH_TOKEN ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN
           huecos=6
           tope=65536
           while IFS="$(printf '\t')" read -r i rid modelo; do
@@ -540,16 +542,25 @@ jobs:
             else
               # Sin herramientas (ni las integradas ni MCP) y en un turno: el
               # modelo solo devuelve texto, aunque el diff le pida otra cosa.
+              # Con tope de 900 s por revisora, como tenia el curl.
               respuesta="$RUNNER_TEMP/respuesta-$i.json"
               codigo=0
-              claude -p --model "$modelo" --output-format json --tools "" \
+              timeout 900 claude -p --model "$modelo" --effort high --output-format json --tools "" \
                 --disallowedTools "mcp__*" --strict-mcp-config --max-turns 1 \
                 < "$dir/prompts/$i.md" > "$respuesta" 2> "$RUNNER_TEMP/cli-$i.err" || codigo=$?
-              error=$(jq -r 'if .is_error == false then "" else (.subtype // "sin-subtipo") end' "$respuesta" 2>/dev/null || echo "sin-json")
-              if [ "$codigo" != 0 ] || [ -n "$error" ]; then
-                # Solo el codigo y el subtipo: el texto del CLI no se copia
-                # (podria traer datos del PR) ni cuenta como respuesta.
-                estado="error-cli-$codigo ${error:-sin-subtipo}"
+              # Solo palabras cortas y numeros del resultado: el texto del CLI
+              # no se copia (podria traer datos del PR) ni cuenta como
+              # respuesta. Una negativa (stop_reason refusal) se distingue de
+              # un error de la API (terminal_reason y su estado HTTP: la
+              # cuota agotada sale como http-429).
+              motivo=$(jq -r 'if .is_error == false then "" elif .stop_reason == "refusal" then "negativa" else ([.subtype, .terminal_reason, (if .api_error_status then "http-\(.api_error_status)" else null end)] | map(select(. != null) | tostring | gsub("[^a-zA-Z0-9_-]"; "") | .[0:40]) | join(" ")) end' "$respuesta" 2>/dev/null || echo "sin-json")
+              if [ ! -s "$respuesta" ]; then
+                motivo="sin-salida"
+              fi
+              if [ "$motivo" = negativa ]; then
+                estado="negativa"
+              elif [ "$codigo" != 0 ] || [ -n "$motivo" ]; then
+                estado="error-cli-$codigo ${motivo:-sin-subtipo}"
               else
                 estado="ok tokens=$(jq -r '"\(.usage.input_tokens)+\(.usage.output_tokens)"' "$respuesta")"
                 completo="$RUNNER_TEMP/completo-$i.md"
diff --git a/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md b/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
index ebc9db68..3c3a323d 100644
--- a/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
+++ b/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
@@ -987,7 +987,8 @@ modelos, no las skills de implementación ni de diseño; el orquestador
 pasa ahora a `claude -p --model` en el job `consultar`, autenticado con la
 suscripción de la persona, no a la Messages API: la decisión y su
 contención están en la adenda TASK-196a de
-[F1-8](F1-8-seguridad-modelo-de-amenazas.md). Se pierden `effort: high` y
-el `fallbacks: "default"` del servidor ante una negativa: el CLI no los
-expone, y una negativa queda como respuesta sin bloque válido (la revisora
-sale `incompleta` en `validar`).
+[F1-8](F1-8-seguridad-modelo-de-amenazas.md). `effort: high` se conserva
+(`--effort high`). Se pierde el `fallbacks: "default"` del servidor ante una
+negativa (el `--fallback-model` del CLI cubre la sobrecarga, no la negativa):
+una negativa sale con estado `negativa` y la respuesta vacía, y la revisora
+queda `incompleta` en `validar`.
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index 904d4579..142770f0 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -1060,11 +1060,15 @@ clave de API y el modelo lee el diff del PR (inyección de prompt):
 - El CLI corre sin herramientas (`--tools ""`, `--disallowedTools "mcp__*"`,
   `--strict-mcp-config`) y en un solo turno (`--max-turns 1`): solo devuelve
   texto, que sigue entrando únicamente por `tc2 hallazgos validar`.
-- Antes de la llamada se quitan del entorno `GH_TOKEN` y `ANTHROPIC_API_KEY`;
-  el job sigue sin checkout y con `actions: read`.
-- Una respuesta con código de salida distinto de 0 o `is_error` no cuenta:
-  el estado es `error-cli-<código> <subtipo>` y el hueco queda vacío (la
-  revisión sale `incompleta`), sin copiar el texto del CLI.
+- Antes de la llamada se quitan del entorno `GH_TOKEN`, `ANTHROPIC_API_KEY`
+  y `ANTHROPIC_AUTH_TOKEN`; el job sigue sin checkout y con `actions: read`.
+  La versión fijada no se actualiza sola (`DISABLE_AUTOUPDATER=1`) y cada
+  llamada tiene un tope de 900 s.
+- Una respuesta con código de salida distinto de 0, `is_error` o vacía no
+  cuenta: el estado es `negativa` o `error-cli-<código>` con el subtipo, el
+  `terminal_reason` y el estado HTTP (la cuota agotada, `http-429`), y el
+  hueco queda vacío (la revisión sale `incompleta`), sin copiar el texto ni
+  el stderr del CLI.
 - Sin el token, `sin-clave-del-modelo`: nunca hay un camino que pague.
 
 El coste pasa de «por token» a la cuota de la suscripción (ventanas de 5 h),
diff --git a/docs/ci/revision-ia.md b/docs/ci/revision-ia.md
index 8171d7da..a92cce89 100644
--- a/docs/ci/revision-ia.md
+++ b/docs/ci/revision-ia.md
@@ -48,8 +48,8 @@ informe, cuando hay informe), la que añade `validar` con `preparar=success
 consultar=<r>` (`preparar=success` va fijo: `validar` solo corre si
 `preparar` terminó bien) y una línea por revisora: `<id>: <estado>; hallazgos ok revisora=<id>
 aceptados=N rechazados=M motivos=<quien:motivo,...>`, con el estado de la
-llamada (`ok(<stop_reason>) tokens=...`, `negativa`, `error-http-<n> ...`,
-`sin-clave-del-modelo` o `sin-respuesta`; `cortada=<bytes>` si pasó de 64
+llamada (`ok tokens=...`, `negativa`, `error-cli-<código> <subtipo>
+[<terminal_reason>] [http-<n>]`, `sin-clave-del-modelo` o `sin-respuesta`; `cortada=<bytes>` si pasó de 64
 KiB). El texto lleva, por revisora, las tablas de aceptados y rechazados y
 después el informe del modelo. Si `publicar` no encuentra o no puede leer el
 artefacto `revision-ia-hallazgos` (o su `check.json`), lo avisa en el log y
@@ -82,12 +82,14 @@ en ese paso. Así no aparece en la línea de órdenes, no se escribe en
 El CLI de Claude Code en el job `consultar` (adenda TASK-196a de F1-8: la
 suscripción de la persona, nunca la API de pago). Se instala con npm a una
 versión fijada en un paso sin secretos y se llama una vez por revisora:
-`claude -p --model <id> --output-format json --tools "" --disallowedTools
-"mcp__*" --strict-mcp-config --max-turns 1`, con el prompt por la entrada
-estándar y autenticado con `CLAUDE_CODE_OAUTH_TOKEN`. Antes se quitan del
-entorno `GH_TOKEN` y `ANTHROPIC_API_KEY` (el CLI preferiría la clave y
-cobraría). El texto sale de `.result`; un código de salida distinto de 0 o
-`is_error` da `error-cli-<código> <subtipo>` y el hueco vacío. El lint
+`timeout 900 claude -p --model <id> --effort high --output-format json
+--tools "" --disallowedTools "mcp__*" --strict-mcp-config --max-turns 1`,
+con el prompt por la entrada estándar, autenticado con
+`CLAUDE_CODE_OAUTH_TOKEN` y con `DISABLE_AUTOUPDATER=1`. Antes se quitan
+del entorno `GH_TOKEN`, `ANTHROPIC_API_KEY` y `ANTHROPIC_AUTH_TOKEN` (el CLI
+preferiría la clave y cobraría). El texto sale de `.result`; una negativa
+(`stop_reason: refusal`) da `negativa`, y un código de salida distinto de 0,
+`is_error` o una salida vacía dan `error-cli-...` y el hueco vacío. El lint
 (`sin_api_de_pago`) da error si `ANTHROPIC_API_KEY` o `api.anthropic.com`
 vuelven al workflow.
 
@@ -205,16 +207,16 @@ hace en el repo E2E (rama por defecto `main`), no en TaskCodeTwo.
 4. Esperar a `verificacion` y después a `revision-ia` (pestaña Actions).
    Comprobar:
    - el check-run `revision-ia` del head lo publica la App del revisor
-     (`app.id` = su id), conclusión `success` o `failure` (sin saldo en la
-     cuenta del modelo, `failure` con título `revision-ia: incompleta ...`);
+     (`app.id` = su id), conclusión `success` o `failure` (con la cuota de la
+     suscripción agotada, `failure` con título `revision-ia: incompleta ...`);
    - el resumen dice `revisoras=taskcode-plugin:angular-vue-reviewer,taskcode-plugin:rust-wasm-reviewer`,
      `reglas=` con `S08` y `S12`, el modelo y `informe=verde` (o `rojo`);
    - el artefacto `revision-ia-prompts` tiene un prompt por revisora con la
      sección `## Informe de verificacion (F5-4)` y las instrucciones de
      `tc2 hallazgos instrucciones`, y `diffs/<i>.txt` por revisora;
    - el resumen tiene, por revisora, la línea `hallazgos ok ... aceptados=N
-     rechazados=M motivos=...`; sin saldo en la cuenta del modelo, el estado
-     es `error-http-400 ...` y la respuesta vacía sale `respuesta:sin-bloque`
+     rechazados=M motivos=...`; con la cuota agotada, el estado es
+     `error-cli-0 success api_error http-429` y la respuesta vacía sale `respuesta:sin-bloque`
      (F6-4: también así se publica el check que lo dice);
    - el log de `validar` compila `tc2` y no ejecuta nada del PR, y el de
      `consultar` avisa si una respuesta se cortó;
@@ -317,7 +319,7 @@ decide, sin GitHub:
 
 Un CRITICO rechazado (sin evidencia, fuera del diff...) no pone el check en
 rojo. Nunca sale `neutral`: GitHub da por cumplido un check obligatorio en
-`neutral`, y una revisión que no ocurrió (sin saldo, o una respuesta sin
+`neutral`, y una revisión que no ocurrió (sin cuota, o una respuesta sin
 bloque por una inyección) pasaría la puerta (decisión 1 de TASK-051, adenda
 F6-5 de F1-15).
 
@@ -472,8 +474,8 @@ F6-6 (decisión 3 de TASK-052).
   diff incremental (de cualquier fichero: un arreglo puede estar en otro,
   p. ej. en el test); que esa línea arregle el abierto lo juzga el modelo.
   Los CRITICO e IMPORTANTE sin cierre válido siguen abiertos.
-- Rondas (F6-6): sin saldo en la API la cadena real no pasa de la ronda 1
-  (`incompleta` no cuenta). Una revisora que reporta un abierto con otro id
+- Rondas (F6-6): sin saldo en la API de pago la cadena real no pasó de la
+  ronda 1 (`incompleta` no cuenta); con la suscripción (TASK-196b) se ensaya. Una revisora que reporta un abierto con otro id
   infla `nuevos`; la anotación de un abierto que persiste conserva la línea
   de la ronda en que se encontró, aunque el código se haya desplazado. Un
   force-push que reescribe los commits del PR deja fuera el check anterior:
@@ -499,7 +501,7 @@ F6-6 (decisión 3 de TASK-052).
   devolver 0 hallazgos o un cierre válido y el check sale verde. Por eso
   `revision-ia` en verde no es una aprobación (la de la persona es
   obligatoria). No se ha medido con un modelo real si la cerca reduce la
-  obediencia (sin saldo; es de F9-5). La batería de PR maliciosos es
+  obediencia (no había saldo en la API de pago; es de F9-5). La batería de PR maliciosos es
   `crates/tc2/tests/fixtures/inyeccion/casos.json`.
 - El lint que vigila que ningún `run:` del workflow saque a stdout la
   respuesta, el diff o el prompt (el procesador de Actions leería
@@ -519,6 +521,9 @@ F6-6 (decisión 3 de TASK-052).
   repositorio, 90 días por defecto), el paso lo avisa con un `::warning::`,
   el check dice `informe=sin-informe` y las revisoras van sin la sección
   (TASK-137).
-- Un error de la API sale en el check con su tipo y mensaje recortados
-  (por ejemplo, la cuenta sin saldo da `error-http-400
-  invalid_request_error: Your credit balance is too low...`).
+- Un error del CLI sale en el check solo con palabras cortas y números
+  (`error-cli-<código>`, el `subtype`, el `terminal_reason` y
+  `http-<api_error_status>`; p. ej. la cuota agotada da `error-cli-0 success
+  api_error http-429`), nunca con su mensaje ni con el stderr del CLI, que
+  podrían traer texto del PR: un `error-cli-1 sin-salida` no dice más. Cada
+  llamada tiene un tope de 900 s (`timeout`, sale `error-cli-124`).
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index 37721379..93d41859 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -494,28 +494,48 @@ fn lint_revision(texto: &str) -> Vec<String> {
     errores
 }
 
+/// Lo que delata la API de pago en una linea del workflow (en minusculas):
+/// la clave, el token o la URL de la API que el CLI preferiria al token de
+/// la suscripcion, y la propia API.
+const API_DE_PAGO: [&str; 4] = [
+    "anthropic_api_key",
+    "anthropic_auth_token",
+    "anthropic_base_url",
+    "api.anthropic.com",
+];
+
 /// TASK-196a (decision de Carlos: sin gasto extra): el revisor consulta al
 /// modelo con la suscripcion de la persona (`CLAUDE_CODE_OAUTH_TOKEN`),
-/// nunca con la API de pago: ni `ANTHROPIC_API_KEY` como variable o secreto
-/// ni una llamada a `api.anthropic.com`, en ningun job. Si estuvieran la
-/// clave y el token, el CLI usaria la clave y cobraria.
+/// nunca con la API de pago: ninguna linea que no sea comentario nombra
+/// [`API_DE_PAGO`] (variable, secreto, clave entre comillas, `export`,
+/// asignacion o URL), en ningun job. Si estuvieran la clave y el token, el
+/// CLI usaria la clave y cobraria. La unica excepcion es un `unset` de
+/// nombres solos, que es justo lo que los quita del entorno.
 fn sin_api_de_pago(texto: &str) -> Result<(), String> {
     for linea in texto.lines() {
         let t = linea.trim();
-        if t.starts_with('#') {
+        if t.starts_with('#') || es_unset_de_nombres(t) {
             continue;
         }
-        let n = normalizar(t);
-        if n.contains("secrets.anthropic_api_key")
-            || n.starts_with("anthropic_api_key:")
-            || n.contains("api.anthropic.com")
-        {
+        let n = t.to_ascii_lowercase();
+        if API_DE_PAGO.iter().any(|p| n.contains(p)) {
             return Err(format!("api de pago de Anthropic en el workflow: {t}"));
         }
     }
     Ok(())
 }
 
+/// `unset A B C`: solo nombres de variable, sin nada mas en la linea.
+fn es_unset_de_nombres(t: &str) -> bool {
+    let mut partes = t.split_whitespace();
+    partes.next() == Some("unset")
+        && partes.all(|p| {
+            !p.is_empty()
+                && p.chars()
+                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
+        })
+}
+
 #[cfg(test)]
 fn lint_carril(texto: &str) -> Vec<String> {
     lint_con(texto, &CARRIL)
@@ -2840,24 +2860,44 @@ fn la_api_de_pago_no_vuelve_al_revisor() {
     let texto = leer(REVISION_IA);
     assert_eq!(sin_api_de_pago(&texto), Ok(()));
     let token = "          CLAUDE_CODE_OAUTH_TOKEN: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n";
-    let casos = [
-        (
-            token,
-            "          ANTHROPIC_API_KEY: ${{ secrets.ANTHROPIC_API_KEY }}\n",
-            "api de pago de Anthropic en el workflow",
-        ),
-        (
-            token,
-            "          CLAUDE_CODE_OAUTH_TOKEN: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n          ANTHROPIC_API_KEY: ${{ secrets['ANTHROPIC_API_KEY'] }}\n",
-            "api de pago de Anthropic en el workflow",
-        ),
-        (
-            "          huecos=6\n",
-            "          huecos=6\n          curl -sS https://api.anthropic.com/v1/messages\n",
-            "api de pago de Anthropic en el workflow",
-        ),
+    let con = |extra: &str| format!("{token}          {extra}\n");
+    let error = "api de pago de Anthropic en el workflow";
+    // Una forma por linea, cada una sola (MEN-1 y MEN-2 de la ronda 1).
+    let formas = [
+        "CLAVE: ${{ secrets.ANTHROPIC_API_KEY }}",
+        "OTRA: ${{ secrets['ANTHROPIC_API_KEY'] }}",
+        "ANTHROPIC_API_KEY: sk-ant-literal",
+        "\"ANTHROPIC_API_KEY\": abc",
+        "ANTHROPIC_AUTH_TOKEN: ${{ secrets.T }}",
+        "ANTHROPIC_BASE_URL: https://proxy.example",
     ];
+    let mutados: Vec<String> = formas.iter().map(|f| con(f)).collect();
+    let mut casos: Vec<(&str, &str, &str)> =
+        mutados.iter().map(|m| (token, m.as_str(), error)).collect();
+    casos.push((
+        "          huecos=6\n",
+        "          huecos=6\n          curl -sS https://api.anthropic.com/v1/messages\n",
+        error,
+    ));
+    casos.push((
+        "          huecos=6\n",
+        "          huecos=6\n          export ANTHROPIC_API_KEY=sk-ant-x\n",
+        error,
+    ));
+    // Un `unset` con algo mas detras ya no es la excepcion.
+    casos.push((
+        "unset GH_TOKEN ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN\n",
+        "unset GH_TOKEN; export ANTHROPIC_API_KEY=x\n",
+        error,
+    ));
     mutaciones_dan_su_error(&texto, &casos, lint_revision);
+    // Un comentario que nombra la API no es usarla.
+    let comentado = texto.replacen(
+        "          huecos=6\n",
+        "          # antes: curl https://api.anthropic.com con ANTHROPIC_API_KEY\n          huecos=6\n",
+        1,
+    );
+    assert_eq!(sin_api_de_pago(&comentado), Ok(()));
 }
 
 /// El workflow del revisor pasa el lint con el perfil revision-ia: cuatro
````

## Excluido del diff (13 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 7feaf4749d0b149617c5dcda81aab14d57d0d6a8..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-196a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-196a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-196a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-196a/planificacion/brainstorm/peticion-unificador-1.md              |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-196a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-196a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-196a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-196a/planificacion/plan-final.md                                    |   0
 tareas/03-en-revision/TASK-196a/revision/informe-revision-1-code-quality-reviewer.md                            |  28 +++++++
 tareas/03-en-revision/TASK-196a/revision/informe-revision-1-rust-wasm-reviewer.md                               |  28 +++++++
 tareas/03-en-revision/TASK-196a/revision/peticion-revision-1-code-quality-reviewer.md                           | 326 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-196a/revision/peticion-revision-1-rust-wasm-reviewer.md                              | 189 ++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-196a/tarea.md                                                       |   6 +-
 13 files changed, 575 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 7feaf4749d0b149617c5dcda81aab14d57d0d6a8..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 8 +++-----
 1 file changed, 3 insertions(+), 5 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

