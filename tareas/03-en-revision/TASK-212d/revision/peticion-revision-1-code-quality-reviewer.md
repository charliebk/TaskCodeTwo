# Peticion de revision — TASK-212d (ronda 1)

- Tarea: TASK-212d — recuperación (parte d de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): 90cba37b452baef9ec9b396b6a5645ef62132e50
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212d (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-212d/tarea.md
- tareas/03-en-revision/TASK-212d/planificacion/
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
90cba37b docs(TASK-212d): resultado y autorrevision
8f0659c4 refactor(TASK-212d): un solo plan_distinto para --plan, la reanudacion y la recuperacion
789f56f3 test(TASK-212d): recuperacion con git real, guarda de bytes y referencia
7fd72be4 feat(TASK-212d): actualizar --simular/--plan --desde recupera el legado de las tareas
21c2758a feat(TASK-212d): aborto estricto en la transaccion de estado (exacta)
55c3f923 refactor(TASK-212d): origen de --desde fuera del informe para compartirlo
7565649c feat(TASK-212d): Tarea::anadir_legado solo con las claves que faltan
5509e7a4 chore(TASK-212d): tarea en curso
c09caea6 merge(TASK-212d): develop en feature/task-212-actualizar-conserva-todo-y-demuestra-que para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index 585dde60..4385e8b7 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -53,7 +53,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, applies that plan and publishes its branches to open the PR; with --cli, updates tc2 itself to the latest or to the given version.
 
 ```text
-tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --informe --desde <sha> [--json] (without writing anything, compares task by task, field by field and file by file the 0.16 commit <sha> with what its migration wrote on the state branch; ends with perdidos=0 or with each lost item) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --informe --desde <sha> [--json] (without writing anything, compares task by task, field by field and file by file the 0.16 commit <sha> with what its migration wrote on the state branch; ends with perdidos=0 or with each lost item) | actualizar --simular --desde <sha> [--json] and actualizar --plan <hash> --desde <sha> [--json] (in a project already migrated from <sha>, adds under legado: of each task on the state branch the 0.16 keys it lacks, touching nothing else, in one commit without forcing; if the state branch is no longer the simulated one, it stops) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
diff --git a/docs/referencia.md b/docs/referencia.md
index 146a2f4e..12ac3c91 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -53,7 +53,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, aplica ese plan y publica sus ramas para abrir el PR; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
 
 ```text
-tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado; sale con perdidos=0 o con cada perdido) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado; sale con perdidos=0 o con cada perdido) | actualizar --simular --desde <sha> [--json] y actualizar --plan <hash> --desde <sha> [--json] (en un proyecto ya migrado desde <sha>, anade bajo legado: de cada tarea de la rama de estado las claves de la 0.16 que le faltan, sin tocar nada mas, en un commit sin forzar; si la rama de estado ya no es la simulada, para) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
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
tareas/01-en-diseno/TASK-212d/tarea.md                                                                        | 48 ------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-212d/tarea.md                                                                         | 68 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 68 insertions(+), 48 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Origen` (crates/tc2/src/migrar.rs:322) ~ `Origen` (crates/tc2/src/descarga.rs:54), `Origen` (crates/tc2/src/hallazgos/mod.rs:1979), `Origen` (crates/tc2/src/inventario.rs:75) y 1 mas
- `origen` (crates/tc2/src/migrar.rs:335) ~ `Origen` (crates/tc2/src/descarga.rs:54), `Origen` (crates/tc2/src/hallazgos/mod.rs:1979), `Origen` (crates/tc2/src/inventario.rs:75) y 1 mas
- `acciones` (crates/tc2/src/migrar/recuperar.rs:73) ~ `acciones` (crates/tc2/src/migrar/adopcion.rs:120)
- `claves` (crates/tc2/src/migrar/recuperar.rs:89) ~ `clave` (crates/tc2/src/i18n/mod.rs:142), `clave` (crates/tc2/src/lote/diario.rs:105), `clave` (crates/tc2/src/metricas/informe.rs:58) y 6 mas
- `hash` (crates/tc2/src/migrar/recuperar.rs:95) ~ `hash` (crates/tc2/src/migrar.rs:170)
- `cambios` (crates/tc2/src/migrar/recuperar.rs:104) ~ `Cambio` (crates/tc2/src/git/estado.rs:21), `cambios` (crates/tc2/src/estado/lectura.rs:92)
- `al_legado` (crates/tc2/src/migrar/recuperar.rs:115) ~ `AlLegado` (crates/tc2/src/migrar/legado.rs:252), `al_legado` (crates/tc2/src/migrar/legado.rs:263)
- `de_tarea` (crates/tc2/src/migrar/recuperar.rs:176) ~ `de_tarea` (crates/tc2/src/estado/transaccion.rs:58), `de_tarea` (crates/tc2/src/estimacion/historico.rs:207), `de_tarea` (crates/tc2/src/seleccion/orden.rs:174)
- `nombre` (crates/tc2/src/migrar/recuperar.rs:241) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:27), `nombre` (crates/tc2/src/carril.rs:39) y 61 mas
- `anotacion` (crates/tc2/src/migrar/recuperar.rs:245) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225) y 38 mas
- `exige_red` (crates/tc2/src/migrar/recuperar.rs:249) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:59), `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:166) y 37 mas
- `aplicar` (crates/tc2/src/migrar/recuperar.rs:254) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/autorrevision.rs:65) y 41 mas
- `orden` (crates/tc2/src/migrar/recuperar.rs:296) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:77), `orden` (crates/tc2/src/confianza/mod.rs:338) y 29 mas
- `evaluar` (crates/tc2/src/migrar/recuperar.rs:317) ~ `evaluar` (crates/tc2/src/migrar/criterio.rs:248), `evaluar` (crates/tc2/src/migrar/informe.rs:268), `evaluar` (crates/tc2/src/plataforma/puertas.rs:71)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Origen` (crates/tc2/src/migrar.rs:322) ~ `origen` (crates/tc2/src/migrar.rs:335)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `claves` (crates/tc2/src/migrar/recuperar.rs:89) ~ `yaml` (crates/tc2/src/tarea/yaml.rs:68): 97 %
- `plan_distinto` (crates/tc2/src/migrar.rs:1221) ~ `rama_reescrita` (crates/tc2/src/estado/frescura.rs:152): 90 %
- `plan_distinto` (crates/tc2/src/migrar.rs:1221) ~ `no_mergeable` (crates/tc2/src/plataforma/errores.rs:188): 85 %
- `plan_distinto` (crates/tc2/src/migrar.rs:1221) ~ `validacion` (crates/tc2/src/plataforma/errores.rs:198): 85 %

