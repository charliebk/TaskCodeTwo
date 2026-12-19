# Peticion de revision — TASK-062b (ronda 1)

- Tarea: TASK-062b — guía de una página y ensayo cronometrado (parte b de TASK-062)
- Rama revisada: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
- Rama base: develop
- Commit revisado (HEAD): ef790d51706d13a056550d3f5aa587cd175a1b9f
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-062b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-062b/tarea.md
- tareas/03-en-revision/TASK-062b/planificacion/
- README.md
- docs/guia.en.md
- docs/guia.md
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
ef790d51 chore(TASK-062b): autorrevision y resultado del ensayo
a497096c feat(TASK-062b): guia de una pagina en es y en, enlazada y comprobada
493aaf92 chore(TASK-062b): tarea en curso
8a99f97d merge(TASK-062b): develop en feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/README.md b/README.md
index f5900b9d..758b2ac3 100644
--- a/README.md
+++ b/README.md
@@ -12,6 +12,9 @@ como plugin del marketplace de Claude Code.
 
 ## Documentos
 
+- [Guía de una página](docs/guia.md) ([English](docs/guia.en.md)): tu primera
+  tarea con `tc2`; todas las órdenes en la [referencia](docs/referencia.md)
+  ([English](docs/referencia.en.md)).
 - [Plan](docs/plan/PLAN-TASKCODE-2.md): requisitos rectores, principios,
   fases y tareas.
 - [Ampliación del 2026-11-14](docs/plan/AMPLIACION-2026-11-14.md): skills,
diff --git a/docs/guia.en.md b/docs/guia.en.md
new file mode 100644
index 00000000..1ca252f8
--- /dev/null
+++ b/docs/guia.en.md
@@ -0,0 +1,96 @@
+# One-page guide: your first task with tc2
+
+`tc2` handles every change as a task: it is designed, approved, implemented on
+its branch, reviewed by an independent agent and merged through a PR/MR. You
+decide at two gates; `tc2` and Claude Code do the rest.
+
+This guide is for someone joining a repo that is **already set up** (`tc2 init`
+done and the agent identity configured). If the repo is new, that comes first
+and does not fit here. All commands: [reference](referencia.en.md) or `tc2 ayuda`.
+
+## 1. Check that you are ready
+
+```text
+tc2 doctor
+tc2 identidad
+```
+
+`doctor` says what is missing on the machine or in the repo and how to fix it.
+`identidad` says which GitHub or GitLab account you work with: it is your name
+in the tasks.
+
+## 2. Create the task
+
+```text
+tc2 new "Fix the broken README link" --objetivo "The license link points to LICENSE" --criterio "The link opens LICENSE"
+```
+
+The output carries its id (`id=TASK-001`). In the next steps, replace
+`TASK-001` with the one `tc2 new` gave you.
+
+## 3. Design and approve the plan (gate 1)
+
+```text
+tc2 plan TASK-001
+```
+
+`plan` opens the design phase and leaves the requests for the agents in the
+task folder, `tareas/TASK-001/planificacion/`. Ask Claude Code to handle
+them: it writes the plan and publishes it with
+`tc2 plan guardar TASK-001 plan-final.md <file>`. Read it. If it works for you:
+
+```text
+tc2 approve TASK-001
+```
+
+If not, ask for changes: `tc2 approve TASK-001 --pedir-cambios <file>`.
+
+## 4. Implement on its branch
+
+```text
+tc2 start TASK-001
+```
+
+`start` takes the task and opens its branch. Claude Code implements the plan;
+each change is saved with its message:
+
+```text
+tc2 guardar "Fix the license link" README.md
+```
+
+You do not need to type `git`: `tc2` makes the commits, branches and pushes.
+
+## 5. Review and close (gate 2)
+
+```text
+tc2 review TASK-001
+```
+
+`review` pushes the branch, opens the PR/MR and asks for the peer review of an
+independent agent. When the checks are green, a team member who is not the
+agent approves the PR/MR on the platform. Then:
+
+```text
+tc2 finish TASK-001
+```
+
+`finish` merges it into `develop` and marks the task as finished. Done.
+
+## Shortcut: automatic mode
+
+With the TaskCode 2 plugin in Claude Code, `/auto TASK-001` chains steps 3
+to 5 and stops only at the two gates. Without the plugin, the commands above
+do the same.
+
+## If something fails
+
+```text
+tc2 status
+tc2 ayuda review
+```
+
+`status` summarizes the state of the project; `tc2 ayuda <command>` gives its
+usage. Every error says what to do to fix it.
+
+> Coexistence: `taskctl` is TaskCode 0.16, the previous version. In a repo with
+> `tc2`, do not use it for the tasks: the commands in this guide are the `tc2` ones.
diff --git a/docs/guia.md b/docs/guia.md
new file mode 100644
index 00000000..ee62b814
--- /dev/null
+++ b/docs/guia.md
@@ -0,0 +1,96 @@
+# Guía de una página: tu primera tarea con tc2
+
+`tc2` lleva cada cambio como una tarea: se diseña, se aprueba, se implementa en
+su rama, la revisa un agente independiente y se integra por PR/MR. Tú decides en
+dos puertas; el resto lo hacen `tc2` y Claude Code.
+
+Esta guía es para quien entra en un repo **ya preparado** (con `tc2 init` hecho
+y la identidad del agente configurada). Si el repo es nuevo, eso va antes y no
+cabe aquí. Todas las órdenes: [referencia](referencia.md) o `tc2 ayuda`.
+
+## 1. Comprueba que estás listo
+
+```text
+tc2 doctor
+tc2 identidad
+```
+
+`doctor` dice qué falta en la máquina o en el repo y cómo arreglarlo.
+`identidad` dice con qué cuenta de GitHub o GitLab trabajas: es tu nombre en
+las tareas.
+
+## 2. Da de alta la tarea
+
+```text
+tc2 new "Corregir el enlace roto del README" --objetivo "Que el enlace de la licencia lleve a LICENSE" --criterio "El enlace abre LICENSE"
+```
+
+La salida trae su id (`id=TASK-001`). En los pasos siguientes, cambia
+`TASK-001` por el que te dio `tc2 new`.
+
+## 3. Diseña y aprueba el plan (puerta 1)
+
+```text
+tc2 plan TASK-001
+```
+
+`plan` abre la fase de diseño y deja las peticiones para los agentes en la
+carpeta de la tarea, `tareas/TASK-001/planificacion/`. Pide a Claude Code que
+las atienda: redacta el plan y lo publica con
+`tc2 plan guardar TASK-001 plan-final.md <fichero>`. Léelo. Si te vale:
+
+```text
+tc2 approve TASK-001
+```
+
+Si no, pide cambios: `tc2 approve TASK-001 --pedir-cambios <fichero>`.
+
+## 4. Implementa en su rama
+
+```text
+tc2 start TASK-001
+```
+
+`start` toma la tarea y abre su rama. Claude Code implementa el plan; cada
+cambio se guarda con su mensaje:
+
+```text
+tc2 guardar "Corrige el enlace de la licencia" README.md
+```
+
+No hace falta escribir `git`: `tc2` hace los commits, las ramas y los push.
+
+## 5. Revisión y cierre (puerta 2)
+
+```text
+tc2 review TASK-001
+```
+
+`review` sube la rama, abre el PR/MR y pide la revisión por pares de un agente
+independiente. Cuando los checks estén en verde, una persona del equipo que no
+sea el agente aprueba el PR/MR en la plataforma. Entonces:
+
+```text
+tc2 finish TASK-001
+```
+
+`finish` lo integra en `develop` y deja la tarea terminada. Listo.
+
+## Atajo: el modo automático
+
+Con el plugin de TaskCode 2 en Claude Code, `/auto TASK-001` encadena los
+pasos 3 a 5 y para solo en las dos puertas. Sin el plugin, las órdenes de
+arriba hacen lo mismo.
+
+## Si algo falla
+
+```text
+tc2 status
+tc2 ayuda review
+```
+
+`status` resume el estado del proyecto; `tc2 ayuda <orden>` da su uso. Cada
+error dice qué hacer para arreglarlo.
+
+> Convivencia: `taskctl` es TaskCode 0.16, la versión anterior. En un repo con
+> `tc2` no lo uses para las tareas: las órdenes de esta guía son las de `tc2`.
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index e45bee48..7eb8ef04 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -2,7 +2,7 @@
 
 <!-- Generated from the tc2 catalog (tc2::referencia): do not edit it by hand. Regenerate it with TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia. -->
 
-All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same.
+All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To get started, the [one-page guide](guia.en.md).
 
 | Command | What it does |
 |---|---|
diff --git a/docs/referencia.md b/docs/referencia.md
index 1dc73fec..441ff0bd 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -2,7 +2,7 @@
 
 <!-- Generado desde el catalogo de tc2 (tc2::referencia): no lo edites a mano. Regeneralo con TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia. -->
 
-Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo.
+Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para empezar, la [guia de una pagina](guia.md).
 
 | Orden | Que hace |
 |---|---|
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-062b/tarea.md                                                     | 47 -----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-062b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062b/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-062b/tarea.md                                                      | 59 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 59 insertions(+), 47 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

