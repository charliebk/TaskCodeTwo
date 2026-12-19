# Peticion de revision — TASK-212b (ronda 2)

- Tarea: TASK-212b — plan e historia (120 min) (parte b de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): ef2f673dea7c4b6ae44a3a34b25eb20ec17f7d2f
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 16133af5d0e057b51aee7dee7b3a81f74d4ed768 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (7 hallazgo(s)))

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

- tareas/03-en-revision/TASK-212b/tarea.md
- tareas/03-en-revision/TASK-212b/planificacion/
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/historia.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| R1-01 | IMPORTANTE | corregido (a11a25e6) | crates/tc2/tests/actualizar_proyecto.rs:1470 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 16133af5d0e057b51aee7dee7b3a81f74d4ed768..HEAD)

````
ef2f673d docs(TASK-212b): autorrevision de la ronda 2
a11a25e6 fix(TASK-212b): test del token en lo versionado y lectura de .git/taskcode solo de lo que va al legado
edba7b83 chore(TASK-212b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 16133af5d0e057b51aee7dee7b3a81f74d4ed768..HEAD)

````diff
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 5b2df09b..895274a5 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -476,9 +476,14 @@ fn leer_git_taskcode(comun: &Path) -> Result<Option<Vec<Local>>, Informe> {
             let utf8 = utf8 && nombre.to_str().is_some();
             if e.file_type().map_err(|e| error_de_io(&p, &e))?.is_dir() {
                 pila.push((p, ruta, utf8));
-            } else {
-                let bytes = std::fs::read(&p).map_err(|e| error_de_io(&p, &e))?;
-                v.push(Local { ruta, bytes, utf8 });
+            } else if legado::al_legado(&ruta).is_some() {
+                // Solo se lee lo que va al legado: un fichero que no va
+                // (`cadena.lock`, fila 77) y desaparece no rompe la orden.
+                match std::fs::read(&p) {
+                    Ok(bytes) => v.push(Local { ruta, bytes, utf8 }),
+                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
+                    Err(e) => return Err(error_de_io(&p, &e)),
+                }
             }
         }
     }
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index eb8719e2..ad2464eb 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -658,8 +658,8 @@ pub(super) mod tests {
             .acciones
             .iter()
             .find(|a| a.ruta == "tareas/00-planificadas/TASK-001")
-            .and_then(|a| a.extra.iter().find(|(k, _)| *k == "hash"))
-            .map(|(_, v)| v.clone())
+            .and_then(|a| a.valor("hash"))
+            .map(str::to_owned)
             .unwrap();
         // `sh` recorta: el fichero acaba en salto de linea.
         assert_eq!(
````

## Excluido del diff (13 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 16133af5d0e057b51aee7dee7b3a81f74d4ed768..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-212b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-212b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-212b/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-212b/planificacion/brainstorm/peticion-unificador-1.md              |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-212b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-212b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-212b/planificacion/brainstorm/salida-brainstorm-testing-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-212b/planificacion/plan-final.md                                    |   0
 tareas/03-en-revision/TASK-212b/revision/informe-revision-1-code-quality-reviewer.md                            |  28 +++
 tareas/03-en-revision/TASK-212b/revision/informe-revision-1-rust-wasm-reviewer.md                               |  28 +++
 tareas/03-en-revision/TASK-212b/revision/peticion-revision-1-code-quality-reviewer.md                           | 143 +++++++++++++
 tareas/03-en-revision/TASK-212b/revision/peticion-revision-1-rust-wasm-reviewer.md                              | 921 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-212b/tarea.md                                                       |  14 +-
 13 files changed, 1131 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 16133af5d0e057b51aee7dee7b3a81f74d4ed768..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 19 +++++++++++++------
 1 file changed, 13 insertions(+), 6 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

