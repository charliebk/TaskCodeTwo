# Peticion de revision — TASK-066d (ronda 1)

- Tarea: TASK-066d — variantes reales `#[ignore]` (parte d de TASK-066)
- Rama revisada: feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona
- Rama base: develop
- Commit revisado (HEAD): 9cffbd2812a1b00bc4a8e560ddc39ac2b3bb0995
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-066d (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-066d/tarea.md
- tareas/03-en-revision/TASK-066d/planificacion/
- crates/tc2/tests/agente_git/equipo.rs
- crates/tc2/tests/agente_git/mod.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/equipo.rs
- crates/tc2/tests/plataforma_e2e.rs

## Commits a revisar (git log develop..HEAD)

````
9cffbd28 chore(TASK-066d): criterios y autorrevision
0da3a0e5 test(TASK-066d): tres altas a la vez e identidad real contra GitHub
f56704ed chore(TASK-066d): tarea en curso
210fa188 merge(TASK-066d): develop en feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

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
tareas/{01-en-diseno => 02-en-curso}/TASK-066d/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066d/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-066d/tarea.md                                    | 14 ++++++++++----
 3 files changed, 10 insertions(+), 4 deletions(-)
````

## Tests del diff (5 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/agente_git/equipo.rs" ":(literal)crates/tc2/tests/agente_git/mod.rs" ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/equipo.rs" ":(literal)crates/tc2/tests/plataforma_e2e.rs"
````

````
crates/tc2/tests/agente_git/equipo.rs | 195 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/agente_git/mod.rs    |  60 ++++++++++++++++++++++++++++++++++++++++--------
 crates/tc2/tests/comun/mod.rs         |  16 +++++++++++++
 crates/tc2/tests/equipo.rs            |  27 +++++++++++++---------
 crates/tc2/tests/plataforma_e2e.rs    | 172 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-----------------------------
 5 files changed, 413 insertions(+), 57 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

