# Peticion de revision — TASK-062b (ronda 2)

- Tarea: TASK-062b — guía de una página y ensayo cronometrado (parte b de TASK-062)
- Rama revisada: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
- Rama base: develop
- Commit revisado (HEAD): ce2d067227ef231134e04b178893e89d346b8b05
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-062b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ef790d51706d13a056550d3f5aa587cd175a1b9f (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-062b/tarea.md
- tareas/03-en-revision/TASK-062b/planificacion/
- crates/tc2/tests/referencia.rs
- docs/guia.en.md
- docs/guia.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 4) | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 5) | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log ef790d51706d13a056550d3f5aa587cd175a1b9f..HEAD)

````
ce2d0672 chore(TASK-062b): estado de hallazgos de la ronda 1 y criterio derivado a TASK-071
92c71f52 fix(TASK-062b): ronda 1, worktree y Resultado en la guia, huecos del test
e527712f chore(TASK-062b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff ef790d51706d13a056550d3f5aa587cd175a1b9f..HEAD)

````diff
diff --git a/docs/guia.en.md b/docs/guia.en.md
index 1ca252f8..4c121b38 100644
--- a/docs/guia.en.md
+++ b/docs/guia.en.md
@@ -51,8 +51,10 @@ If not, ask for changes: `tc2 approve TASK-001 --pedir-cambios <file>`.
 tc2 start TASK-001
 ```
 
-`start` takes the task and opens its branch. Claude Code implements the plan;
-each change is saved with its message:
+`start` takes the task and opens its branch in its own folder,
+`.taskcodetwo/worktrees/TASK-001` (the output says so). Go into it: Claude
+Code implements the plan there and, from there, each change is saved with its
+message (outside that folder you would be on `develop`):
 
 ```text
 tc2 guardar "Fix the license link" README.md
@@ -66,9 +68,11 @@ You do not need to type `git`: `tc2` makes the commits, branches and pushes.
 tc2 review TASK-001
 ```
 
-`review` pushes the branch, opens the PR/MR and asks for the peer review of an
-independent agent. When the checks are green, a team member who is not the
-agent approves the PR/MR on the platform. Then:
+`review` pushes the branch and opens the PR/MR, which starts in CI the peer
+review of an independent agent. When the checks are green, a team member who
+is not the agent approves the PR/MR on the platform. Before closing, write in
+`## Resultado` of the `tarea.md` (in `tareas/TASK-001/`) what was done and
+what was left undone. Then:
 
 ```text
 tc2 finish TASK-001
diff --git a/docs/guia.md b/docs/guia.md
index ee62b814..b403ac54 100644
--- a/docs/guia.md
+++ b/docs/guia.md
@@ -51,8 +51,10 @@ Si no, pide cambios: `tc2 approve TASK-001 --pedir-cambios <fichero>`.
 tc2 start TASK-001
 ```
 
-`start` toma la tarea y abre su rama. Claude Code implementa el plan; cada
-cambio se guarda con su mensaje:
+`start` toma la tarea y abre su rama en una carpeta propia,
+`.taskcodetwo/worktrees/TASK-001` (la salida la dice). Entra en ella: ahí
+implementa Claude Code el plan y, desde ahí, cada cambio se guarda con su
+mensaje (fuera de esa carpeta irías a `develop`):
 
 ```text
 tc2 guardar "Corrige el enlace de la licencia" README.md
@@ -66,9 +68,11 @@ No hace falta escribir `git`: `tc2` hace los commits, las ramas y los push.
 tc2 review TASK-001
 ```
 
-`review` sube la rama, abre el PR/MR y pide la revisión por pares de un agente
-independiente. Cuando los checks estén en verde, una persona del equipo que no
-sea el agente aprueba el PR/MR en la plataforma. Entonces:
+`review` sube la rama y abre el PR/MR, que lanza en la CI la revisión por pares
+de un agente independiente. Cuando los checks estén en verde, una persona del
+equipo que no sea el agente aprueba el PR/MR en la plataforma. Antes de cerrar,
+escribe en `## Resultado` del `tarea.md` (en `tareas/TASK-001/`) qué se hizo y
+qué quedó sin hacer. Entonces:
 
 ```text
 tc2 finish TASK-001
````

## Excluido del diff (9 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ef790d51706d13a056550d3f5aa587cd175a1b9f..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/00-planificadas/TASK-071/tarea.md                                                     |   1 +
 tareas/02-en-curso/TASK-062b/tarea.md                                                        |  59 ------------------
 tareas/{02-en-curso => 03-en-revision}/TASK-062b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062b/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-062b/revision/informe-revision-1-code-quality-reviewer.md         |  56 ++++++++++++++++++
 tareas/03-en-revision/TASK-062b/revision/informe-revision-1-rust-wasm-reviewer.md            |  50 ++++++++++++++++
 tareas/03-en-revision/TASK-062b/revision/peticion-revision-1-code-quality-reviewer.md        | 322 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 104 ++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/tarea.md                                                     |  71 ++++++++++++++++++++++
 9 files changed, 604 insertions(+), 59 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff ef790d51706d13a056550d3f5aa587cd175a1b9f..HEAD -- ":(literal)crates/tc2/tests/referencia.rs"
````

````
crates/tc2/tests/referencia.rs | 9 ++++++---
 1 file changed, 6 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

