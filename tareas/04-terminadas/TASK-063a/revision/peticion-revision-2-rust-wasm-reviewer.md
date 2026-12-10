# Peticion de revision — TASK-063a (ronda 2)

- Tarea: TASK-063a — planificar y --simular con movimientos, config, precondiciones y estado real (parte a de TASK-063)
- Rama revisada: feature/task-063-f9-1-taskctl-actualizar-simular
- Rama base: develop
- Commit revisado (HEAD): 8fbe82daaf6c632372fd47ad4db9c515d9934ad8
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-063a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde d06c568e95920c7e16f7facfe118e5c7b1e13b24 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (8 hallazgo(s)))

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

- tareas/03-en-revision/TASK-063a/tarea.md
- tareas/03-en-revision/TASK-063a/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/tests/actualizar_proyecto.rs
- docs/referencia.en.md
- docs/referencia.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar.rs:300 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log d06c568e95920c7e16f7facfe118e5c7b1e13b24..HEAD)

````
8fbe82da chore(TASK-063a): informes de la ronda 1 y autorrevision de las correcciones
739ef4ca fix(TASK-063a): config 2.0 invalida se rechaza; id repetido y formato de la 0.16; textos de actualizar (ronda 1)
1c0510c9 chore(TASK-063a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff d06c568e95920c7e16f7facfe118e5c7b1e13b24..HEAD)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 39793013..bf86e9af 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,12 +39,12 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--json] (plan de migracion del proyecto de la 0.16 a la 2.0; aplicarlo llega con F9-2) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--json] (migration plan of the project from 0.16 to 2.0; applying it comes with F9-2) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
     QUE_ACTUALIZAR {
-        es: "Actualiza el propio tc2 a la ultima version o a la indicada.",
-        en: "Updates tc2 itself to the latest or to the given version.",
+        es: "Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.",
+        en: "With --simular, tells what would change when moving the project from 0.16 to 2.0; with --cli, updates tc2 itself to the latest or to the given version.",
     }
     GESTIONADO_POR_PLUGIN {
         es: "este tc2 es el del plugin ({ruta}) y lo actualiza el plugin: motivo=gestionado-por-plugin arreglo=\"actualiza el plugin taskcodetwo con /plugin en Claude Code\"",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index ce69e244..38df85be 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -160,7 +160,7 @@ fn motivo(doc: &Documento) -> Option<String> {
 /// orden de carpeta e ID. Devuelve tambien las precondiciones (tareas a
 /// medias) y los totales.
 fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Informe> {
-    let mut tareas: Vec<(String, &str, String)> = Vec::new();
+    let mut tareas: Vec<(String, &str, String, String)> = Vec::new();
     for ruta in vista.rutas() {
         let Some(resto) = ruta.strip_prefix("tareas/") else {
             continue;
@@ -168,16 +168,24 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
         let partes: Vec<&str> = resto.split('/').collect();
         if let [carpeta, id, "tarea.md"] = partes[..]
             && let Some((_, estado)) = CARPETAS.iter().find(|(c, _)| *c == carpeta)
-            && id_de_carpeta(id).is_some()
+            && let Some(canonico) = id_de_carpeta(id)
         {
-            tareas.push((ruta.clone(), estado, format!("tareas/{carpeta}/{id}")));
+            tareas.push((
+                ruta.clone(),
+                estado,
+                format!("tareas/{carpeta}/{id}"),
+                canonico,
+            ));
         }
     }
     let rutas: Vec<String> = tareas.iter().map(|t| t.0.clone()).collect();
     let textos = vista.leer_varios(&rutas).map_err(error_de)?;
     let mut acciones = Vec::new();
-    for ((_, estado, carpeta), texto) in tareas.into_iter().zip(textos) {
-        let id = carpeta.rsplit('/').next().unwrap_or_default().to_owned();
+    let mut vistos = std::collections::BTreeSet::new();
+    for ((_, estado, carpeta, id), texto) in tareas.into_iter().zip(textos) {
+        // MEN-3 de la ronda 1: el mismo ID en dos carpetas chocaria en el
+        // destino; el plan lo dice (F9-2 no podra aplicarlo asi).
+        let repetido = !vistos.insert(id.clone());
         let doc = texto.as_deref().map(crate::tarea::leer);
         let retiradas = match &doc {
             Some(Ok(Documento::Formato1(..))) => {
@@ -211,6 +219,9 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
             // Una tarea que no se lee se mueve igual; el plan lo dice.
             _ => a = a.con("aviso", "ilegible"),
         }
+        if repetido {
+            a = a.con("aviso", "id-repetido");
+        }
         acciones.push(a);
         if A_MEDIAS.contains(&estado) {
             plan.precondiciones += 1;
@@ -230,7 +241,8 @@ fn claves_016(texto: &str) -> Vec<String> {
         .lines()
         .filter(|l| !l.starts_with([' ', '\t', '#', '-']))
         .filter_map(|l| l.split_once(':').map(|(k, _)| k.trim().to_owned()))
-        .filter(|k| !k.is_empty())
+        // `formato` lo fija la accion `anadir` (MEN-2 de la ronda 1).
+        .filter(|k| !k.is_empty() && k != "formato")
         .collect()
 }
 
@@ -298,12 +310,23 @@ pub fn planificar(g: &Git, dir: &Path) -> Result<Plan, Informe> {
         .next()
         .flatten();
     let mut plan = Plan::default();
-    if texto_config
-        .as_deref()
-        .is_some_and(|t| crate::config::leer(t).is_ok())
-    {
-        plan.ya_migrado = true;
-        return Ok(plan);
+    // IMP-1 de la ronda 1: solo una config sin `---` o sin `formato: 2` es de
+    // la 0.16; una de la 2.0 invalida, de un formato mas nuevo o con YAML roto
+    // no se migra (el plan la pisaria).
+    match texto_config.as_deref().map(crate::config::leer) {
+        Some(Ok(_)) => {
+            plan.ya_migrado = true;
+            return Ok(plan);
+        }
+        Some(Err(e)) if e.motivo != crate::config::Motivo::Formato => {
+            let mut i = Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                .con("motivo", format!("config-{}", e.motivo.nombre()));
+            if let Some(err) = e.errores.into_iter().next() {
+                i = i.diagnostico(err.mensaje);
+            }
+            return Err(i);
+        }
+        _ => {}
     }
     let mut acciones = movimientos(&vista, &mut plan)?;
     acciones.extend(config(texto_config.as_deref()));
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index 3a32b94d..b28aa6bf 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -6,7 +6,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 
 | Command | What it does |
 |---|---|
-| [`actualizar`](#actualizar) | Updates tc2 itself to the latest or to the given version. |
+| [`actualizar`](#actualizar) | With --simular, tells what would change when moving the project from 0.16 to 2.0; with --cli, updates tc2 itself to the latest or to the given version. |
 | [`actualizar-rama`](#actualizar-rama) | Brings the new changes of its base into the task branch. |
 | [`approve`](#approve) | Approves the plan of a task or asks for changes; also approves a milestone. |
 | [`auto`](#auto) | Takes a task through its whole cycle in automatic mode, stopping at the human gates. |
@@ -50,10 +50,10 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 
 ## actualizar
 
-Updates tc2 itself to the latest or to the given version.
+With --simular, tells what would change when moving the project from 0.16 to 2.0; with --cli, updates tc2 itself to the latest or to the given version.
 
 ```text
-tc2 actualizar --simular [--json] (migration plan of the project from 0.16 to 2.0; applying it comes with F9-2) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
diff --git a/docs/referencia.md b/docs/referencia.md
index 2b002eac..6890ef23 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -6,7 +6,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 
 | Orden | Que hace |
 |---|---|
-| [`actualizar`](#actualizar) | Actualiza el propio tc2 a la ultima version o a la indicada. |
+| [`actualizar`](#actualizar) | Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --cli, actualiza el propio tc2 a la ultima version o a la indicada. |
 | [`actualizar-rama`](#actualizar-rama) | Trae a la rama de la tarea lo nuevo de su base. |
 | [`approve`](#approve) | Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito. |
 | [`auto`](#auto) | Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas. |
@@ -50,10 +50,10 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 
 ## actualizar
 
-Actualiza el propio tc2 a la ultima version o a la indicada.
+Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
 
 ```text
-tc2 actualizar --simular [--json] (plan de migracion del proyecto de la 0.16 a la 2.0; aplicarlo llega con F9-2) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff d06c568e95920c7e16f7facfe118e5c7b1e13b24..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-063a/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-063a/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-063a/revision/informe-revision-1-code-quality-reviewer.md         |  39 ++++++++
 tareas/03-en-revision/TASK-063a/revision/informe-revision-1-rust-wasm-reviewer.md            |  62 ++++++++++++
 tareas/03-en-revision/TASK-063a/revision/peticion-revision-1-code-quality-reviewer.md        | 124 +++++++++++++++++++++++
 tareas/03-en-revision/TASK-063a/revision/peticion-revision-1-rust-wasm-reviewer.md           | 542 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-063a/tarea.md                                    |  13 ++-
 7 files changed, 777 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff d06c568e95920c7e16f7facfe118e5c7b1e13b24..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 67 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++---
 1 file changed, 64 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

