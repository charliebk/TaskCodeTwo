# Peticion de revision — TASK-055b (ronda 2)

- Tarea: TASK-055b — Regla 4D en las instrucciones de la revisora y en el informe (parte b de TASK-055)
- Rama revisada: feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea
- Rama base: develop
- Commit revisado (HEAD): fc868e37744ab3f76821be501e1371206c35a4e8
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-055b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde dbb64dad3123895ef1a2f1f804de5b3a3c5db1d6 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-055b/tarea.md
- tareas/03-en-revision/TASK-055b/planificacion/
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/tests/inyeccion.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/mod.rs:2013 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log dbb64dad3123895ef1a2f1f804de5b3a3c5db1d6..HEAD)

````
fc868e37 docs(TASK-055b): estados de la ronda 1 y autorrevision de la correccion
517db576 test(TASK-055b): la linea de la Regla 4D lleva el id escapado por plano
68cad08f test(TASK-055b): id hostil en la seccion Regla 4D, varios ids y regla_4d opcional en el esquema (IMP-1, MEN-1)
8077aac6 chore(TASK-055b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff dbb64dad3123895ef1a2f1f804de5b3a3c5db1d6..HEAD)

````diff
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index a9584f1a..d85b1475 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -2298,6 +2298,13 @@ mod tests {
             textos(&e["$defs"]["hallazgo"]["properties"]["regla_4d"]["enum"]),
             ds
         );
+        // `regla_4d` es opcional tambien en el esquema (MEN-1 de la ronda 1).
+        let obligatorias = textos(&e["$defs"]["hallazgo"]["required"]);
+        assert!(!obligatorias.is_empty());
+        assert!(
+            !obligatorias.iter().any(|c| c == "regla_4d"),
+            "{obligatorias:?}"
+        );
         assert_eq!(e["properties"]["version"]["const"], VERSION);
         let v = validar("r", MIXTA, &diff(), None);
         let salida = serde_json::to_value(&v).unwrap_or_else(|x| panic!("{x}"));
@@ -2408,17 +2415,19 @@ mod tests {
         let mut d2 = abierto("D2", "IMPORTANTE", 5, EV_BORDE);
         d2.hallazgo.regla_4d = Some(Regla4d::Disfraz);
         d2.estado = Estado::Cerrado;
+        let mut d3 = abierto("D3", "IMPORTANTE", 20, EV_BORDE);
+        d3.hallazgo.regla_4d = Some(Regla4d::Duplicacion);
         let md = InformeTarea::nuevo(
             "TASK-001",
             (1, &"a".repeat(40), 1),
             ("failure", Dictamen::Rojo),
             "r",
-            vec![d1, d2, abierto("S1", "MENOR", 8, EV_BORDE)],
+            vec![d1, d2, abierto("S1", "MENOR", 8, EV_BORDE), d3],
         )
         .markdown();
         assert!(
             md.ends_with(
-                "\n## Regla 4D\n\n- Duplicacion: D1\n- Desviacion: cumple\n- Diluvio: cumple\n- Disfraz: cumple\n"
+                "\n## Regla 4D\n\n- Duplicacion: D1, D3\n- Desviacion: cumple\n- Diluvio: cumple\n- Disfraz: cumple\n"
             ),
             "{md}"
         );
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff dbb64dad3123895ef1a2f1f804de5b3a3c5db1d6..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-055b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-055b/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-055b/revision/informe-revision-1-code-quality-reviewer.md         |  55 ++++++++++++
 tareas/03-en-revision/TASK-055b/revision/informe-revision-1-rust-wasm-reviewer.md            |  65 ++++++++++++++
 tareas/03-en-revision/TASK-055b/revision/peticion-revision-1-code-quality-reviewer.md        | 148 +++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-055b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 475 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-055b/tarea.md                                    |  15 +++-
 7 files changed, 755 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff dbb64dad3123895ef1a2f1f804de5b3a3c5db1d6..HEAD -- ":(literal)crates/tc2/tests/inyeccion.rs"
````

````
crates/tc2/tests/inyeccion.rs | 11 ++++++++++-
 1 file changed, 10 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

