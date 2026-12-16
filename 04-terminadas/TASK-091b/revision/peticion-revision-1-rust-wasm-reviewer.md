# Peticion de revision — TASK-091b (ronda 1)

- Tarea: TASK-091b — lote real de 4 tareas en el E2E (parte b de TASK-091)
- Rama revisada: feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t
- Rama base: develop
- Commit revisado (HEAD): 052c8c4042f24c2e3be7b630ff0c613af3457b41
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-091b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-091b/tarea.md
- tareas/03-en-revision/TASK-091b/planificacion/
- crates/tc2/tests/agente_git/mod.rs
- crates/tc2/tests/plataforma_e2e.rs

## Commits a revisar (git log develop..HEAD)

````
052c8c40 chore(TASK-091b): resultado, evidencia de las tres ejecuciones y autorrevision
9be4165b test(TASK-091b): la roja vale apartada por tope o por la puerta de verificacion
e4b19b86 test(TASK-091b): retomada tras TASK-207; el conductor espera verificacion-pendiente
804a2f3d merge(TASK-091b): develop con TASK-207 (puerta de verificacion del lote)
05d7568a chore(TASK-091b): en espera de TASK-207 (la roja se integro con verificacion en failure)
45bc5cd0 chore(TASK-091b): evidencia de la segunda ejecucion (la roja se integra con verificacion en failure)
b7b1b912 test(TASK-091b): la correccion de la roja deja commit; guardar sin commit falla
3269ab72 test(TASK-091b): lote real de 4 que aparta la roja y su dependiente
021f382c chore(TASK-091b): tarea en curso
9e7b1c35 merge(TASK-091b): develop en feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 2; git diff develop..HEAD -- <tus ficheros>)

````diff
(solo cambian tests: ver "Tests del diff" mas abajo)
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-091b/tarea.md                                                     |  45 -----------------------------------
 tareas/02-en-curso/TASK-091b/evidencia/lote-real-1-sin-cambios.log                         | 132 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/02-en-curso/TASK-091b/evidencia/lote-real-2-roja-integrada.log                      |  76 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/02-en-curso/TASK-091b/evidencia/lote-real-3-ok.log                                  | 117 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{01-en-diseno => 02-en-curso}/TASK-091b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-091b/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-091b/tarea.md                                                      |  68 ++++++++++++++++++++++++++++++++++++++++++++++++++++
 7 files changed, 393 insertions(+), 45 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/agente_git/mod.rs" ":(literal)crates/tc2/tests/plataforma_e2e.rs"
````

````
crates/tc2/tests/agente_git/mod.rs |   2 +-
 crates/tc2/tests/plataforma_e2e.rs | 525 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++--------------------------------------------------
 2 files changed, 360 insertions(+), 167 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

