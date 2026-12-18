# Peticion de revision — TASK-212c (ronda 1)

- Tarea: TASK-212c — informe (120 min) (parte c de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): 833379de5911dbcbf16d530e1bb4a3e20af79ef9
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-212c/tarea.md
- tareas/03-en-revision/TASK-212c/planificacion/
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
833379de docs(TASK-212c): resultado y autorrevision
22e306fd refactor(TASK-212c): el informe nombra el destino de tareas/ con historia::aplanar
d82ad6e3 test(TASK-212c): informe en verde, perdidas retocando la rama de estado y parada
1f8e725a feat(TASK-212c): actualizar --informe --desde compara origen y rama de estado
c3216b4e feat(TASK-212c): en_tarea_2 da el destino de cada clave de la 0.16
7f9654c1 feat(TASK-212c): leer_objetos lee blobs en bytes con un solo cat-file
5de52042 chore(TASK-212c): tarea en curso
114a1ec6 merge(TASK-212c): develop en feature/task-212-actualizar-conserva-todo-y-demuestra-que para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index fe1b45e9..585dde60 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -53,7 +53,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, applies that plan and publishes its branches to open the PR; with --cli, updates tc2 itself to the latest or to the given version.
 
 ```text
-tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --informe --desde <sha> [--json] (without writing anything, compares task by task, field by field and file by file the 0.16 commit <sha> with what its migration wrote on the state branch; ends with perdidos=0 or with each lost item) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
diff --git a/docs/referencia.md b/docs/referencia.md
index 2131cc08..146a2f4e 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -53,7 +53,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, aplica ese plan y publica sus ramas para abrir el PR; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
 
 ```text
-tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado; sale con perdidos=0 o con cada perdido) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-212c/tarea.md                                                                        | 46 ----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-212c/tarea.md                                                                         | 66 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 66 insertions(+), 46 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Movimiento` (crates/tc2/src/migrar/historia.rs:47) ~ `movimientos` (crates/tc2/src/migrar.rs:316), `movimientos` (crates/tc2/src/migrar/historia.rs:90)
- `aplanar` (crates/tc2/src/migrar/historia.rs:159) ~ `aplazar` (crates/tc2/src/plan_dato.rs:19), `aplazar` (crates/tc2/src/plan_dato.rs:127)
- `trailer` (crates/tc2/src/migrar/historia.rs:332) ~ `trailers` (crates/tc2/tests/lote.rs:458)
- `rechazada` (crates/tc2/src/migrar/informe.rs:46) ~ `rechazada` (crates/tc2/src/estado/transaccion.rs:49), `rechazada` (crates/tc2/src/migrar/historia.rs:54)
- `campos` (crates/tc2/src/migrar/informe.rs:73) ~ `campo` (crates/tc2/src/ciclo/operacion.rs:660), `Campo` (crates/tc2/src/config/claves.rs:145), `campo` (crates/tc2/src/transcripcion.rs:138) y 2 mas
- `config` (crates/tc2/src/migrar/informe.rs:117) ~ `Config` (crates/tc2/src/config/mod.rs:47), `Config` (crates/tc2/src/doctor/capacidades.rs:260), `config` (crates/tc2/src/doctor/capacidades.rs:271) y 5 mas
- `en_la_rama_de_estado` (crates/tc2/src/migrar/informe.rs:134) ~ `id_en_la_rama_de_estado` (crates/tc2/src/migrar/criterio.rs:335)
- `ficheros` (crates/tc2/src/migrar/informe.rs:155) ~ `fichero` (crates/distribucion/src/lib.rs:144), `Fichero` (crates/tc2/src/confianza/cierre.rs:36), `fichero` (crates/tc2/src/lectura.rs:149) y 4 mas
- `Recuento` (crates/tc2/src/migrar/informe.rs:254) ~ `recuento` (crates/tc2/src/hallazgos/mod.rs:1504)
- `orden` (crates/tc2/src/migrar/informe.rs:269) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:77), `orden` (crates/tc2/src/confianza/mod.rs:338) y 28 mas
- `evaluar` (crates/tc2/src/migrar/informe.rs:273) ~ `evaluar` (crates/tc2/src/migrar/criterio.rs:248), `evaluar` (crates/tc2/src/plataforma/puertas.rs:71)
- `informe` (crates/tc2/src/migrar/informe.rs:348) ~ `informe` (crates/tc2/src/config/mod.rs:439), `Informe` (crates/tc2/src/contrato.rs:90), `informe` (crates/tc2/src/descarga.rs:157) y 11 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `rechazada` (crates/tc2/src/migrar/informe.rs:46) ~ `rechazada` (crates/tc2/src/migrar/historia.rs:54): 100 %
- `Recuento` (crates/tc2/src/migrar/informe.rs:254) ~ `EnCurso` (crates/tc2/src/importar/fichero.rs:261): 100 %
- `Recuento` (crates/tc2/src/migrar/informe.rs:254) ~ `TareaMuestra` (crates/tc2/src/seleccion/mod.rs:1033): 100 %
- `Recuento` (crates/tc2/src/migrar/informe.rs:254) ~ `Cabecera` (crates/tc2/src/hallazgos/mod.rs:386): 86 %
- `orden` (crates/tc2/src/migrar/informe.rs:269) ~ `diff_tarea` (crates/tc2/src/git/diff.rs:17): 86 %
- `orden` (crates/tc2/src/migrar/informe.rs:269) ~ `actualizar_principal` (crates/tc2/src/git/remoto.rs:582): 86 %
- `orden` (crates/tc2/src/migrar/informe.rs:269) ~ `quitar_worktree` (crates/tc2/src/git/worktree.rs:78): 86 %

