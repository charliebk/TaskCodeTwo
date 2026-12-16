# Peticion de revision — TASK-200b (ronda 1)

- Tarea: TASK-200b — revert, congelacion y publicacion (parte b de TASK-200)
- Rama revisada: feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y
- Rama base: develop
- Commit revisado (HEAD): ccb9bb0265e5846ea8b2f6ea46977d39832ffa91
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-200b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-200b/tarea.md
- tareas/03-en-revision/TASK-200b/planificacion/
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
ccb9bb02 chore(TASK-200b): resultado y autorrevision
2e554fda test(TASK-200b): deshacer-existente y conflicto no tocan nada
1f795ff2 feat(TASK-200b): actualizar --deshacer revierte, congela y publica
05511e7c refactor(TASK-200b): publicar_ramas con la orden a repetir y pr_pendiente
2e54abdd refactor(TASK-200b): extrae lleva_trailer, adelantar_estado y arbol_de_fusion
ac1f1fa5 chore(TASK-200b): tarea en curso
e00cdd73 merge(TASK-200b): develop en feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 10; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index f9595b24..231f0673 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -53,7 +53,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, applies that plan and publishes its branches to open the PR; with --cli, updates tc2 itself to the latest or to the given version.
 
 ```text
-tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, prepares its revert through another PR; for now it only checks that there is a finished migration and its merge, without touching anything) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
diff --git a/docs/referencia.md b/docs/referencia.md
index 79c55cb7..2ff216a0 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -53,7 +53,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, aplica ese plan y publica sus ramas para abrir el PR; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
 
 ```text
-tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, prepara su revert por otro PR; de momento solo comprueba que hay una migracion terminada y su merge, sin tocar nada) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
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
tareas/01-en-diseno/TASK-200b/tarea.md                                                     | 48 ------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-200b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-200b/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-200b/tarea.md                                                      | 75 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 75 insertions(+), 48 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Merge` (crates/tc2/src/migrar/deshacer.rs:48) ~ `Merge` (crates/tc2/src/git/notas.rs:79), `merge` (crates/tc2/src/lote/primer_padre.rs:136), `merges` (crates/tc2/tests/plataforma_e2e.rs:1150)
- `ejecutar` (crates/tc2/src/migrar/deshacer.rs:54) ~ `ejecutar` (crates/tc2/src/estado/transaccion.rs:242), `ejecutar` (crates/tc2/src/git/puerto.rs:444), `ejecutar` (crates/tc2/src/lib.rs:119) y 2 mas
- `leer` (crates/tc2/src/migrar/deshacer.rs:89) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 32 mas
- `adelantar_estado` (crates/tc2/src/migrar/historia.rs:354) ~ `adelantar_editada` (crates/tc2/src/roadmap/mod.rs:601)

