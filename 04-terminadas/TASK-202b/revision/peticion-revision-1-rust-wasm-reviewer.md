# Peticion de revision — TASK-202b (ronda 1)

- Tarea: TASK-202b — workflow sin plugin externo y E2E (parte b de TASK-202)
- Rama revisada: fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
- Rama base: develop
- Commit revisado (HEAD): b0e017bd57aa982017b50e46e091047d94904c22
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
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
informe de esta ronda (informe-revision-1-rust-wasm-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-202b/tarea.md
- tareas/03-en-revision/TASK-202b/planificacion/
- xtask/src/workflows.rs

## Commits a revisar (git log develop..HEAD)

````
b0e017bd update(fix): develop -> fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
a63eb273 chore(TASK-202b): criterio y autorrevision
76700bed chore(TASK-202b): E2E trasladado a TASK-204 por decision de la persona
d0f9185d fix(TASK-202b): revision-ia lee las revisoras del plugin de TaskCodeTwo
771b2b39 chore(TASK-202b): tarea en curso
a11315bd merge(TASK-202b): develop en fix/task-202-skills-revisoras-en-el-plugin-de-taskcod para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index 93d41859..ddd9c1c6 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -491,6 +491,56 @@ fn lint_github(texto: &str) -> Vec<String> {
 fn lint_revision(texto: &str) -> Vec<String> {
     let mut errores = lint_con(texto, &REVISION);
     errores.extend(sin_api_de_pago(texto).err());
+    errores.extend(revisoras_del_propio_tc2(texto));
+    errores
+}
+
+/// Repositorio del unico checkout externo de `revision-ia.yml`: el de tc2,
+/// del que salen el binario y las revisoras.
+const REPO_TC2: &str = "charliebk/TaskCodeTwo";
+
+/// TASK-202: las revisoras salen del plugin de TaskCodeTwo, al mismo SHA que
+/// el binario (`tc2-src/plugin`, prefijo `taskcodetwo`), nunca de un repo
+/// externo: sin entradas `plugin-*`, ningun checkout de otro repositorio y
+/// `PLUGIN`/`PLUGIN_NOMBRE` fijos. Lineas que no son comentario.
+fn revisoras_del_propio_tc2(texto: &str) -> Vec<String> {
+    let mut errores = Vec::new();
+    let (mut plugin, mut nombre) = (false, false);
+    for linea in texto.lines() {
+        let t = linea.trim();
+        if t.starts_with('#') {
+            continue;
+        }
+        let Some((clave, valor)) = t.split_once(':') else {
+            continue;
+        };
+        let valor = valor.trim();
+        if clave.starts_with("plugin-") && !clave.contains(' ') {
+            errores.push(format!("entrada plugin-* no admitida: {clave}"));
+        } else if clave == "repository" && valor != REPO_TC2 {
+            errores.push(format!(
+                "checkout de un repository distinto de {REPO_TC2}: {valor}"
+            ));
+        } else if clave == "PLUGIN" {
+            plugin = true;
+            if valor != "${{ github.workspace }}/tc2-src/plugin" {
+                errores.push(format!("PLUGIN fuera de tc2-src/plugin: {valor}"));
+            }
+        } else if clave == "PLUGIN_NOMBRE" {
+            nombre = true;
+            if valor != "taskcodetwo" {
+                errores.push(format!(
+                    "prefijo de revisoras distinto de taskcodetwo: {valor}"
+                ));
+            }
+        }
+    }
+    if !plugin {
+        errores.push("PLUGIN fuera de tc2-src/plugin: falta".to_owned());
+    }
+    if !nombre {
+        errores.push("prefijo de revisoras distinto de taskcodetwo: falta".to_owned());
+    }
     errores
 }
 
@@ -2955,6 +3005,18 @@ fn el_workflow_del_revisor_pasa_el_lint() {
     assert_eq!(publicar_transporta_el_veredicto(&texto), Ok(()));
     assert_eq!(rondas_en_el_workflow(&texto), Ok(()));
     assert_eq!(datos_inertes_en_el_workflow(&texto), Ok(()));
+    assert_eq!(revisoras_del_propio_tc2(&texto), Vec::<String>::new());
+    let entradas = raiz
+        .get("on")
+        .and_then(|o| o.get("workflow_call"))
+        .and_then(|w| w.get("inputs"))
+        .map(Nodo::claves)
+        .unwrap_or_default();
+    assert!(entradas.contains(&"tc2-sha"), "{entradas:?}");
+    assert!(
+        !entradas.iter().any(|e| e.starts_with("plugin-")),
+        "{entradas:?}"
+    );
     // publicar: solo el artefacto validado, nunca las respuestas en bruto.
     assert!(usa("publicar", "revision-ia-hallazgos"));
     assert!(!usa("publicar", "revision-ia-prompts"));
@@ -2975,7 +3037,33 @@ fn el_workflow_del_revisor_pasa_el_lint() {
 #[test]
 fn cada_mutacion_del_revisor_da_su_error() {
     let texto = leer(REVISION_IA);
-    let casos: [(&str, &str, &str); 11] = [
+    let casos: [(&str, &str, &str); 16] = [
+        // TASK-202: revisoras solo del plugin de TaskCodeTwo.
+        (
+            "      tc2-sha:\n",
+            "      plugin-repo:\n        type: string\n      tc2-sha:\n",
+            "entrada plugin-* no admitida: plugin-repo",
+        ),
+        (
+            "          repository: charliebk/TaskCodeTwo\n          ref: ${{ steps.version.outputs.sha }}\n",
+            "          repository: ${{ inputs.plugin-repo }}\n          ref: ${{ steps.version.outputs.sha }}\n",
+            "checkout de un repository distinto de charliebk/TaskCodeTwo",
+        ),
+        (
+            "          repository: charliebk/TaskCodeTwo\n          ref: ${{ steps.version.outputs.sha }}\n",
+            "          repository: charliebk/TaskCode\n          ref: ${{ steps.version.outputs.sha }}\n",
+            "checkout de un repository distinto de charliebk/TaskCodeTwo",
+        ),
+        (
+            "          PLUGIN: ${{ github.workspace }}/tc2-src/plugin\n",
+            "          PLUGIN: ${{ github.workspace }}/plugin/x\n",
+            "PLUGIN fuera de tc2-src/plugin",
+        ),
+        (
+            "          PLUGIN_NOMBRE: taskcodetwo\n",
+            "          PLUGIN_NOMBRE: taskcode-plugin\n",
+            "prefijo de revisoras distinto de taskcodetwo",
+        ),
         (
             "  workflow_call:\n",
             "  pull_request:\n  workflow_call:\n",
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

