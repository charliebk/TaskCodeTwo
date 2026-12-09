# Peticion de revision — TASK-184 (ronda 1)

- Tarea: TASK-184 — tc2 resultado: escribir el Resultado de una tarea en la rama de estado
- Rama revisada: feature/task-184-tc2-resultado-escribir-el-resultado-de-u
- Rama base: develop
- Commit revisado (HEAD): d6cc83534abb9ad26a672255d065bf69d00e07fc
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-184 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-184/tarea.md
- tareas/03-en-revision/TASK-184/planificacion/
- docs/guia.en.md
- docs/guia.md
- docs/referencia.en.md
- docs/referencia.md
- plugin/skills/auto/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
d6cc8353 chore(TASK-184): autorrevision
739bec1a fix(TASK-184): tests sin unwrap
f1725eed feat(TASK-184): tc2 resultado escribe el Resultado en la rama de estado
7d34e8df chore(TASK-184): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 13; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/guia.en.md b/docs/guia.en.md
index 763b7d51..f9b3e4bb 100644
--- a/docs/guia.en.md
+++ b/docs/guia.en.md
@@ -60,7 +60,7 @@ message (outside that folder you would be on `develop`):
 tc2 guardar "Fix the license link" README.md
 ```
 
-Except the `## Resultado` of step 5, `tc2` makes the commits, branches and pushes.
+`tc2` makes the commits, branches and pushes.
 
 ## 5. Review and close (gate 2)
 
@@ -70,12 +70,12 @@ tc2 review TASK-001
 
 `review` pushes the branch and opens the PR/MR, which starts in CI the peer
 review of an independent agent. With the checks green, a person who is not the
-agent approves the PR/MR. Before closing, from the project root (not the task
-folder), write in `## Resultado` of `tareas/TASK-001/tarea.md` what was done and
-what was not; push it to the state branch: `git -C tareas commit -am Resultado;
-git -C tareas push origin HEAD`.
+agent approves the PR/MR. Before closing, write in a file `resultado.md` what
+was done and what was not, and publish it as the task's `## Resultado` from the
+project root (not the task folder). Then close:
 
 ```text
+tc2 resultado TASK-001 resultado.md
 tc2 finish TASK-001
 ```
 
diff --git a/docs/guia.md b/docs/guia.md
index 545f807c..9b64453e 100644
--- a/docs/guia.md
+++ b/docs/guia.md
@@ -60,7 +60,7 @@ mensaje (fuera de esa carpeta irías a `develop`):
 tc2 guardar "Corrige el enlace de la licencia" README.md
 ```
 
-Salvo el `## Resultado` del paso 5, `tc2` hace los commits, las ramas y los push.
+`tc2` hace los commits, las ramas y los push.
 
 ## 5. Revisión y cierre (puerta 2)
 
@@ -70,12 +70,12 @@ tc2 review TASK-001
 
 `review` sube la rama y abre el PR/MR, que lanza en la CI la revisión por pares
 de un agente independiente. Con los checks en verde, una persona que no sea el
-agente aprueba el PR/MR. Antes de cerrar, vuelve a la raíz del proyecto (no a
-la carpeta de la tarea), escribe en `## Resultado` de `tareas/TASK-001/tarea.md`
-qué se hizo y qué no, y súbelo a la rama de estado: `git -C tareas commit -am
-Resultado; git -C tareas push origin HEAD`. Entonces:
+agente aprueba el PR/MR. Antes de cerrar, escribe en un fichero
+`resultado.md` qué se hizo y qué no, y publícalo como `## Resultado` de la tarea
+desde la raíz del proyecto (no desde la carpeta de la tarea). Entonces, cierra:
 
 ```text
+tc2 resultado TASK-001 resultado.md
 tc2 finish TASK-001
 ```
 
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index 47499c76..a45bbb7b 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -35,6 +35,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 | [`reanudar`](#reanudar) | Resumes a paused task. |
 | [`reasignar`](#reasignar) | Hands a task over to another person. |
 | [`release`](#release) | Publishes a version: opens and merges the develop to main PR with its notes. |
+| [`resultado`](#resultado) | Writes the ## Resultado of a task under review with the text of a file. |
 | [`review`](#review) | Pushes the task branch and opens its PR for review. |
 | [`revisoras`](#revisoras) | Picks the reviewers that apply to the changed paths. |
 | [`roadmap`](#roadmap) | Shows the order of the tasks by dependencies, for the whole team. |
@@ -276,6 +277,14 @@ Publishes a version: opens and merges the develop to main PR with its notes.
 tc2 release [--json] vX.Y.Z
 ```
 
+## resultado
+
+Writes the ## Resultado of a task under review with the text of a file.
+
+```text
+tc2 resultado [--json] TASK-NNN <file>
+```
+
 ## review
 
 Pushes the task branch and opens its PR for review.
diff --git a/docs/referencia.md b/docs/referencia.md
index d1dc4ae6..ee3671d4 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -35,6 +35,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 | [`reanudar`](#reanudar) | Retoma una tarea pausada. |
 | [`reasignar`](#reasignar) | Pasa una tarea a otra persona. |
 | [`release`](#release) | Publica una version: abre y mergea el PR de develop a main con sus notas. |
+| [`resultado`](#resultado) | Escribe el ## Resultado de una tarea en revision con el texto de un fichero. |
 | [`review`](#review) | Empuja la rama de la tarea y abre su PR para la revision. |
 | [`revisoras`](#revisoras) | Elige las revisoras que tocan segun las rutas cambiadas. |
 | [`roadmap`](#roadmap) | Muestra el orden de las tareas por dependencias, para todo el equipo. |
@@ -276,6 +277,14 @@ Publica una version: abre y mergea el PR de develop a main con sus notas.
 tc2 release [--json] vX.Y.Z
 ```
 
+## resultado
+
+Escribe el ## Resultado de una tarea en revision con el texto de un fichero.
+
+```text
+tc2 resultado [--json] TASK-NNN <fichero>
+```
+
 ## review
 
 Empuja la rama de la tarea y abre su PR para la revision.
diff --git a/plugin/skills/auto/SKILL.md b/plugin/skills/auto/SKILL.md
index c2c38e3e..ceaebc0a 100644
--- a/plugin/skills/auto/SKILL.md
+++ b/plugin/skills/auto/SKILL.md
@@ -56,7 +56,7 @@ Para una secuencia de tareas sin preguntas (`/auto lote TASK-a..TASK-b
   unico PR (`pr`) contra `develop` espera a la persona.
 - Cuando la persona lo mergea, una llamada mas cierra las tareas del lote
   (`etapa=fin` con `cerradas=`), como `finish`: cada una tiene que tener
-  rellena su `## Resultado`. Las que no puede cerrar salen en
+  rellena su `## Resultado` (`tc2 resultado TASK-NNN <fichero>`). Las que no puede cerrar salen en
   `sin-cerrar=<id>:<motivo>`; dile a la persona el motivo y, cuando lo
   arregle, repite la llamada. Si ninguna se pudo cerrar, la linea es
   `rechazada motivo=sin-cerrar`; si ya estaban todas cerradas,
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-184/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-184/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-184/tarea.md                                          | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `tarea` (crates/tc2/src/ciclo/operacion.rs:123) ~ `tarea` (crates/tc2/src/lote/mod.rs:883), `tarea` (crates/tc2/src/lote/planificar.rs:143), `tarea` (crates/tc2/src/metricas/acierto.rs:389) y 9 mas
- `nueva` (crates/tc2/src/ciclo/resultado.rs:37) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 65 mas
- `normalizar` (crates/tc2/src/ciclo/resultado.rs:47) ~ `normalizar` (crates/tc2/src/confianza/cierre.rs:129), `normalizar` (crates/tc2/src/git/mod.rs:251), `normalizar` (crates/tc2/src/regla4d/duplicacion.rs:65) y 3 mas
- `nombre` (crates/tc2/src/ciclo/resultado.rs:59) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 55 mas
- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225), `anotacion` (crates/tc2/src/ciclo/liberar.rs:302) y 35 mas
- `exige_red` (crates/tc2/src/ciclo/resultado.rs:73) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/liberar.rs:229), `exige_red` (crates/tc2/src/ciclo/liberar.rs:312) y 33 mas
- `aplicar` (crates/tc2/src/ciclo/resultado.rs:79) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234) y 38 mas
- `poner` (crates/tc2/src/ciclo/resultado.rs:128) ~ `Poner` (crates/tc2/tests/comun/ops.rs:169), `poner` (crates/tc2/tests/comun/remoto.rs:128)
- `motivo` (crates/tc2/src/ciclo/resultado.rs:132) ~ `Motivo` (crates/tc2/src/config/mod.rs:360), `motivo` (crates/tc2/src/desinstalar/texto.rs:40), `Motivo` (crates/tc2/src/doctor/capacidades.rs:129) y 13 mas
- `grande` (crates/tc2/src/plan/mod.rs:150) ~ `grande` (crates/tc2/src/importar/fichero.rs:179)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:155): 93 %
- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:507): 93 %
- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/toma/operacion.rs:140): 93 %
- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:361): 92 %

