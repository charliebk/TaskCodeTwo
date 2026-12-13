# Peticion de revision — TASK-071b (ronda 1)

- Tarea: TASK-071b — ensayo cronometrado de la guia y marketplace (parte b de TASK-071)
- Rama revisada: feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas
- Rama base: develop
- Commit revisado (HEAD): 0d0daca50913dadaf81490eebf06fafaa8fd9f38
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-071b (criterios de aceptacion y plan)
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
informe de esta ronda (informe-revision-1.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-071b/tarea.md
- tareas/03-en-revision/TASK-071b/planificacion/

## Commits a revisar (git log develop..HEAD)

````
0d0daca5 update(feature): develop -> feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas
d4cc40cf chore(TASK-071b): autorrevision
13542009 docs(TASK-071b): ensayo cronometrado de la guia, N6 y tabla sistema x canal
930df5ee chore(TASK-071b): tarea en curso
eb7ee55e merge(TASK-071b): develop en feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas para seguir con la parte
````

## Diff completo (git diff develop..HEAD)

````diff
(todo el diff quedo excluido: ver "Excluido del diff" mas abajo)
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-071b/tarea.md                                                     |  47 ----------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-071b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-071b/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-071b/tarea.md                                                      | 120 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 120 insertions(+), 47 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

