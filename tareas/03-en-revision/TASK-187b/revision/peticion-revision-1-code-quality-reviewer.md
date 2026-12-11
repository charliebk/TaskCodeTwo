# Peticion de revision — TASK-187b (ronda 1)

- Tarea: TASK-187b — `--plan` y rechazos sin escribir (55 min; criterios 1, 6 y 12) (parte b de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): 505cdc017203e5d78118c6b213527a1ec6d16695
- Fecha: 2026-12-11
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-187b/tarea.md
- tareas/03-en-revision/TASK-187b/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
505cdc01 chore(TASK-187b): autorrevision
62418349 feat(TASK-187b): tc2 actualizar --plan y rechazos sin escribir
b26f786b chore(TASK-187b): tarea en curso
ed7dff35 merge(TASK-187b): develop en feature/task-187-transaccion-vuelta-atras-y-reanudacion-d para seguir con la parte
````

## Diff de tu dominio (3 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index 1e3812ed..4ed8ab88 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -387,6 +387,15 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
      **5** hueco bloqueante (punto 8); **6** criterio de salida en rojo, con la
      vuelta atrás ya hecha. Encajan en el contrato de salida de F1-4 cuando
      F2 los fije.
+   - *Nota de TASK-187b (2026-12-11, decisión de Carlos en TASK-064b):* al
+     fijarlos, el contrato de F2-3 ya tenía el 4 y el 5 ocupados (`5` es
+     `agotada`), así que plan cambiado, precondición y hueco bloqueante salen
+     los tres **`rechazada` (3)** con su `motivo`: `plan-distinto`,
+     `precondicion` y `hueco-bloqueante`. La orden es `tc2 actualizar --plan
+     <hash>` (el hash que dio `--simular`, con el mismo `--inventario` y
+     `--config`); el hash no cuenta las acciones de estado real (rama de
+     estado y marcador), que cambian al aplicar. `--inventario` no es
+     obligatorio: sin él no se detecta ningún hueco bloqueante.
 
 2. **Qué migra** (con la tabla de campos de F1-9):
 
@@ -411,6 +420,19 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
 4. **Transacción y vuelta atrás** (TR1).
    - Precondiciones: ninguna tarea en diseño, en curso ni en revisión; árbol
      limpio; plan igual al simulado; ningún hueco bloqueante.
+   - *Nota de TASK-187b (2026-12-11, decisiones de Carlos en TASK-187):* la
+     precondición se amplía con un ID repetido en dos carpetas
+     (`id-repetido`), los ficheros ignorados o no versionados dentro de
+     `tareas/`, nombrados uno a uno (`ignorado`, `no-versionado`: la
+     migración solo mueve lo versionado), y HEAD desacoplado
+     (`head-desacoplado`: sin rama no hay vuelta atrás). Desde un worktree
+     enlazado sale `rechazada motivo=worktree-enlazado` antes de planificar.
+     El marcador es **rico**: versión, rama y SHA previos, si añadió
+     `/tareas/` a `.git/info/exclude`, y una segunda escritura con los SHA de
+     las ramas creadas, tras fijarlas; se escribe de forma atómica (temporal
+     y renombrado) con el cerrojo tomado. La vuelta atrás borra cada rama
+     solo si su punta sigue en el SHA del marcador (si no, rechaza sin
+     borrar), y para en el primer paso que falle conservando el marcador.
    - Todo en local: marcador `.git/taskcodetwo/actualizar/previo.json` con la
      rama y el SHA previos; ref de la rama de estado; rama
      `actualizar/formato-2` con un commit que quita `tareas/`, la ignora y
@@ -501,7 +523,8 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
      2.0 no reescribe código ajeno por heurística).
    Sin la capacidad, el parche **se queda como hueco**. Un hueco que lee la
    forma de carpetas de la 0.16 es **bloqueante**: `actualizar` se niega
-   (código 5) sin tocar nada, porque migrar dejaría ciego al proyecto
+   (código 5; *nota de TASK-187b:* `rechazada` (3) con
+   `motivo=hueco-bloqueante`, punto 1) sin tocar nada, porque migrar dejaría ciego al proyecto
    (OpenDockTrading: su lector pasa de 94 a 0 tareas). Lo propio se queda y
    pasa a los bloques de F1-11 (comando único con perfiles, F1-7).
 
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index 3ca8d84b..0f849cbe 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -6,7 +6,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 
 | Command | What it does |
 |---|---|
-| [`actualizar`](#actualizar) | With --simular, tells what would change when moving the project from 0.16 to 2.0; with --cli, updates tc2 itself to the latest or to the given version. |
+| [`actualizar`](#actualizar) | With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, checks that the plan can be applied; with --cli, updates tc2 itself to the latest or to the given version. |
 | [`actualizar-rama`](#actualizar-rama) | Brings the new changes of its base into the task branch. |
 | [`approve`](#approve) | Approves the plan of a task or asks for changes; also approves a milestone. |
 | [`auto`](#auto) | Takes a task through its whole cycle in automatic mode, stopping at the human gates. |
@@ -50,10 +50,10 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 
 ## actualizar
 
-With --simular, tells what would change when moving the project from 0.16 to 2.0; with --cli, updates tc2 itself to the latest or to the given version.
+With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, checks that the plan can be applied; with --cli, updates tc2 itself to the latest or to the given version.
 
 ```text
-tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (checks that the plan is still the one from --simular and that nothing blocks it; it does not apply it yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
diff --git a/docs/referencia.md b/docs/referencia.md
index 094659a7..013a53ab 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -6,7 +6,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 
 | Orden | Que hace |
 |---|---|
-| [`actualizar`](#actualizar) | Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --cli, actualiza el propio tc2 a la ultima version o a la indicada. |
+| [`actualizar`](#actualizar) | Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, comprueba que ese plan se puede aplicar; con --cli, actualiza el propio tc2 a la ultima version o a la indicada. |
 | [`actualizar-rama`](#actualizar-rama) | Trae a la rama de la tarea lo nuevo de su base. |
 | [`approve`](#approve) | Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito. |
 | [`auto`](#auto) | Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas. |
@@ -50,10 +50,10 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 
 ## actualizar
 
-Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
+Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, comprueba que ese plan se puede aplicar; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
 
 ```text
-tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (comprueba que el plan sigue siendo el de --simular y que nada lo bloquea; todavia no lo aplica) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-187b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187b/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Modo` (crates/tc2/src/migrar.rs:566) ~ `Modo` (crates/tc2/src/hallazgos/ronda.rs:17), `Modo` (crates/tc2/src/instalacion.rs:13), `modo` (crates/tc2/src/instalacion.rs:289) y 2 mas
- `orden_plan` (crates/tc2/src/migrar.rs:717) ~ `orden_plan` (crates/tc2/src/plan/mod.rs:91)
- `validar` (crates/tc2/src/migrar/aplicar.rs:18) ~ `validar` (crates/tc2/src/config/validar.rs:14), `validar` (crates/tc2/src/hallazgos/mod.rs:952), `validar` (crates/tc2/src/hallazgos/orden.rs:284) y 1 mas
- `causas` (crates/tc2/src/migrar/aplicar.rs:51) ~ `causa` (crates/tc2/src/alta.rs:272), `causa` (crates/tc2/tests/identidades.rs:351)
- `plan` (crates/tc2/src/migrar/aplicar.rs:66) ~ `plan` (crates/tc2/src/desinstalar/maquina.rs:59), `plan` (crates/tc2/src/desinstalar/mod.rs:325), `plan` (crates/tc2/src/desinstalar/proyecto.rs:79) y 9 mas

