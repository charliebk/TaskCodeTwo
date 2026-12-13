# Peticion de revision — TASK-067b (ronda 1)

- Tarea: TASK-067b — ninguna entrada hostil salta una puerta y adenda de F1-8 (parte b de TASK-067)
- Rama revisada: feature/task-067-f9-5-prueba-de-seguridad
- Rama base: develop
- Commit revisado (HEAD): b49a8e6036be2060c85f73c707378540e835c044
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-067b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-067b/tarea.md
- tareas/03-en-revision/TASK-067b/planificacion/
- crates/tc2/tests/comun/catalogo.rs
- crates/tc2/tests/seguridad.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
b49a8e60 chore(TASK-067b): autorrevision
79d9cb7b feat(TASK-067b): F9-5 puertas: config relajada del PR y aprobacion falsificada
e107911b chore(TASK-067b): tarea en curso
d034f7fc merge(TASK-067b): develop en feature/task-067-f9-5-prueba-de-seguridad para seguir con la parte
````

## Diff de tu dominio (3 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
(solo cambian tests: ver "Tests del diff" mas abajo)
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-067b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-067b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-067b/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/catalogo.rs" ":(literal)crates/tc2/tests/seguridad.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/comun/catalogo.rs |  7 ++++---
 crates/tc2/tests/seguridad.rs      | 60 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++---
 crates/tc2/tests/terminar.rs       | 62 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 3 files changed, 123 insertions(+), 6 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

