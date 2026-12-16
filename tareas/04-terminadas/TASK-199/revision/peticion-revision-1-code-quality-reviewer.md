# Peticion de revision — TASK-199 (ronda 1)

- Tarea: TASK-199 — tc2 actualizar: push en verde y esperando motivo=pr (parte b de TASK-064c)
- Rama revisada: feature/task-199-tc2-actualizar-push-en-verde-y-esperando
- Rama base: develop
- Commit revisado (HEAD): 147bfdc9e9fa2c2808e4db65f6350fed85bf1797
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-199 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-199/tarea.md
- tareas/03-en-revision/TASK-199/planificacion/
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
147bfdc9 chore(TASK-199): resultado y autorrevision
f9eaa59f feat(TASK-199): fuera sin-aplicar y el ensayo en docs y ayuda
17ed2260 feat(TASK-199): migracion terminada reintenta el push que falta
19fc9891 feat(TASK-199): verde publica las dos ramas y sale esperando motivo=pr
c22c522b test(TASK-199): remoto bare en repo_aplicable y criterio rojo sin publicar
0037098b chore(TASK-199): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index 0f849cbe..0a6df68c 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -6,7 +6,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 
 | Command | What it does |
 |---|---|
-| [`actualizar`](#actualizar) | With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, checks that the plan can be applied; with --cli, updates tc2 itself to the latest or to the given version. |
+| [`actualizar`](#actualizar) | With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, applies that plan and publishes its branches to open the PR; with --cli, updates tc2 itself to the latest or to the given version. |
 | [`actualizar-rama`](#actualizar-rama) | Brings the new changes of its base into the task branch. |
 | [`approve`](#approve) | Approves the plan of a task or asks for changes; also approves a milestone. |
 | [`auto`](#auto) | Takes a task through its whole cycle in automatic mode, stopping at the human gates. |
@@ -50,10 +50,10 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 
 ## actualizar
 
-With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, checks that the plan can be applied; with --cli, updates tc2 itself to the latest or to the given version.
+With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, applies that plan and publishes its branches to open the PR; with --cli, updates tc2 itself to the latest or to the given version.
 
 ```text
-tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (checks that the plan is still the one from --simular and that nothing blocks it; it does not apply it yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
diff --git a/docs/referencia.md b/docs/referencia.md
index 013a53ab..a850f257 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -6,7 +6,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 
 | Orden | Que hace |
 |---|---|
-| [`actualizar`](#actualizar) | Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, comprueba que ese plan se puede aplicar; con --cli, actualiza el propio tc2 a la ultima version o a la indicada. |
+| [`actualizar`](#actualizar) | Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, aplica ese plan y publica sus ramas para abrir el PR; con --cli, actualiza el propio tc2 a la ultima version o a la indicada. |
 | [`actualizar-rama`](#actualizar-rama) | Trae a la rama de la tarea lo nuevo de su base. |
 | [`approve`](#approve) | Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito. |
 | [`auto`](#auto) | Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas. |
@@ -50,10 +50,10 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 
 ## actualizar
 
-Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, comprueba que ese plan se puede aplicar; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
+Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, aplica ese plan y publica sus ramas para abrir el PR; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
 
 ```text
-tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (comprueba que el plan sigue siendo el de --simular y que nada lo bloquea; todavia no lo aplica) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-199/tarea.md                                                     | 45 ---------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-199/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-199/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-199/tarea.md                                                      | 72 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 72 insertions(+), 45 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `cierre` (crates/tc2/src/migrar/aplicar.rs:225) ~ `Cierre` (crates/tc2/src/confianza/cierre.rs:257), `Cierre` (crates/tc2/src/hallazgos/mod.rs:417), `cierre` (crates/tc2/src/migrar/formato2.rs:141) y 1 mas
- `ramas_de` (crates/tc2/src/migrar/aplicar.rs:252) ~ `rama_de` (crates/tc2/src/alta.rs:707), `rama_de` (crates/tc2/src/metricas/fuente.rs:138), `ramas_de` (crates/tc2/tests/init.rs:686)
- `publicar_ramas` (crates/tc2/src/migrar/aplicar.rs:279) ~ `publicar_rama` (crates/tc2/tests/agente_git/mod.rs:139)
- `parada` (crates/tc2/src/migrar/aplicar.rs:337) ~ `parada` (crates/tc2/src/lote/diario.rs:571)
- `con_bare` (crates/tc2/src/migrar/aplicar.rs:841) ~ `con_base` (crates/tc2/src/ciclo/operacion.rs:271)

