# Peticion de revision — TASK-066c (ronda 1)

- Tarea: TASK-066c — recorrido, fases de solape, abandono/reasignacion y merge (parte c de TASK-066)
- Rama revisada: feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona
- Rama base: develop
- Commit revisado (HEAD): 879efb21ba8947a24240b8e71f8731a7e5dd4486
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-066c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-066c/tarea.md
- tareas/03-en-revision/TASK-066c/planificacion/
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/comun/remoto.rs
- crates/tc2/tests/comun/terminar.rs
- crates/tc2/tests/equipo.rs
- crates/tc2/tests/solape.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
879efb21 chore(TASK-066c): criterios y autorrevision
3dc39af1 test(TASK-066c): la heredada con actividad reciente prueba que no espera dias
9d9fcfc0 test(TASK-066c): fases de solape, abandono y merge en el recorrido de tres personas
ba828ccd chore(TASK-066c): tarea en curso
53e46fda merge(TASK-066c): develop en feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona para seguir con la parte
````

## Diff de tu dominio (6 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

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
tareas/{01-en-diseno => 02-en-curso}/TASK-066c/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066c/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066c/tarea.md                                    | 14 ++++++++++----
 3 files changed, 10 insertions(+), 4 deletions(-)
````

## Tests del diff (6 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/comun/remoto.rs" ":(literal)crates/tc2/tests/comun/terminar.rs" ":(literal)crates/tc2/tests/equipo.rs" ":(literal)crates/tc2/tests/solape.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/comun/mod.rs      |   1 +
 crates/tc2/tests/comun/remoto.rs   |  28 ++++++++++++-
 crates/tc2/tests/comun/terminar.rs | 148 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/equipo.rs         | 341 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-------
 crates/tc2/tests/solape.rs         |  16 +-------
 crates/tc2/tests/terminar.rs       | 106 +++++--------------------------------------------
 6 files changed, 514 insertions(+), 126 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

