# Peticion de revision — TASK-066a (ronda 1)

- Tarea: TASK-066a — helpers comunes (parte a de TASK-066)
- Rama revisada: feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona
- Rama base: develop
- Commit revisado (HEAD): 604259b2fd8b88ba0f7740259ed15fbee5152d8d
- Fecha: 2026-12-12
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-066a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-066a/tarea.md
- tareas/03-en-revision/TASK-066a/planificacion/
- crates/tc2/tests/alta.rs
- crates/tc2/tests/ciclo.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/comun/remoto.rs
- crates/tc2/tests/estimacion.rs
- crates/tc2/tests/importar.rs
- crates/tc2/tests/liberar.rs
- crates/tc2/tests/solape.rs
- crates/tc2/tests/toma.rs

## Commits a revisar (git log develop..HEAD)

````
604259b2 chore(TASK-066a): constancia de autorrevision
c1b9b8ea chore(TASK-066a): autorrevision 4D
4b3ec0d3 test(TASK-066a): helpers comunes a_la_vez, clon_de y equipo; migrados sus usos
f7f2f3bc chore(TASK-066a): tarea en curso
````

## Diff de tu dominio (9 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
(solo cambian tests: ver "Tests del diff" mas abajo)
````

## Excluido del diff (11 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/brainstorm/peticion-brainstorm-dominio-1.md      | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/brainstorm/peticion-unificador-1.md              | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/brainstorm/salida-brainstorm-dominio-1.md        | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/brainstorm/salida-brainstorm-testing-1.md        | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/planificacion/plan-final.md                                    | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066a/tarea.md                                                       | 9 ++++++++-
 11 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (9 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/alta.rs" ":(literal)crates/tc2/tests/ciclo.rs" ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/comun/remoto.rs" ":(literal)crates/tc2/tests/estimacion.rs" ":(literal)crates/tc2/tests/importar.rs" ":(literal)crates/tc2/tests/liberar.rs" ":(literal)crates/tc2/tests/solape.rs" ":(literal)crates/tc2/tests/toma.rs"
````

````
crates/tc2/tests/alta.rs         | 100 +++++++++++++++++++++++++++++++++++++++++-----------------------------------------------------------
 crates/tc2/tests/ciclo.rs        |  24 +++++++++++-------------
 crates/tc2/tests/comun/mod.rs    |  21 +++++++++++++++++++++
 crates/tc2/tests/comun/remoto.rs |  24 ++++++++++++++++++++++++
 crates/tc2/tests/estimacion.rs   |   5 ++---
 crates/tc2/tests/importar.rs     |  53 +++++++++++++++++++++++------------------------------
 crates/tc2/tests/liberar.rs      |  19 ++++++-------------
 crates/tc2/tests/solape.rs       |  17 +++++++++--------
 crates/tc2/tests/toma.rs         |  45 ++++++++++++++++++---------------------------
 9 files changed, 155 insertions(+), 153 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

