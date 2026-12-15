# Peticion de revision — TASK-195b (ronda 1)

- Tarea: TASK-195b — ensayo hasta finish (parte b de TASK-195)
- Rama revisada: fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per
- Rama base: develop
- Commit revisado (HEAD): 6761b1f0f838d868be74135436ca8362a4c0fdbc
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-195b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-195b/tarea.md
- tareas/03-en-revision/TASK-195b/planificacion/
- crates/tc2/tests/referencia.rs

## Commits a revisar (git log develop..HEAD)

````
6761b1f0 update(fix): develop -> fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per
28c284bb chore(TASK-195b): resultado del ensayo y autorrevision
14288be6 chore(TASK-195b): registro del ensayo
36d0c818 fix(TASK-195b): la guia dice que finish es de la persona y cuanto esperar a revision-ia
883e90f5 chore(TASK-195b): tarea en curso
c763f373 merge(TASK-195b): develop en fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
(solo cambian tests: ver "Tests del diff" mas abajo)
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-195b/tarea.md                                                     | 45 ---------------------------------------------
 tareas/02-en-curso/TASK-195b/evidencia/registro-ensayo.md                                  | 84 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{01-en-diseno => 02-en-curso}/TASK-195b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-195b/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-195b/tarea.md                                                      | 74 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 5 files changed, 158 insertions(+), 45 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/referencia.rs"
````

````
crates/tc2/tests/referencia.rs | 13 ++++++++++++-
 1 file changed, 12 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

