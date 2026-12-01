# Peticion de revision — TASK-058a (ronda 1)

- Tarea: TASK-058a — nucleo metricas, fuente de la 0.16 y orden (parte a de TASK-058)
- Rama revisada: feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal
- Rama base: develop
- Commit revisado (HEAD): 688672ae0a33fa53f61465a6dd0740b3729a9d83
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-058a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-058a/tarea.md
- tareas/03-en-revision/TASK-058a/planificacion/
- crates/tc2/tests/fixtures/metricas/generar-paridad.py
- crates/tc2/tests/fixtures/metricas/paridad-taskctl-metricas.json

## Commits a revisar (git log develop..HEAD)

````
688672ae docs(TASK-058a): autorrevision
51401e4f feat(TASK-058a): tc2 metricas por version con la fuente de la 0.16
e8f2499a chore(TASK-058a): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
(solo cambian tests: ver "Tests del diff" mas abajo)
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/02-en-curso/TASK-058a/evidencia-efecto.md                                           | 42 ++++++++++++++++++++++++++++++++++++++++++
 tareas/{01-en-diseno => 02-en-curso}/TASK-058a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-058a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-058a/tarea.md                                    | 12 ++++++++++--
 4 files changed, 52 insertions(+), 2 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/fixtures/metricas/generar-paridad.py" ":(literal)crates/tc2/tests/fixtures/metricas/paridad-taskctl-metricas.json"
````

````
crates/tc2/tests/fixtures/metricas/generar-paridad.py            | 222 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/fixtures/metricas/paridad-taskctl-metricas.json | 409 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 631 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `resumen` (crates/tc2/src/metricas/agregado.rs:67) ~ `Resumen` (crates/tc2/src/doctor/mod.rs:159), `resumen` (crates/tc2/src/doctor/mod.rs:439), `Resumen` (crates/tc2/src/plan/operacion.rs:86) y 2 mas
- `Fila` (crates/tc2/src/metricas/fila.rs:32) ~ `fila` (crates/tc2/src/auto/fase.rs:248), `fila` (crates/tc2/src/ciclo/operacion.rs:255), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 7 mas
- `marca` (crates/tc2/src/metricas/fila.rs:59) ~ `Marca` (crates/tc2/src/estado/frescura.rs:192), `marcar` (crates/tc2/src/estimacion/historico.rs:237)
- `fila` (crates/tc2/src/metricas/fila.rs:93) ~ `fila` (crates/tc2/src/auto/fase.rs:248), `fila` (crates/tc2/src/ciclo/operacion.rs:255), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 7 mas
- `nueva` (crates/tc2/src/metricas/fuente.rs:69) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 59 mas
- `rutas` (crates/tc2/src/metricas/fuente.rs:76) ~ `rutas` (crates/tc2/src/alta.rs:757), `rutas` (crates/tc2/src/estado/lectura.rs:19), `rutas` (crates/tc2/src/estado/lectura.rs:101) y 7 mas
- `leer` (crates/tc2/src/metricas/fuente.rs:80) ~ `leer` (crates/tc2/src/config/mod.rs:470), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 28 mas
- `leer_varios` (crates/tc2/src/metricas/fuente.rs:87) ~ `leer_varios` (crates/tc2/src/estado/lectura.rs:24), `leer_varios` (crates/tc2/src/estado/lectura.rs:121), `leer_varios` (crates/tc2/src/toma/mod.rs:230)
- `abrir` (crates/tc2/src/metricas/fuente.rs:109) ~ `abrir` (crates/tc2/src/confianza/mod.rs:96)
- `filas` (crates/tc2/src/metricas/fuente.rs:136) ~ `filas` (crates/tc2/src/seleccion/tabla.rs:126), `filas` (crates/tc2/src/tablero.rs:120), `filas` (crates/tc2/tests/comun/toolsaweb.rs:24)
- `Opciones` (crates/tc2/src/metricas/mod.rs:41) ~ `Opciones` (crates/tc2/src/actualizar_cli.rs:96), `Opciones` (crates/tc2/src/desinstalar/mod.rs:42), `opciones` (crates/tc2/src/desinstalar/mod.rs:530) y 7 mas
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/alta.rs:140), `uso` (crates/tc2/src/ciclo/mod.rs:63), `uso` (crates/tc2/src/git/guardar.rs:21) y 7 mas
- `opciones` (crates/tc2/src/metricas/mod.rs:58) ~ `Opciones` (crates/tc2/src/actualizar_cli.rs:96), `Opciones` (crates/tc2/src/desinstalar/mod.rs:42), `opciones` (crates/tc2/src/desinstalar/mod.rs:530) y 7 mas
- `orden` (crates/tc2/src/metricas/mod.rs:97) ~ `orden` (crates/tc2/src/actualizar_cli.rs:138), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 19 mas
- `con_datos` (crates/tc2/src/metricas/mod.rs:177) ~ `con_datos` (crates/tc2/src/estimacion/forma.rs:148)
- ... y 2 mas (tope 15)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Fila` (crates/tc2/src/metricas/fila.rs:32) ~ `fila` (crates/tc2/src/metricas/fila.rs:93)
- `Opciones` (crates/tc2/src/metricas/mod.rs:41) ~ `opciones` (crates/tc2/src/metricas/mod.rs:58)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/hallazgos/orden.rs:103): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/importar/mod.rs:261): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/plan/mod.rs:76): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/seleccion/orden.rs:368): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso_seleccion` (crates/tc2/src/seleccion/orden.rs:526): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso_approve` (crates/tc2/src/plan/mod.rs:168): 86 %

