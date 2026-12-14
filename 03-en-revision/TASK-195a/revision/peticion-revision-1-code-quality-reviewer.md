# Peticion de revision — TASK-195a (ronda 1)

- Tarea: TASK-195a — guia y test en el repo (parte a de TASK-195)
- Rama revisada: fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per
- Rama base: develop
- Commit revisado (HEAD): 013bf6263707395e0ea7115809feae0539c2a454
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-195a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-195a/tarea.md
- tareas/03-en-revision/TASK-195a/planificacion/
- docs/guia.en.md
- docs/guia.md

## Commits a revisar (git log develop..HEAD)

````
013bf626 chore(TASK-195a): criterios y autorrevision
989e3425 fix(TASK-195a): la guia dice lo que tc2 exige a la persona
79ea1f86 chore(TASK-195a): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/guia.en.md b/docs/guia.en.md
index fca62f01..f798c96a 100644
--- a/docs/guia.en.md
+++ b/docs/guia.en.md
@@ -4,9 +4,10 @@
 its branch, reviewed by an independent agent and merged through a PR/MR. You
 decide at two gates; `tc2` and Claude Code do the rest.
 
-This guide is for someone joining a repo that is **already set up** (`tc2 init`
-done and the agent identity configured). If the repo is new, that comes first
-and does not fit here. All commands: [reference](referencia.en.md) or `tc2 ayuda`.
+This guide is for someone joining a repo that is **already set up**: `tc2 init`
+done, the agent identity configured and the AI review workflow installed (`init`
+does not install it: [AI review](ci/revision-ia.md#lo-que-hay-que-crear-la-persona), in Spanish).
+All commands: [reference](referencia.en.md) or `tc2 ayuda`.
 
 ## 1. Check that you are ready
 
@@ -15,9 +16,10 @@ tc2 doctor
 tc2 identidad
 ```
 
-`doctor` says what is missing on the machine or in the repo and how to fix it.
-`identidad` says which GitHub or GitLab account you work with: it is your name
-in the tasks.
+`doctor` says what is missing and how to fix it; if it fails, stop and fix it
+first. **You run** `identidad` **in your terminal** (not the agent, not a `!`
+line in Claude Code), with your token in `TC2_TOKEN_PERSONA`: it verifies your
+account and caches it. Without it, `plan` is refused with `identidad cache=falta`.
 
 ## 2. Create the task
 
@@ -34,10 +36,12 @@ The output carries its id (`id=TASK-001`). In the next steps, replace
 tc2 plan TASK-001
 ```
 
-`plan` opens the design phase and leaves the requests for the agents in the
-task folder, `tareas/TASK-001/planificacion/`. Ask Claude Code to handle
-them: it writes the plan and publishes it with
-`tc2 plan guardar TASK-001 plan-final.md <file>`. Read it. If it works for you:
+`plan` leaves the requests for the agents in `tareas/TASK-001/planificacion/`.
+Ask Claude Code to handle them: it writes the plan (with its «Reutilización
+(Regla 4D)» section) and publishes it with
+`tc2 plan guardar TASK-001 plan-final.md <file>`. Read it. If it works for you,
+approve it yourself in your terminal, with `TC2_TOKEN_PERSONA` and your Git
+signing key (`gpg.format` and `user.signingkey`): the approval is a signed commit.
 
 ```text
 tc2 approve TASK-001
@@ -60,7 +64,7 @@ message (outside that folder you would be on `develop`):
 tc2 guardar "Fix the license link" README.md
 ```
 
-`tc2` makes the commits, branches and pushes.
+It takes several paths. `tc2` makes the commits, branches and pushes.
 
 ## 5. Review and close (gate 2)
 
@@ -68,33 +72,29 @@ tc2 guardar "Fix the license link" README.md
 tc2 review TASK-001
 ```
 
-`review` pushes the branch and opens the PR/MR, which starts in CI the peer
-review of an independent agent. With the checks green, a person who is not the
-agent approves the PR/MR. Before closing, write what was done and what was not
-in a `resultado.md` outside the repo (here, next to it) and publish it as the
-task's `## Resultado` from the project root (not the task folder). Then close:
+`review`, from the task folder, pushes the branch and opens the PR/MR (`pr=N`),
+which starts the AI review in CI (check `revision-ia`). With the checks green, a
+person who is not the agent approves the PR/MR. Write what was done and what
+was not in a `resultado.md` outside the repo and publish it from the project
+root. Then close:
 
 ```text
 tc2 resultado TASK-001 ../resultado.md
 tc2 finish TASK-001
 ```
 
-`finish` merges it into `develop` and marks the task as finished. Done.
+`finish` merges it into `develop` and finishes the task. It needs the
+`revision-ia` report: without the workflow it stops with `regla-4d-sin-informe`,
+and rerunning `review` does not fix it: install it ([AI review](ci/revision-ia.md)).
 
 ## Shortcut: automatic mode
 
-With the TaskCode 2 plugin in Claude Code, `/auto TASK-001` chains steps 3
-to 5 and stops only at the two gates. Without the plugin, the commands above
-do the same.
+With the TaskCode 2 plugin, `/auto TASK-001` chains steps 3 to 5 and stops
+only at the two gates.
 
 ## If something fails
 
-```text
-tc2 status
-tc2 ayuda review
-```
-
-`status` sums up the project, `tc2 ayuda <command>` its usage; errors say what to do.
+`tc2 status` sums up the project, `tc2 ayuda <command>` its usage; errors say what to do.
 
 > Coexistence: `taskctl` is TaskCode 0.16, the previous version. In a repo with
 > `tc2`, do not use it for the tasks: the commands in this guide are the `tc2` ones.
diff --git a/docs/guia.md b/docs/guia.md
index 49f05786..dd3aa8a5 100644
--- a/docs/guia.md
+++ b/docs/guia.md
@@ -4,9 +4,10 @@
 su rama, la revisa un agente independiente y se integra por PR/MR. Tú decides en
 dos puertas; el resto lo hacen `tc2` y Claude Code.
 
-Esta guía es para quien entra en un repo **ya preparado** (con `tc2 init` hecho
-y la identidad del agente configurada). Si el repo es nuevo, eso va antes y no
-cabe aquí. Todas las órdenes: [referencia](referencia.md) o `tc2 ayuda`.
+Esta guía es para quien entra en un repo **ya preparado**: `tc2 init` hecho, la
+identidad del agente configurada y el workflow de revisión IA instalado (`init`
+no lo instala: [revisión IA](ci/revision-ia.md#lo-que-hay-que-crear-la-persona)).
+Todas las órdenes: [referencia](referencia.md) o `tc2 ayuda`.
 
 ## 1. Comprueba que estás listo
 
@@ -15,9 +16,10 @@ tc2 doctor
 tc2 identidad
 ```
 
-`doctor` dice qué falta en la máquina o en el repo y cómo arreglarlo.
-`identidad` dice con qué cuenta de GitHub o GitLab trabajas: es tu nombre en
-las tareas.
+`doctor` dice qué falta y cómo arreglarlo; si falla, para y arréglalo antes de
+seguir. `identidad` la lanzas **tú en tu terminal** (no el agente ni una línea
+`!` de Claude Code), con tu token en `TC2_TOKEN_PERSONA`: verifica tu cuenta y la
+guarda en caché. Sin ella, `plan` se rechaza con `identidad cache=falta`.
 
 ## 2. Da de alta la tarea
 
@@ -34,10 +36,12 @@ La salida trae su id (`id=TASK-001`). En los pasos siguientes, cambia
 tc2 plan TASK-001
 ```
 
-`plan` abre la fase de diseño y deja las peticiones para los agentes en la
-carpeta de la tarea, `tareas/TASK-001/planificacion/`. Pide a Claude Code que
-las atienda: redacta el plan y lo publica con
-`tc2 plan guardar TASK-001 plan-final.md <fichero>`. Léelo. Si te vale:
+`plan` deja las peticiones para los agentes en `tareas/TASK-001/planificacion/`.
+Pide a Claude Code que las atienda: redacta el plan (con su sección
+«Reutilización (Regla 4D)») y lo publica con
+`tc2 plan guardar TASK-001 plan-final.md <fichero>`. Léelo. Si te vale,
+apruébalo tú en tu terminal, con `TC2_TOKEN_PERSONA` y tu clave de firma en
+Git (`gpg.format` y `user.signingkey`): la aprobación es un commit firmado.
 
 ```text
 tc2 approve TASK-001
@@ -60,7 +64,7 @@ mensaje (fuera de esa carpeta irías a `develop`):
 tc2 guardar "Corrige el enlace de la licencia" README.md
 ```
 
-`tc2` hace los commits, las ramas y los push.
+Admite varias rutas. `tc2` hace los commits, las ramas y los push.
 
 ## 5. Revisión y cierre (puerta 2)
 
@@ -68,33 +72,29 @@ tc2 guardar "Corrige el enlace de la licencia" README.md
 tc2 review TASK-001
 ```
 
-`review` sube la rama y abre el PR/MR, que lanza en la CI la revisión por pares
-de un agente independiente. Con los checks en verde, una persona que no sea el
-agente aprueba el PR/MR. Antes de cerrar, escribe qué se hizo y qué no en un
-`resultado.md` fuera del repo (aquí, junto a él) y publícalo como `## Resultado`
-desde la raíz del proyecto (no desde la carpeta de la tarea). Entonces, cierra:
+`review`, desde la carpeta de la tarea, sube la rama y abre el PR/MR (`pr=N`),
+que lanza en la CI la revisión IA (check `revision-ia`). Con los checks en
+verde, una persona que no sea el agente aprueba el PR/MR. Escribe qué se hizo y
+qué no en un `resultado.md` fuera del repo y publícalo desde la raíz del
+proyecto. Entonces, cierra:
 
 ```text
 tc2 resultado TASK-001 ../resultado.md
 tc2 finish TASK-001
 ```
 
-`finish` lo integra en `develop` y deja la tarea terminada. Listo.
+`finish` lo integra en `develop` y deja la tarea terminada. Exige el informe de
+`revision-ia`: sin el workflow para con `regla-4d-sin-informe`, y relanzar
+`review` no lo arregla: instala el workflow ([revisión IA](ci/revision-ia.md)).
 
 ## Atajo: el modo automático
 
-Con el plugin de TaskCode 2 en Claude Code, `/auto TASK-001` encadena los
-pasos 3 a 5 y para solo en las dos puertas. Sin el plugin, las órdenes de
-arriba hacen lo mismo.
+Con el plugin de TaskCode 2, `/auto TASK-001` encadena los pasos 3 a 5 y para
+solo en las dos puertas.
 
 ## Si algo falla
 
-```text
-tc2 status
-tc2 ayuda review
-```
-
-`status` resume el proyecto, `tc2 ayuda <orden>` da su uso y cada error, qué hacer.
+`tc2 status` resume el proyecto, `tc2 ayuda <orden>` da su uso y cada error, qué hacer.
 
 > Convivencia: `taskctl` es TaskCode 0.16, la versión anterior. En un repo con
 > `tc2` no lo uses para las tareas: las órdenes de esta guía son las de `tc2`.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-195a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-195a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-195a/tarea.md                                    | 15 +++++++++++----
 3 files changed, 11 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

