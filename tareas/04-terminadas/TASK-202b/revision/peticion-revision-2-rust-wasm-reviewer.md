# Peticion de revision — TASK-202b (ronda 2)

- Tarea: TASK-202b — workflow sin plugin externo y E2E (parte b de TASK-202)
- Rama revisada: fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
- Rama base: develop
- Commit revisado (HEAD): f6883947b97df850f5850eed6ee0ccb19ffc8c0d
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-202b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde b0e017bd57aa982017b50e46e091047d94904c22 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (4 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-202b/tarea.md
- tareas/03-en-revision/TASK-202b/planificacion/
- docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
- docs/ci/revision-ia.md
- xtask/src/workflows.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | xtask/src/workflows.rs (`revisoras_del_propio_tc2`) | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log b0e017bd57aa982017b50e46e091047d94904c22..HEAD)

````
f6883947 chore(TASK-202b): autorrevision ronda 2
d6d96426 fix(TASK-202b): lint estructural de las revisoras y regla del prefijo corregida
478f01cf chore(TASK-202b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff b0e017bd57aa982017b50e46e091047d94904c22..HEAD)

````diff
diff --git a/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md b/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
index 153a8722..0f719b80 100644
--- a/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
+++ b/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
@@ -1015,9 +1015,11 @@ Decisión de Carlos (2026-12-15):
 - **Decisión 4, sustituida**: el plugin en CI ya no se fija con
   `plugin-sha`, sino con el mismo SHA de TaskCodeTwo del que se compila
   `tc2` (`tc2-src`). Lo hace TASK-202b.
-- Un PR abierto durante el cambio de prefijo: su ronda siguiente se hace
-  completa, porque los abiertos de `taskcode-plugin:X` no los cierra
-  `taskcodetwo:X` (regla en `docs/ci/revision-ia.md`, TASK-202b).
+- Un PR abierto durante el cambio de prefijo: sin equivalencia entre
+  prefijos. La ronda sigue incremental y `tc2 hallazgos abiertos` reparte los
+  abiertos de `taskcode-plugin:X` por fichero, como con una revisora que deja
+  de estar elegida; una ronda completa no se puede forzar (revision de
+  TASK-202b; regla en `docs/ci/revision-ia.md`).
 - Con los dos plugins instalados a la vez en local, las revisoras ya no se
   duplican porque solo están en `taskcodetwo`. La deduplicación por nombre
   frente a la 0.23 instalada es otra tarea (decisión de Carlos).
diff --git a/docs/ci/revision-ia.md b/docs/ci/revision-ia.md
index da16c28c..dd20e1d0 100644
--- a/docs/ci/revision-ia.md
+++ b/docs/ci/revision-ia.md
@@ -460,11 +460,15 @@ la tarea. La ejecución de la evidencia (adenda F6-4 de F1-8) no entra en
 F6-6 (decisión 3 de TASK-052).
 
 **Cambio de prefijo de las revisoras (TASK-202).** Los ids pasaron de
-`taskcode-plugin:<n>-reviewer` a `taskcodetwo:<n>-reviewer`. Un hallazgo
-abierto con el prefijo viejo no lo cierra la revisora con el nuevo: en un PR
-que ya tenía rondas antes de subir el `@sha` del llamador, la ronda siguiente
-se hace **completa** (sin equivalencia entre prefijos; decisión de la persona
-en TASK-202, adenda de [F1-15](../adr/F1-15-seleccion-de-skills-agentes-y-modelo.md)).
+`taskcode-plugin:<n>-reviewer` a `taskcodetwo:<n>-reviewer`, sin
+equivalencia entre prefijos (decisión de la persona en TASK-202, adenda de
+[F1-15](../adr/F1-15-seleccion-de-skills-agentes-y-modelo.md)). En un PR que ya
+tenía rondas antes de subir el `@sha` del llamador, la ronda sigue siendo
+incremental: `tc2 hallazgos abiertos` no encuentra elegida la revisora del
+prefijo viejo y reparte cada abierto grave por su fichero, como con cualquier
+revisora que deja de estar elegida. No hay modo de forzar una ronda
+completa: la ronda anterior se busca en los checks de los commits de la rama,
+no en el PR.
 
 ## Límites conocidos
 
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index ddd9c1c6..0ec778c5 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -501,37 +501,75 @@ const REPO_TC2: &str = "charliebk/TaskCodeTwo";
 
 /// TASK-202: las revisoras salen del plugin de TaskCodeTwo, al mismo SHA que
 /// el binario (`tc2-src/plugin`, prefijo `taskcodetwo`), nunca de un repo
-/// externo: sin entradas `plugin-*`, ningun checkout de otro repositorio y
-/// `PLUGIN`/`PLUGIN_NOMBRE` fijos. Lineas que no son comentario.
+/// externo. Sobre el arbol del YAML (bloque o flujo, claves con comillas,
+/// mayusculas indistintas): ninguna entrada `plugin-*` de `workflow_call`,
+/// ningun `actions/checkout` con `repository` distinto de [`REPO_TC2`] y,
+/// en el `env:` de los pasos, `PLUGIN` y `PLUGIN_NOMBRE` fijos (al menos una
+/// vez). Un `git clone` dentro de un `run:` queda fuera de esta regla.
 fn revisoras_del_propio_tc2(texto: &str) -> Vec<String> {
+    let raiz = match leer_yaml(texto) {
+        Ok(r) => r,
+        Err(e) => return vec![e],
+    };
     let mut errores = Vec::new();
-    let (mut plugin, mut nombre) = (false, false);
-    for linea in texto.lines() {
-        let t = linea.trim();
-        if t.starts_with('#') {
-            continue;
+    let pares = |n: Option<&Nodo>| -> Vec<(String, String)> {
+        match n {
+            Some(Nodo::Mapa(ps)) => ps
+                .iter()
+                .map(|(k, v)| {
+                    (
+                        k.to_ascii_lowercase(),
+                        v.texto().unwrap_or("").trim().to_owned(),
+                    )
+                })
+                .collect(),
+            _ => Vec::new(),
         }
-        let Some((clave, valor)) = t.split_once(':') else {
-            continue;
-        };
-        let valor = valor.trim();
-        if clave.starts_with("plugin-") && !clave.contains(' ') {
+    };
+    let entradas = raiz
+        .get("on")
+        .and_then(|o| o.get("workflow_call"))
+        .and_then(|w| w.get("inputs"));
+    for (clave, _) in pares(entradas) {
+        if clave.starts_with("plugin-") {
             errores.push(format!("entrada plugin-* no admitida: {clave}"));
-        } else if clave == "repository" && valor != REPO_TC2 {
-            errores.push(format!(
-                "checkout de un repository distinto de {REPO_TC2}: {valor}"
-            ));
-        } else if clave == "PLUGIN" {
-            plugin = true;
-            if valor != "${{ github.workspace }}/tc2-src/plugin" {
-                errores.push(format!("PLUGIN fuera de tc2-src/plugin: {valor}"));
+        }
+    }
+    let (mut plugin, mut nombre) = (false, false);
+    let jobs = match raiz.get("jobs") {
+        Some(Nodo::Mapa(js)) => js.iter().map(|(_, j)| j).collect(),
+        _ => Vec::new(),
+    };
+    for job in jobs {
+        let pasos = match job.get("steps") {
+            Some(Nodo::Lista(p)) => p.as_slice(),
+            _ => &[],
+        };
+        for paso in pasos {
+            let uses = paso.get("uses").and_then(Nodo::texto).unwrap_or("");
+            if uses.to_ascii_lowercase().starts_with("actions/checkout@") {
+                for (clave, valor) in pares(paso.get("with")) {
+                    if clave == "repository" && !valor.eq_ignore_ascii_case(REPO_TC2) {
+                        errores.push(format!(
+                            "checkout de un repository distinto de {REPO_TC2}: {valor}"
+                        ));
+                    }
+                }
             }
-        } else if clave == "PLUGIN_NOMBRE" {
-            nombre = true;
-            if valor != "taskcodetwo" {
-                errores.push(format!(
-                    "prefijo de revisoras distinto de taskcodetwo: {valor}"
-                ));
+            for (clave, valor) in pares(paso.get("env")) {
+                if clave == "plugin" {
+                    plugin = true;
+                    if valor != "${{ github.workspace }}/tc2-src/plugin" {
+                        errores.push(format!("PLUGIN fuera de tc2-src/plugin: {valor}"));
+                    }
+                } else if clave == "plugin_nombre" {
+                    nombre = true;
+                    if valor != "taskcodetwo" {
+                        errores.push(format!(
+                            "prefijo de revisoras distinto de taskcodetwo: {valor}"
+                        ));
+                    }
+                }
             }
         }
     }
@@ -3037,7 +3075,7 @@ fn el_workflow_del_revisor_pasa_el_lint() {
 #[test]
 fn cada_mutacion_del_revisor_da_su_error() {
     let texto = leer(REVISION_IA);
-    let casos: [(&str, &str, &str); 16] = [
+    let casos: [(&str, &str, &str); 19] = [
         // TASK-202: revisoras solo del plugin de TaskCodeTwo.
         (
             "      tc2-sha:\n",
@@ -3059,6 +3097,22 @@ fn cada_mutacion_del_revisor_da_su_error() {
             "          PLUGIN: ${{ github.workspace }}/plugin/x\n",
             "PLUGIN fuera de tc2-src/plugin",
         ),
+        // Formas equivalentes del YAML (revision de TASK-202b, IMP-1).
+        (
+            "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n          repository: charliebk/TaskCodeTwo\n          ref: ${{ steps.version.outputs.sha }}\n          path: tc2-src\n",
+            "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with: {persist-credentials: false, repository: evil/x, ref: '${{ steps.version.outputs.sha }}', path: tc2-src}\n",
+            "checkout de un repository distinto de charliebk/TaskCodeTwo: evil/x",
+        ),
+        (
+            "          repository: charliebk/TaskCodeTwo\n          ref: ${{ steps.version.outputs.sha }}\n",
+            "          \"Repository\": evil/x\n          ref: ${{ steps.version.outputs.sha }}\n",
+            "checkout de un repository distinto de charliebk/TaskCodeTwo: evil/x",
+        ),
+        (
+            "      tc2-sha:\n",
+            "      \"Plugin-Repo\": {type: string}\n      tc2-sha:\n",
+            "entrada plugin-* no admitida: plugin-repo",
+        ),
         (
             "          PLUGIN_NOMBRE: taskcodetwo\n",
             "          PLUGIN_NOMBRE: taskcode-plugin\n",
````

## Excluido del diff (13 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff b0e017bd57aa982017b50e46e091047d94904c22..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-202b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-202b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-202b/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-202b/planificacion/brainstorm/peticion-unificador-1.md              |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-202b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-202b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-202b/planificacion/brainstorm/salida-brainstorm-testing-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-202b/planificacion/plan-final.md                                    |   0
 tareas/03-en-revision/TASK-202b/revision/informe-revision-1-code-quality-reviewer.md                            |  28 +++++++++++
 tareas/03-en-revision/TASK-202b/revision/informe-revision-1-rust-wasm-reviewer.md                               |  28 +++++++++++
 tareas/03-en-revision/TASK-202b/revision/peticion-revision-1-code-quality-reviewer.md                           | 213 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-202b/revision/peticion-revision-1-rust-wasm-reviewer.md                              | 196 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-202b/tarea.md                                                       |  13 +++--
 13 files changed, 475 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

