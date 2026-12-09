# Peticion de revision — TASK-090a (ronda 2)

- Tarea: TASK-090a — error guardado al cerrar y resumen de finish (parte a de TASK-090)
- Rama revisada: feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de
- Rama base: develop
- Commit revisado (HEAD): 0f093825cbde4f908a4a14d5cbbb35894bfb15ee
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-090a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 4a63f6fc2da6ede0da8c819e480ef4f46718f114 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-090a/tarea.md
- tareas/03-en-revision/TASK-090a/planificacion/
- crates/tc2/src/estimacion/duracion.rs
- crates/tc2/tests/terminar.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/terminar/mod.rs (resumen_de) y crates/tc2/tests/terminar.rs | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 4a63f6fc2da6ede0da8c819e480ef4f46718f114..HEAD)

````
0f093825 chore(TASK-090a): estado de los hallazgos de la ronda 1 y autorrevision
834bd7ed fix(TASK-090a): correcciones de la ronda 1 (IMP-1, MEN-1)
ce4f1ce0 chore(TASK-090a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 4a63f6fc2da6ede0da8c819e480ef4f46718f114..HEAD)

````diff
diff --git a/crates/tc2/src/estimacion/duracion.rs b/crates/tc2/src/estimacion/duracion.rs
index aec24741..09ce5ff7 100644
--- a/crates/tc2/src/estimacion/duracion.rs
+++ b/crates/tc2/src/estimacion/duracion.rs
@@ -61,13 +61,16 @@ impl Duracion {
     }
 }
 
+/// La fila de `x`: `error_min` es la diferencia de los minutos ya
+/// redondeados (MEN-1 de la ronda 1: la resta de la fila cuadra); las razones
+/// salen de las cifras sin redondear.
 fn fila_de(x: &ErrorFase) -> String {
     format!(
         "| {} | {} | {} | {} | {:.2} | {:.2} |\n",
         x.fase,
         minutos(x.estimado),
         minutos(x.real),
-        minutos(x.absoluto),
+        minutos(x.estimado).abs_diff(minutos(x.real)),
         x.relativo,
         x.razon
     )
@@ -172,6 +175,19 @@ mod tests {
         );
     }
 
+    /// MEN-1 de la ronda 1: con medios minutos, `error_min` es la resta de
+    /// los minutos escritos (52 - 40), no el error redondeado aparte (11).
+    #[test]
+    fn el_error_de_la_fila_cuadra_con_sus_minutos() {
+        let m = Medida {
+            errores: vec![error_fase("total", 51.6, 40.4)],
+            agente: None,
+        };
+        let texto = escribir(&Ok(m), false);
+        let fila = "| total | 52 | 40 | 12 | 0.28 | 1.28 |\n";
+        assert!(texto.contains(fila), "{texto}");
+    }
+
     /// TASK-090a, criterio 3: sin cifras, el motivo y ninguna fila; sin el
     /// `git log`, `historia: sin-log`.
     #[test]
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 4a63f6fc2da6ede0da8c819e480ef4f46718f114..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-090a/planificacion/brainstorm/peticion-plan-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-090a/planificacion/plan-final.md                 |    0
 tareas/03-en-revision/TASK-090a/revision/informe-revision-1-rust-wasm-reviewer.md            |   47 ++++
 tareas/03-en-revision/TASK-090a/revision/peticion-revision-1-rust-wasm-reviewer.md           | 1238 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-090a/tarea.md                                    |   11 +-
 5 files changed, 1293 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 4a63f6fc2da6ede0da8c819e480ef4f46718f114..HEAD -- ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/terminar.rs | 3 +++
 1 file changed, 3 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

