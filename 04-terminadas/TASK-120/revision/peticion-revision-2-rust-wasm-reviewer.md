# Peticion de revision — TASK-120 (ronda 2)

- Tarea: TASK-120 — Seguimiento de F3-2: menores aceptados de tc2 import
- Rama revisada: fix/task-120-seguimiento-de-f3-2-menores-aceptados-de
- Rama base: develop
- Commit revisado (HEAD): 6720957298f3cf6bc5499fa6be6ff280e5ffa0d2
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-120 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 0a9fde1b47e49f84ba2ba8a5039bcf0c1ce3bdbb (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (5 hallazgo(s)))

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

- tareas/03-en-revision/TASK-120/tarea.md
- tareas/03-en-revision/TASK-120/planificacion/
- crates/tc2/src/importar/fichero.rs
- crates/tc2/src/importar/mod.rs
- crates/tc2/tests/importar.rs
- docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lib.rs:682 y crates/tc2/src/importar/mod.rs:394 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 0a9fde1b47e49f84ba2ba8a5039bcf0c1ce3bdbb..HEAD)

````
6720957 chore(TASK-120): autorrevision 4D ronda 2
cb08b44 fix(TASK-120): hallazgos de la revision ronda 1
e782066 chore(TASK-120): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 0a9fde1b47e49f84ba2ba8a5039bcf0c1ce3bdbb..HEAD)

````diff
diff --git a/crates/tc2/src/importar/fichero.rs b/crates/tc2/src/importar/fichero.rs
index 3250f95..6e4e645 100644
--- a/crates/tc2/src/importar/fichero.rs
+++ b/crates/tc2/src/importar/fichero.rs
@@ -25,7 +25,8 @@
 //! La cabecera puede llevar lineas en blanco delante y espacios tras cada
 //! `---`. Se recomienda poner `lote:`: sin el, el lote es el slug del
 //! nombre del fichero y un fichero renombrado solo reconoce lo ya importado
-//! por la clave y el titulo identico (TASK-120).
+//! por la clave y el titulo plegado igual (sin mayusculas, tildes ni
+//! signos; TASK-120).
 
 use std::collections::{BTreeMap, BTreeSet};
 
diff --git a/crates/tc2/src/importar/mod.rs b/crates/tc2/src/importar/mod.rs
index 2674427..e900b45 100644
--- a/crates/tc2/src/importar/mod.rs
+++ b/crates/tc2/src/importar/mod.rs
@@ -105,9 +105,11 @@ impl Importar {
     }
 
     /// El lote sale del nombre del fichero (sin `lote:` en la cabecera):
-    /// una tarea de otro lote con la misma clave y el titulo identico
-    /// tambien cuenta como importada, y renombrar el fichero no duplica
-    /// (TASK-120, D2).
+    /// una tarea de otro lote con la misma clave y el titulo plegado igual
+    /// (sin mayusculas, tildes ni signos) tambien cuenta como importada, y
+    /// renombrar el fichero no duplica (TASK-120, D2). Riesgo aceptado: una
+    /// entrada de otro plan con esa clave y ese titulo plegado cuenta como
+    /// existente sin ningun aviso.
     #[must_use]
     pub fn sin_cabecera(mut self) -> Self {
         self.sin_cabecera = true;
@@ -170,7 +172,7 @@ impl Operacion for Importar {
             }
         }
         // Sin cabecera, la segunda via: misma clave en cualquier lote y
-        // titulo duplicado exacto (TASK-120, D2).
+        // titulo plegado igual, `Parecido::Duplicado` (TASK-120, D2).
         let mut renombradas: BTreeSet<String> = BTreeSet::new();
         if self.sin_cabecera {
             for e in &self.entradas {
@@ -586,7 +588,7 @@ mod tests {
     }
 
     /// TASK-120 C2: sin cabecera, el mismo fichero renombrado reconoce lo
-    /// que ya importo (misma clave y titulo identico) y no lo duplica.
+    /// que ya importo (misma clave y titulo plegado igual) y no lo duplica.
     #[test]
     fn renombrar_sin_cabecera_no_duplica() {
         let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A1"))]);
@@ -595,8 +597,8 @@ mod tests {
         assert_eq!(plan_de(&op, &e), (0, vec!["TASK-001".to_owned()]));
     }
 
-    /// TASK-120 C2: la segunda via exige el titulo identico y solo vale sin
-    /// cabecera; una dependencia a la reconocida apunta a ella.
+    /// TASK-120 C2: la segunda via exige el titulo plegado igual y solo vale
+    /// sin cabecera; una dependencia a la reconocida apunta a ella.
     #[test]
     fn la_segunda_via_exige_titulo_y_solo_sin_cabecera() {
         let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A1"))]);
@@ -610,6 +612,29 @@ mod tests {
         let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A2"))]);
         let op = Importar::nuevo("x", 0, entradas("### A1 Uno\n> o\n- c\n")).sin_cabecera();
         assert_eq!(plan_de(&op, &e), (1, Vec::new()));
+        // La clave casa por el final del lote tras la barra: `A1` no es
+        // `x/A10` aunque el titulo plegado sea igual.
+        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "x/A10"))]);
+        let op = Importar::nuevo("y", 0, entradas("### A1 Uno\n> o\n- c\n")).sin_cabecera();
+        assert_eq!(plan_de(&op, &e), (1, Vec::new()));
+        // La reconocida es del mismo plan: no sale como parecida de una
+        // entrada nueva de titulo casi igual.
+        let titulo = "Exportar los informes semanales del equipo";
+        let e = prueba::estado(&[(
+            "TASK-001",
+            importada("TASK-001", &format!("A1 {titulo}"), "lote/A1"),
+        )]);
+        let op = Importar::nuevo(
+            "x",
+            0,
+            entradas(&format!(
+                "### A1 {titulo}\n> o\n- c\n### A2 {titulo}\n> o\n- c\n"
+            )),
+        )
+        .sin_cabecera();
+        assert_eq!(plan_de(&op, &e), (1, vec!["TASK-001".to_owned()]));
+        let p = op.plan().unwrap_or_default();
+        assert!(p.parecidas.is_empty(), "{:?}", p.parecidas);
         // Reconocida, una entrada nueva que depende de ella la resuelve.
         let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A1"))]);
         let op = Importar::nuevo(
diff --git a/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md b/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
index 1690218..c217906 100644
--- a/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
+++ b/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
@@ -532,8 +532,13 @@ nueva, decisión D1 de TASK-029 (aceptada por Carlos con la consigna del
 - **Lo que no hace**: un import no sincroniza. La tarea ya importada no se
   actualiza aunque su entrada cambie en el fichero; sale en `existentes=`.
 - **Sin cabecera** (TASK-120, D2): además del prefijo `<lote>/`, cuenta
-  como ya importada una tarea de cualquier lote con la misma `<clave>` y el
-  título idéntico, así que renombrar el fichero no duplica. Se recomienda
+  como ya importada una tarea de cualquier lote con la misma `<clave>` (su
+  `lote` acaba en `/<clave>`) y el título plegado igual: igual salvo
+  mayúsculas, tildes y signos (`plegar`, el mismo criterio que `Duplicado`
+  en las parecidas), así que renombrar el fichero no duplica. Riesgo
+  aceptado: una entrada de otro plan con la misma clave y el título plegado
+  igual también cuenta como existente (sale en `existentes=` sin crearse) y
+  no queda ninguna señal de que se reconoció por esta vía. Se recomienda
   poner `lote:` en la cabecera.
 - **Hito**: es `sprint` (D2 de TASK-029); el «hito de decisiones» de F1-18
   sigue fuera y se conserva como clave desconocida.
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 0a9fde1b47e49f84ba2ba8a5039bcf0c1ce3bdbb..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-120/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-120/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-120/revision/informe-revision-1-code-quality-reviewer.md         |  55 +++++++
 tareas/03-en-revision/TASK-120/revision/informe-revision-1-rust-wasm-reviewer.md            |  76 +++++++++
 tareas/03-en-revision/TASK-120/revision/peticion-revision-1-code-quality-reviewer.md        |  97 ++++++++++++
 tareas/03-en-revision/TASK-120/revision/peticion-revision-1-rust-wasm-reviewer.md           | 872 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-120/tarea.md                                    |   8 +-
 7 files changed, 1106 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 0a9fde1b47e49f84ba2ba8a5039bcf0c1ce3bdbb..HEAD -- ":(literal)crates/tc2/tests/importar.rs"
````

````
crates/tc2/tests/importar.rs | 50 ++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 50 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

