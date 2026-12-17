# Peticion de revision — TASK-209e (ronda 1)

- Tarea: TASK-209e — guias (parte e de TASK-209)
- Rama revisada: feature/task-209-revision-local-y-cierre-sin-puertas
- Rama base: develop
- Commit revisado (HEAD): accedff8166b359b26a93b7be82a5072d3e510d3
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-209e (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-209e/tarea.md
- tareas/03-en-revision/TASK-209e/planificacion/
- docs/guia.en.md
- docs/guia.md

## Commits a revisar (git log develop..HEAD)

````
accedff8 docs(TASK-209e): resultado y autorrevision
ccc2d786 test(TASK-209e): referencia exige el modo sin puertas en las guias
7d06118a docs(TASK-209e): guias explican el modo sin puertas y el cierre tras merge a mano
de4186ef chore(TASK-209e): tarea en curso
b00aa00a merge(TASK-209e): develop en feature/task-209-revision-local-y-cierre-sin-puertas para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/guia.en.md b/docs/guia.en.md
index 244eb5af..94cf9386 100644
--- a/docs/guia.en.md
+++ b/docs/guia.en.md
@@ -16,10 +16,9 @@ tc2 doctor
 tc2 identidad
 ```
 
-`doctor` says what is missing and how to fix it; if it fails, stop and fix it
-first. **You run** `identidad` **in your terminal** (not the agent, not a `!`
-line in Claude Code), with your token in `TC2_TOKEN_PERSONA`: it verifies your
-account (your name in the tasks) and caches it for 7 days. Without it, `plan` is refused with `identidad cache=falta`.
+`doctor` says what is missing and how to fix it; if it fails, stop and fix it first. **You run**
+`identidad` **in your terminal** (not the agent, not a `!` line in Claude Code), with your token in
+`TC2_TOKEN_PERSONA`: it verifies your account (your name in the tasks) and caches it for 7 days. Without it, `plan` is refused with `identidad cache=falta`.
 
 ## 2. Create the task
 
@@ -27,8 +26,7 @@ account (your name in the tasks) and caches it for 7 days. Without it, `plan` is
 tc2 new "Fix the broken README link" --objetivo "The license link points to LICENSE" --criterio "The link opens LICENSE"
 ```
 
-The output carries its id (`id=TASK-001`). In the next steps, replace
-`TASK-001` with the one `tc2 new` gave you.
+Its output carries the id (`id=TASK-001`): in the next steps, replace `TASK-001` with yours.
 
 ## 3. Design and approve the plan (gate 1)
 
@@ -36,9 +34,8 @@ The output carries its id (`id=TASK-001`). In the next steps, replace
 tc2 plan TASK-001
 ```
 
-`plan` leaves the requests for the agents in `tareas/TASK-001/planificacion/`.
-Ask Claude Code to handle them: it writes the plan (with its «Reutilización
-(Regla 4D)» section) and publishes it with
+`plan` leaves the requests for the agents in `tareas/TASK-001/planificacion/`. Ask Claude Code to
+handle them: it writes the plan (with its «Reutilización (Regla 4D)» section) and publishes it with
 `tc2 plan guardar TASK-001 plan-final.md <file>`. Read it. If it works for you,
 approve it yourself in your terminal, with `TC2_TOKEN_PERSONA` and your Git
 signing key (`gpg.format` and `user.signingkey`): the approval is a signed commit.
@@ -55,10 +52,9 @@ If not, ask for changes: `tc2 approve TASK-001 --pedir-cambios <file>`.
 tc2 start TASK-001
 ```
 
-`start` takes the task and opens its branch in its own folder,
-`.taskcodetwo/worktrees/TASK-001` (the output says so). Go into it: Claude
-Code implements the plan there and, from there, each change is saved with its
-message (outside that folder you would be on `develop`):
+`start` takes the task and opens its branch in its own folder, `.taskcodetwo/worktrees/TASK-001` (the
+output says so). Go into it: Claude Code implements the plan there and, from there, each change is
+saved with its message (outside that folder you would be on `develop`):
 
 ```text
 tc2 guardar "Fix the license link" README.md
@@ -73,24 +69,28 @@ tc2 review TASK-001
 ```
 
 `review` (with `tc2` on the PATH, also from the step 4 folder) pushes the branch and opens the PR/MR (`pr=N`),
-which starts the AI review in CI (check `revision-ia`). With the checks green, a
-person who is not the agent approves the PR/MR, without merging it. Write what was done and what
-was not in a `resultado.md` outside the repo (here, next to it) and publish it from the project
-root. Then close: you run `finish` in your terminal with `TC2_TOKEN_PERSONA`:
+which starts the AI review in CI (check `revision-ia`). With the checks green, a person who is not
+the agent approves the PR/MR, without merging it. Write what was done and what was not in a `resultado.md`
+outside the repo (here, next to it) and publish it from the project root. Then close: you run `finish` in your terminal with `TC2_TOKEN_PERSONA`:
 
 ```text
 tc2 resultado TASK-001 ../resultado.md
 tc2 finish TASK-001
 ```
 
-`finish` merges the PR/MR into `develop` and finishes the task (a manual merge leaves it unclosed). It needs the
+`finish` merges the PR/MR into `develop` and finishes the task. It needs the
 `revision-ia` report: without the workflow it stops with `regla-4d-sin-informe`,
 and rerunning `review` does not fix it: install it ([AI review](ci/revision-ia.md)). With the workflow, the check takes a few minutes: rerun `review` until it says `revision-ia=ok`.
+If you merge the PR/MR yourself, do it with a merge commit and then run `finish`: it checks it and
+closes the task (squash or rebase do not close; on GitLab with `modo_revision: ci` it is refused with `no-soportada`).
+
+Without gates (`modo_revision: local` in `.taskcode/config.yml`) there is no check or workflow: Claude
+Code reviews locally and saves the report with `tc2 review TASK-001 --informe <dir>`; you always merge
+the PR/MR yourself, with a merge commit, and then run `finish`.
 
 ## Shortcut: automatic mode
 
-With the TaskCode 2 plugin, `/auto TASK-001` chains steps 3 to 5 and stops
-only at the two gates; without the plugin, the commands above do the same.
+With the TaskCode 2 plugin, `/auto TASK-001` chains steps 3 to 5 and stops only at the two gates; without the plugin, the commands above do the same.
 
 ## If something fails
 
diff --git a/docs/guia.md b/docs/guia.md
index 3a17a25b..62ac7f34 100644
--- a/docs/guia.md
+++ b/docs/guia.md
@@ -16,10 +16,9 @@ tc2 doctor
 tc2 identidad
 ```
 
-`doctor` dice qué falta y cómo arreglarlo; si falla, para y arréglalo antes de
-seguir. `identidad` la lanzas **tú en tu terminal** (no el agente ni una línea
-`!` de Claude Code), con tu token en `TC2_TOKEN_PERSONA`: verifica tu cuenta (tu nombre en las
-tareas) y la guarda en caché 7 días. Sin ella, `plan` se rechaza con `identidad cache=falta`.
+`doctor` dice qué falta y cómo arreglarlo; si falla, para y arréglalo antes de seguir. `identidad`
+la lanzas **tú en tu terminal** (no el agente ni una línea `!` de Claude Code), con tu token en
+`TC2_TOKEN_PERSONA`: verifica tu cuenta (tu nombre en las tareas) y la guarda en caché 7 días. Sin ella, `plan` se rechaza con `identidad cache=falta`.
 
 ## 2. Da de alta la tarea
 
@@ -27,8 +26,7 @@ tareas) y la guarda en caché 7 días. Sin ella, `plan` se rechaza con `identida
 tc2 new "Corregir el enlace roto del README" --objetivo "Que el enlace de la licencia lleve a LICENSE" --criterio "El enlace abre LICENSE"
 ```
 
-La salida trae su id (`id=TASK-001`). En los pasos siguientes, cambia
-`TASK-001` por el que te dio `tc2 new`.
+Su salida trae el id (`id=TASK-001`): en los pasos siguientes, cambia `TASK-001` por el tuyo.
 
 ## 3. Diseña y aprueba el plan (puerta 1)
 
@@ -36,9 +34,8 @@ La salida trae su id (`id=TASK-001`). En los pasos siguientes, cambia
 tc2 plan TASK-001
 ```
 
-`plan` deja las peticiones para los agentes en `tareas/TASK-001/planificacion/`.
-Pide a Claude Code que las atienda: redacta el plan (con su sección
-«Reutilización (Regla 4D)») y lo publica con
+`plan` deja las peticiones para los agentes en `tareas/TASK-001/planificacion/`. Pide a Claude Code
+que las atienda: redacta el plan (con su sección «Reutilización (Regla 4D)») y lo publica con
 `tc2 plan guardar TASK-001 plan-final.md <fichero>`. Léelo. Si te vale,
 apruébalo tú en tu terminal, con `TC2_TOKEN_PERSONA` y tu clave de firma en
 Git (`gpg.format` y `user.signingkey`): la aprobación es un commit firmado.
@@ -55,10 +52,9 @@ Si no, pide cambios: `tc2 approve TASK-001 --pedir-cambios <fichero>`.
 tc2 start TASK-001
 ```
 
-`start` toma la tarea y abre su rama en una carpeta propia,
-`.taskcodetwo/worktrees/TASK-001` (la salida la dice). Entra en ella: ahí
-implementa Claude Code el plan y, desde ahí, cada cambio se guarda con su
-mensaje (fuera de esa carpeta irías a `develop`):
+`start` toma la tarea y abre su rama en una carpeta propia, `.taskcodetwo/worktrees/TASK-001` (la
+salida la dice). Entra en ella: ahí implementa Claude Code el plan y, desde ahí, cada cambio se guarda
+con su mensaje (fuera de esa carpeta irías a `develop`):
 
 ```text
 tc2 guardar "Corrige el enlace de la licencia" README.md
@@ -73,24 +69,28 @@ tc2 review TASK-001
 ```
 
 `review` (con `tc2` en el PATH, también desde la carpeta del paso 4) sube la rama y abre el PR/MR (`pr=N`),
-que lanza en la CI la revisión IA (check `revision-ia`). Con los checks en
-verde, una persona que no sea el agente aprueba el PR/MR, sin mergearlo. Escribe qué se hizo y
-qué no en un `resultado.md` fuera del repo (aquí, junto a él) y publícalo desde la raíz del
-proyecto. Entonces cierra: `finish` lo lanzas tú en tu terminal con `TC2_TOKEN_PERSONA`:
+que lanza en la CI la revisión IA (check `revision-ia`). Con los checks en verde, una persona que no
+sea el agente aprueba el PR/MR, sin mergearlo. Escribe qué se hizo y qué no en un `resultado.md` fuera del
+repo (aquí, junto a él) y publícalo desde la raíz del proyecto. Entonces cierra: `finish` lo lanzas tú en tu terminal con `TC2_TOKEN_PERSONA`:
 
 ```text
 tc2 resultado TASK-001 ../resultado.md
 tc2 finish TASK-001
 ```
 
-`finish` mergea el PR/MR en `develop` y deja la tarea terminada (un merge a mano lo deja sin cerrar). Exige el informe de
+`finish` mergea el PR/MR en `develop` y deja la tarea terminada. Exige el informe de
 `revision-ia`: sin el workflow para con `regla-4d-sin-informe`, y relanzar
 `review` no lo arregla: instala el workflow ([revisión IA](ci/revision-ia.md)). Con el workflow, el check tarda unos minutos: relanza `review` hasta que diga `revision-ia=ok`.
+Si mergeas tú el PR/MR, hazlo con merge commit y lanza después `finish`: lo comprueba y cierra la
+tarea (squash o rebase no cierran; en GitLab con `modo_revision: ci` se rechaza con `no-soportada`).
+
+Sin puertas (`modo_revision: local` en `.taskcode/config.yml`) no hay check ni workflow: Claude Code
+revisa en local y guarda el informe con `tc2 review TASK-001 --informe <dir>`; el PR/MR lo mergeas
+siempre tú, con merge commit, y después lanzas `finish`.
 
 ## Atajo: el modo automático
 
-Con el plugin de TaskCode 2, `/auto TASK-001` encadena los pasos 3 a 5 y para
-solo en las dos puertas; sin el plugin, las órdenes de arriba hacen lo mismo.
+Con el plugin de TaskCode 2, `/auto TASK-001` encadena los pasos 3 a 5 y para solo en las dos puertas; sin el plugin, las órdenes de arriba hacen lo mismo.
 
 ## Si algo falla
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-209e/tarea.md                                                                        | 45 ---------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-209e/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209e/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209e/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209e/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209e/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209e/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209e/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209e/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-209e/tarea.md                                                                         | 66 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 66 insertions(+), 45 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

