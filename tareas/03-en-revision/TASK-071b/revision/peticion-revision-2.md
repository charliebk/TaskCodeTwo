# Peticion de revision — TASK-071b (ronda 2)

- Tarea: TASK-071b — ensayo cronometrado de la guia y marketplace (parte b de TASK-071)
- Rama revisada: feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas
- Rama base: develop
- Commit revisado (HEAD): bfff07af5e2a9ba35e2dba95ba2780eb4b0c027b
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-071b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 0d0daca50913dadaf81490eebf06fafaa8fd9f38 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (5 hallazgo(s)))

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
informe de esta ronda (informe-revision-2.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-071b/tarea.md
- tareas/03-en-revision/TASK-071b/planificacion/

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | tareas/03-en-revision/TASK-071b/tarea.md (## Resultado, tabla, fila Windows x64) | informe-revision-1.md |

## Commits a revisar (git log 0d0daca50913dadaf81490eebf06fafaa8fd9f38..HEAD)

````
bfff07af chore(TASK-071b): autorrevision ronda 2
a3ea5609 docs(TASK-071b): correcciones de la ronda 1 (tabla sin la maquina local, criterio 1 parcial, registro del ensayo)
ae531fa0 chore(TASK-071b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 0d0daca50913dadaf81490eebf06fafaa8fd9f38..HEAD)

````diff
(todo el diff quedo excluido: ver "Excluido del diff" mas abajo)
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 0d0daca50913dadaf81490eebf06fafaa8fd9f38..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-071b/aceptacion/esperas.txt                                       |  5 +++++
 tareas/03-en-revision/TASK-071b/aceptacion/registro-ensayo.md                                | 27 +++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-071b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{02-en-curso => 03-en-revision}/TASK-071b/planificacion/plan-final.md                 |  0
 tareas/03-en-revision/TASK-071b/revision/informe-revision-1.md                               | 28 ++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-071b/revision/peticion-revision-1.md                              | 75 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-071b/tarea.md                                    | 30 ++++++++++++++++++------------
 7 files changed, 153 insertions(+), 12 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

