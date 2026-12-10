# Peticion de revision — TASK-063a (ronda 1)

- Tarea: TASK-063a — planificar y --simular con movimientos, config, precondiciones y estado real (parte a de TASK-063)
- Rama revisada: feature/task-063-f9-1-taskctl-actualizar-simular
- Rama base: develop
- Commit revisado (HEAD): d06c568e95920c7e16f7facfe118e5c7b1e13b24
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-063a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-063a/tarea.md
- tareas/03-en-revision/TASK-063a/planificacion/
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
d06c568e chore(TASK-063a): autorrevision
4a6f40d0 refactor(TASK-063a): status sin entorno propio, el puerto ya fija GIT_OPTIONAL_LOCKS
2bc93c2b refactor(TASK-063a): status sin entorno propio (el puerto ya fija GIT_OPTIONAL_LOCKS); test que no reescribe el indice
d553e6c8 test(TASK-063a): actualizar sin argumentos es uso sin-simular
5c7a6602 feat(TASK-063a): tc2 actualizar --simular con el plan de migracion como dato
adeb6c57 chore(TASK-063a): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index 43ca9123..3a32b94d 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -53,7 +53,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 Updates tc2 itself to the latest or to the given version.
 
 ```text
-tc2 actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (updating a project, without --cli, comes with F9-2)
+tc2 actualizar --simular [--json] (migration plan of the project from 0.16 to 2.0; applying it comes with F9-2) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
diff --git a/docs/referencia.md b/docs/referencia.md
index 71ec1e8c..2b002eac 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -53,7 +53,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 Actualiza el propio tc2 a la ultima version o a la indicada.
 
 ```text
-tc2 actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (actualizar un proyecto, sin --cli, llega con F9-2)
+tc2 actualizar --simular [--json] (plan de migracion del proyecto de la 0.16 a la 2.0; aplicarlo llega con F9-2) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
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
tareas/{01-en-diseno => 02-en-curso}/TASK-063a/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-063a/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-063a/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Accion` (crates/tc2/src/migrar.rs:70) ~ `Accion` (crates/tc2/src/carril.rs:209), `accion` (crates/tc2/src/carril.rs:469), `Accion` (crates/tc2/src/plan_dato.rs:38)
- `nueva` (crates/tc2/src/migrar.rs:79) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/autorrevision.rs:36) y 68 mas
- `con` (crates/tc2/src/migrar.rs:88) ~ `con` (crates/tc2/src/contrato.rs:115), `con` (crates/tc2/src/doctor/mod.rs:94), `con` (crates/tc2/src/estimacion/duracion.rs:144) y 7 mas
- `escribir` (crates/tc2/src/migrar.rs:94) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:141), `escribir` (crates/tc2/src/espejo.rs:71), `escribir` (crates/tc2/src/estado/dueno.rs:81) y 9 mas
- `Plan` (crates/tc2/src/migrar.rs:113) ~ `plan` (crates/tc2/src/desinstalar/maquina.rs:59), `plan` (crates/tc2/src/desinstalar/mod.rs:325), `plan` (crates/tc2/src/desinstalar/proyecto.rs:79) y 8 mas
- `motivo` (crates/tc2/src/migrar.rs:142) ~ `motivo` (crates/tc2/src/ciclo/resultado.rs:132), `Motivo` (crates/tc2/src/config/mod.rs:360), `motivo` (crates/tc2/src/desinstalar/texto.rs:40) y 14 mas
- `config` (crates/tc2/src/migrar.rs:238) ~ `Config` (crates/tc2/src/config/mod.rs:47), `Config` (crates/tc2/src/doctor/capacidades.rs:260), `config` (crates/tc2/src/doctor/capacidades.rs:271) y 3 mas
- `planificar` (crates/tc2/src/migrar.rs:288) ~ `planificar` (crates/tc2/src/lote/planificar.rs:98), `Planificar` (crates/tc2/src/plan/operacion.rs:109), `clasificar` (crates/tc2/src/plataforma/http.rs:350) y 1 mas
- `leer_opciones` (crates/tc2/src/migrar.rs:325) ~ `leer_opciones` (crates/tc2/src/actualizar_cli.rs:52), `leer_opciones` (crates/tc2/src/desinstalar/mod.rs:57), `leer_opciones` (crates/tc2/src/doctor/mod.rs:403) y 1 mas
- `orden` (crates/tc2/src/migrar.rs:342) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 25 mas
- `es_de_proyecto` (crates/tc2/src/migrar.rs:378) ~ `ci_de_proyecto` (crates/tc2/src/metricas/mod.rs:532)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `con` (crates/tc2/src/migrar.rs:88) ~ `con` (crates/tc2/src/doctor/mod.rs:94): 98 %
- `Plan` (crates/tc2/src/migrar.rs:113) ~ `Pedido` (crates/tc2/src/lote/mod.rs:130): 90 %
- `Plan` (crates/tc2/src/migrar.rs:113) ~ `Eventos` (crates/tc2/src/estimacion/real.rs:39): 90 %

