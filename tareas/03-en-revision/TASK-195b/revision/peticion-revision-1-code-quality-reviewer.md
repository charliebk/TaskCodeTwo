# Peticion de revision — TASK-195b (ronda 1)

- Tarea: TASK-195b — ensayo hasta finish (parte b de TASK-195)
- Rama revisada: fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per
- Rama base: develop
- Commit revisado (HEAD): 6761b1f0f838d868be74135436ca8362a4c0fdbc
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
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
informe de esta ronda (informe-revision-1-code-quality-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-195b/tarea.md
- tareas/03-en-revision/TASK-195b/planificacion/
- docs/guia.en.md
- docs/guia.md

## Commits a revisar (git log develop..HEAD)

````
6761b1f0 update(fix): develop -> fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per
28c284bb chore(TASK-195b): resultado del ensayo y autorrevision
14288be6 chore(TASK-195b): registro del ensayo
36d0c818 fix(TASK-195b): la guia dice que finish es de la persona y cuanto esperar a revision-ia
883e90f5 chore(TASK-195b): tarea en curso
c763f373 merge(TASK-195b): develop en fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/guia.en.md b/docs/guia.en.md
index 73a2d56d..244eb5af 100644
--- a/docs/guia.en.md
+++ b/docs/guia.en.md
@@ -74,18 +74,18 @@ tc2 review TASK-001
 
 `review` (with `tc2` on the PATH, also from the step 4 folder) pushes the branch and opens the PR/MR (`pr=N`),
 which starts the AI review in CI (check `revision-ia`). With the checks green, a
-person who is not the agent approves the PR/MR. Write what was done and what
+person who is not the agent approves the PR/MR, without merging it. Write what was done and what
 was not in a `resultado.md` outside the repo (here, next to it) and publish it from the project
-root. Then close:
+root. Then close: you run `finish` in your terminal with `TC2_TOKEN_PERSONA`:
 
 ```text
 tc2 resultado TASK-001 ../resultado.md
 tc2 finish TASK-001
 ```
 
-`finish` merges it into `develop` and finishes the task. It needs the
+`finish` merges the PR/MR into `develop` and finishes the task (a manual merge leaves it unclosed). It needs the
 `revision-ia` report: without the workflow it stops with `regla-4d-sin-informe`,
-and rerunning `review` does not fix it: install it ([AI review](ci/revision-ia.md)); with the workflow and the check not yet finished, wait and rerun `review`.
+and rerunning `review` does not fix it: install it ([AI review](ci/revision-ia.md)). With the workflow, the check takes a few minutes: rerun `review` until it says `revision-ia=ok`.
 
 ## Shortcut: automatic mode
 
diff --git a/docs/guia.md b/docs/guia.md
index 98e288bb..3a17a25b 100644
--- a/docs/guia.md
+++ b/docs/guia.md
@@ -74,18 +74,18 @@ tc2 review TASK-001
 
 `review` (con `tc2` en el PATH, también desde la carpeta del paso 4) sube la rama y abre el PR/MR (`pr=N`),
 que lanza en la CI la revisión IA (check `revision-ia`). Con los checks en
-verde, una persona que no sea el agente aprueba el PR/MR. Escribe qué se hizo y
+verde, una persona que no sea el agente aprueba el PR/MR, sin mergearlo. Escribe qué se hizo y
 qué no en un `resultado.md` fuera del repo (aquí, junto a él) y publícalo desde la raíz del
-proyecto. Entonces, cierra:
+proyecto. Entonces cierra: `finish` lo lanzas tú en tu terminal con `TC2_TOKEN_PERSONA`:
 
 ```text
 tc2 resultado TASK-001 ../resultado.md
 tc2 finish TASK-001
 ```
 
-`finish` lo integra en `develop` y deja la tarea terminada. Exige el informe de
+`finish` mergea el PR/MR en `develop` y deja la tarea terminada (un merge a mano lo deja sin cerrar). Exige el informe de
 `revision-ia`: sin el workflow para con `regla-4d-sin-informe`, y relanzar
-`review` no lo arregla: instala el workflow ([revisión IA](ci/revision-ia.md)); con el workflow y el check sin terminar, espera y relanza `review`.
+`review` no lo arregla: instala el workflow ([revisión IA](ci/revision-ia.md)). Con el workflow, el check tarda unos minutos: relanza `review` hasta que diga `revision-ia=ok`.
 
 ## Atajo: el modo automático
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
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

