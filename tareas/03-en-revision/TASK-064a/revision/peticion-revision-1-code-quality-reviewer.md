# Peticion de revision — TASK-064a (ronda 1)

- Tarea: TASK-064a — conversion a formato 2 y plan con hash de contenido (parte a de TASK-064)
- Rama revisada: feature/task-064-f9-2-taskctl-actualizar
- Rama base: develop
- Commit revisado (HEAD): afbe8be2c8c25b6382539569efe28fb5e2f39e43
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-064a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-064a/tarea.md
- tareas/03-en-revision/TASK-064a/planificacion/
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
afbe8be2 fix(TASK-064a): tests de formato2 sin unwrap ni panic (clippy de la lib)
007b58c0 chore(TASK-064a): autorrevision
871c04e8 test(TASK-064a): el hash es del contenido convertido de la tarea y de la config
c2589b46 feat(TASK-064a): conversion pura a formato 2 y hash de contenido en el plan
c7e59f84 chore(TASK-064a): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index 62a94734..3ca8d84b 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -53,7 +53,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 With --simular, tells what would change when moving the project from 0.16 to 2.0; with --cli, updates tc2 itself to the latest or to the given version.
 
 ```text
-tc2 actualizar --simular [--inventario <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
 ```
 
 ## actualizar-rama
diff --git a/docs/referencia.md b/docs/referencia.md
index fad0c375..094659a7 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -53,7 +53,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.
 
 ```text
-tc2 actualizar --simular [--inventario <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
+tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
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
tareas/{01-en-diseno => 02-en-curso}/TASK-064a/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064a/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064a/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `config` (crates/tc2/src/migrar.rs:268) ~ `Config` (crates/tc2/src/config/mod.rs:47), `Config` (crates/tc2/src/doctor/capacidades.rs:260), `config` (crates/tc2/src/doctor/capacidades.rs:271) y 3 mas
- `Opciones` (crates/tc2/src/migrar.rs:441) ~ `Opciones` (crates/tc2/src/actualizar_cli.rs:43), `Opciones` (crates/tc2/src/desinstalar/mod.rs:42), `opciones` (crates/tc2/src/desinstalar/mod.rs:530) y 9 mas
- `leer_opciones` (crates/tc2/src/migrar.rs:448) ~ `leer_opciones` (crates/tc2/src/actualizar_cli.rs:52), `leer_opciones` (crates/tc2/src/desinstalar/mod.rs:57), `leer_opciones` (crates/tc2/src/doctor/mod.rs:403) y 1 mas
- `Destino` (crates/tc2/src/migrar/formato2.rs:28) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/plataforma/deteccion.rs:21) y 2 mas
- `destino` (crates/tc2/src/migrar/formato2.rs:38) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/plataforma/deteccion.rs:21) y 2 mas
- `tarea` (crates/tc2/src/migrar/formato2.rs:49) ~ `tarea` (crates/tc2/src/ciclo/modelos.rs:134), `tarea` (crates/tc2/src/ciclo/operacion.rs:123), `tarea` (crates/tc2/src/lote/mod.rs:883) y 11 mas
- `sin_comillas` (crates/tc2/src/migrar/formato2.rs:67) ~ `sin_comillas` (crates/tc2/src/importar/fichero.rs:251), `sin_comillas` (crates/tc2/src/seleccion/tabla.rs:151), `sin_comillas` (xtask/src/workflows.rs:292)
- `escalar` (crates/tc2/src/migrar/formato2.rs:77) ~ `escapar` (crates/tc2/src/roadmap/mermaid.rs:60)
- `config` (crates/tc2/src/migrar/formato2.rs:93) ~ `Config` (crates/tc2/src/config/mod.rs:47), `Config` (crates/tc2/src/doctor/capacidades.rs:260), `config` (crates/tc2/src/doctor/capacidades.rs:271) y 4 mas
- `es_vacio` (crates/tc2/src/migrar/formato2.rs:168) ~ `es_vacio` (crates/tc2/src/grafo.rs:141)
- `plano` (crates/tc2/src/migrar/formato2.rs:196) ~ `plano` (crates/tc2/src/dato.rs:54), `plano` (crates/tc2/src/migrar/adopcion.rs:236), `plan_ok` (crates/tc2/src/plan/aprobar.rs:600)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `config` (crates/tc2/src/migrar.rs:268) ~ `config` (crates/tc2/src/migrar/formato2.rs:93)
- `Destino` (crates/tc2/src/migrar/formato2.rs:28) ~ `destino` (crates/tc2/src/migrar/formato2.rs:38)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `config_invalida` (crates/tc2/src/migrar.rs:327) ~ `inventario_invalido` (crates/tc2/src/migrar.rs:322): 88 %

