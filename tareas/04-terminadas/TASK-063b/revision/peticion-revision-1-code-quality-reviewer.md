# Peticion de revision — TASK-063b (ronda 1)

- Tarea: TASK-063b — bloques de adopcion (uso, hecho a mano, sin clasificar) (parte b de TASK-063)
- Rama revisada: feature/task-063-f9-1-taskctl-actualizar-simular
- Rama base: develop
- Commit revisado (HEAD): 9588526024901c3b98f9f4fcbe249971b4329344
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-063b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-063b/tarea.md
- tareas/03-en-revision/TASK-063b/planificacion/
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
95885260 chore(TASK-063b): autorrevision
f82f8908 refactor(TASK-063b): sin_clasificar no repite el filtro de tareas/ que ya hace quien llama; test que lo fija
70cc48a6 feat(TASK-063b): bloques de adopcion en actualizar --simular (uso, hecho a mano con --inventario, sin clasificar)
2deb0929 chore(TASK-063b): tarea en curso
d28be49c merge(TASK-063b): develop en feature/task-063-f9-1-taskctl-actualizar-simular para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index b28aa6bf..62a94734 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -53,7 +53,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 With --simular, tells what would change when moving the project from 0.16 to 2.0; with --cli, updates tc2 itself to the latest or to the given version.
 
 ```text
-tc2 actualizar --simular [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
diff --git a/docs/referencia.md b/docs/referencia.md
index 6890ef23..fad0c375 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -53,7 +53,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
 
 ```text
-tc2 actualizar --simular [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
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
tareas/{01-en-diseno => 02-en-curso}/TASK-063b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-063b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-063b/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `planificar` (crates/tc2/src/migrar.rs:366) ~ `planificar` (crates/tc2/src/lote/planificar.rs:98), `Planificar` (crates/tc2/src/plan/operacion.rs:109), `clasificar` (crates/tc2/src/plataforma/http.rs:350) y 1 mas
- `leer_opciones` (crates/tc2/src/migrar.rs:422) ~ `leer_opciones` (crates/tc2/src/actualizar_cli.rs:52), `leer_opciones` (crates/tc2/src/desinstalar/mod.rs:57), `leer_opciones` (crates/tc2/src/doctor/mod.rs:403) y 1 mas
- `defecto` (crates/tc2/src/migrar/adopcion.rs:21) ~ `Efecto` (crates/tc2/src/desinstalar/mod.rs:136), `Efecto` (crates/tc2/src/init/mod.rs:123), `Efecto` (crates/tc2/src/lote/paso.rs:74) y 1 mas
- `Uso` (crates/tc2/src/migrar/adopcion.rs:94) ~ `uso` (crates/tc2/src/alta.rs:140), `uso` (crates/tc2/src/ciclo/mod.rs:97), `uso` (crates/tc2/src/git/guardar.rs:220) y 10 mas
- `sumar` (crates/tc2/src/migrar/adopcion.rs:102) ~ `sumas` (crates/distribucion/src/lib.rs:318)
- `Bloque` (crates/tc2/src/migrar/adopcion.rs:155) ~ `bloque` (crates/tc2/src/dato.rs:36), `bloque` (crates/tc2/src/roadmap/mermaid.rs:78), `Bloque` (crates/tc2/src/seleccion/catalogo.rs:120) y 4 mas
- `decision` (crates/tc2/src/migrar/adopcion.rs:211) ~ `Decision` (crates/tc2/src/desinstalar/mod.rs:102), `Decision` (crates/tc2/src/hallazgos/ronda.rs:46), `Decision` (crates/tc2/src/init/mod.rs:86)
- `plano` (crates/tc2/src/migrar/adopcion.rs:226) ~ `plano` (crates/tc2/src/dato.rs:54), `plan_ok` (crates/tc2/src/plan/aprobar.rs:600)
- `de_palabra` (crates/tc2/src/migrar/adopcion.rs:342) ~ `de_palabra` (crates/tc2/src/estimacion/historico.rs:79)
- `nombra` (crates/tc2/src/migrar/adopcion.rs:348) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 56 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `Totales` (crates/tc2/src/migrar/adopcion.rs:232) ~ `FilaDuracion` (crates/tc2/src/estimacion/duracion.rs:34): 100 %
- `Totales` (crates/tc2/src/migrar/adopcion.rs:232) ~ `CierreAceptado` (crates/tc2/src/hallazgos/mod.rs:428): 100 %
- `Totales` (crates/tc2/src/migrar/adopcion.rs:232) ~ `Grupo` (crates/tc2/src/metricas/acierto.rs:193): 100 %

