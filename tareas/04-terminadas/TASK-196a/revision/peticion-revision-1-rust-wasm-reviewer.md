# Peticion de revision — TASK-196a (ronda 1)

- Tarea: TASK-196a — ADR, workflow, lint y tests en el repo (parte a de TASK-196)
- Rama revisada: feature/task-196-revision-ia-sin-api-de-pago-subagente-o
- Rama base: develop
- Commit revisado (HEAD): 7feaf4749d0b149617c5dcda81aab14d57d0d6a8
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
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
informe de esta ronda (informe-revision-1-rust-wasm-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-196a/tarea.md
- tareas/03-en-revision/TASK-196a/planificacion/
- crates/tc2/tests/lote.rs
- xtask/src/workflows.rs

## Commits a revisar (git log develop..HEAD)

````
7feaf474 chore(TASK-196a): criterios y autorrevision
2b2b2bab feat(TASK-196a): revision IA con la suscripcion, sin la API de pago
cd3ae175 chore(TASK-196a): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index 544302b3..37721379 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -489,7 +489,31 @@ fn lint_github(texto: &str) -> Vec<String> {
 }
 
 fn lint_revision(texto: &str) -> Vec<String> {
-    lint_con(texto, &REVISION)
+    let mut errores = lint_con(texto, &REVISION);
+    errores.extend(sin_api_de_pago(texto).err());
+    errores
+}
+
+/// TASK-196a (decision de Carlos: sin gasto extra): el revisor consulta al
+/// modelo con la suscripcion de la persona (`CLAUDE_CODE_OAUTH_TOKEN`),
+/// nunca con la API de pago: ni `ANTHROPIC_API_KEY` como variable o secreto
+/// ni una llamada a `api.anthropic.com`, en ningun job. Si estuvieran la
+/// clave y el token, el CLI usaria la clave y cobraria.
+fn sin_api_de_pago(texto: &str) -> Result<(), String> {
+    for linea in texto.lines() {
+        let t = linea.trim();
+        if t.starts_with('#') {
+            continue;
+        }
+        let n = normalizar(t);
+        if n.contains("secrets.anthropic_api_key")
+            || n.starts_with("anthropic_api_key:")
+            || n.contains("api.anthropic.com")
+        {
+            return Err(format!("api de pago de Anthropic en el workflow: {t}"));
+        }
+    }
+    Ok(())
 }
 
 #[cfg(test)]
@@ -2809,6 +2833,33 @@ fn datos_inertes_en_el_workflow(texto: &str) -> Result<(), String> {
     Ok(())
 }
 
+/// TASK-196a: volver a la API de pago, en cualquier forma, es un error del
+/// lint (la decision de Carlos se comprueba en el repo, no en un entorno).
+#[test]
+fn la_api_de_pago_no_vuelve_al_revisor() {
+    let texto = leer(REVISION_IA);
+    assert_eq!(sin_api_de_pago(&texto), Ok(()));
+    let token = "          CLAUDE_CODE_OAUTH_TOKEN: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n";
+    let casos = [
+        (
+            token,
+            "          ANTHROPIC_API_KEY: ${{ secrets.ANTHROPIC_API_KEY }}\n",
+            "api de pago de Anthropic en el workflow",
+        ),
+        (
+            token,
+            "          CLAUDE_CODE_OAUTH_TOKEN: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n          ANTHROPIC_API_KEY: ${{ secrets['ANTHROPIC_API_KEY'] }}\n",
+            "api de pago de Anthropic en el workflow",
+        ),
+        (
+            "          huecos=6\n",
+            "          huecos=6\n          curl -sS https://api.anthropic.com/v1/messages\n",
+            "api de pago de Anthropic en el workflow",
+        ),
+    ];
+    mutaciones_dan_su_error(&texto, &casos, lint_revision);
+}
+
 /// El workflow del revisor pasa el lint con el perfil revision-ia: cuatro
 /// jobs (F6-4); `consultar` y `publicar` en el entorno `revisor`, sin
 /// checkout, cada uno solo con su secreto; `preparar` y `validar` sin
@@ -2840,7 +2891,8 @@ fn el_workflow_del_revisor_pasa_el_lint() {
     assert_eq!(entorno("preparar"), None);
     assert_eq!(entorno("validar"), None);
     let secretos = [
-        ("ANTHROPIC_API_KEY", "consultar"),
+        ("CLAUDE_CODE_OAUTH_TOKEN", "consultar"),
+        ("ANTHROPIC_API_KEY", "ninguno"),
         ("TC2_APP_REVISOR_ID", "publicar"),
         ("TC2_APP_REVISOR_CLAVE", "publicar"),
     ];
@@ -2926,12 +2978,12 @@ fn cada_mutacion_del_revisor_da_su_error() {
         ),
         (
             "          CONSULTAR: ${{ needs.consultar.result }}\n          R0:",
-            "          CONSULTAR: ${{ needs.consultar.result }}\n          CLAVE: ${{ secrets.ANTHROPIC_API_KEY }}\n          R0:",
+            "          CONSULTAR: ${{ needs.consultar.result }}\n          CLAVE: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n          R0:",
             "job validar: secreto en clase ejecuta",
         ),
         (
             "          FORZADA: ${{ inputs.tc2-sha }}\n",
-            "          FORZADA: ${{ secrets.ANTHROPIC_API_KEY }}\n",
+            "          FORZADA: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n",
             "job preparar: secreto en clase ejecuta",
         ),
         (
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

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 39 +++++++++++++++++++++++++++++++++++++--
 1 file changed, 37 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

