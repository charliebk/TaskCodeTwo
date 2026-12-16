# Peticion de revision — TASK-187c (ronda 1)

- Tarea: TASK-187c — marcador y escritura hasta `fijar` (55 min; criterio 10, y 2 y 3 hasta `fijar`) (parte c de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): 248d71f1960479f889d8a13dcf3c37e7cfd1f139
- Fecha: 2026-12-12
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-187c/tarea.md
- tareas/03-en-revision/TASK-187c/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Commits a revisar (git log develop..HEAD)

````
248d71f1 chore(TASK-187c): autorrevision
79d7fd57 fix(TASK-187c): causa de la parada y mensaje de migracion a medias
76f6615f feat(TASK-187c): marcador, escritura hasta fijar y vuelta atras por CAS
095820cd chore(TASK-187c): tarea en curso
549c6cf1 merge(TASK-187c): develop en feature/task-187-transaccion-vuelta-atras-y-reanudacion-d para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index 4ed8ab88..1578053e 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -433,6 +433,19 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
      y renombrado) con el cerrojo tomado. La vuelta atrás borra cada rama
      solo si su punta sigue en el SHA del marcador (si no, rechaza sin
      borrar), y para en el primer paso que falle conservando el marcador.
+   - *Nota de TASK-187c (2026-12-12, decisiones de Carlos en TASK-187c):* la
+     segunda escritura del marcador va **antes** de `fijar`, con los SHA que
+     `fijar` va a poner: si `adelantar` falla con `actualizar/formato-2` ya
+     creada, la vuelta atrás tiene el SHA para borrarla por CAS. El cerrojo
+     del clon se toma antes de leer el marcador, y el marcador se lee antes
+     de validar `--plan` (`cerrojo`, `migracion-a-medias`,
+     `marcador-invalido`); sin `--config` sale `config-a-declarar`. La caché
+     de `git subtree` se borra tras `construir`, salga bien o mal. Una vuelta
+     atrás por un fallo sale con el informe y el código del fallo y
+     `vuelta-atras=hecha`, o `vuelta-atras=parada paso=<paso>` si no acabó;
+     no hay código nuevo. Hasta que la parte d haga el switch y el montaje,
+     un plan válido se ensaya: se escribe hasta `fijar`, se deshace entero y
+     sale `rechazada motivo=sin-aplicar`.
    - Todo en local: marcador `.git/taskcodetwo/actualizar/previo.json` con la
      rama y el SHA previos; ref de la rama de estado; rama
      `actualizar/formato-2` con un commit que quita `tareas/`, la ignora y
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-187c/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187c/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187c/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `orden_plan` (crates/tc2/src/migrar.rs:771) ~ `orden_plan` (crates/tc2/src/plan/mod.rs:91)
- `ejecutar` (crates/tc2/src/migrar/aplicar.rs:75) ~ `ejecutar` (crates/tc2/src/estado/transaccion.rs:242), `ejecutar` (crates/tc2/src/git/puerto.rs:365), `ejecutar` (crates/tc2/src/lib.rs:119) y 1 mas
- `parada` (crates/tc2/src/migrar/aplicar.rs:109) ~ `parada` (crates/tc2/src/lote/diario.rs:571)
- `repo_016` (crates/tc2/src/migrar/historia.rs:358) ~ `repo_016` (crates/tc2/tests/metricas.rs:194)
- `preparar` (crates/tc2/src/migrar/historia.rs:409) ~ `preparar` (crates/tc2/src/git/rama.rs:300), `preparar` (crates/tc2/src/roadmap/mod.rs:515), `preparar` (crates/tc2/tests/comun/remoto.rs:85) y 1 mas
- `ruta` (crates/tc2/src/migrar/marcador.rs:39) ~ `ruta` (crates/tc2/src/estado/frescura.rs:205), `ruta` (crates/tc2/src/hallazgos/orden.rs:136), `ruta` (crates/tc2/src/identidad.rs:221) y 10 mas
- `carpeta` (crates/tc2/src/migrar/marcador.rs:44) ~ `Carpeta` (crates/tc2/src/git/prueba.rs:14), `carpeta` (crates/tc2/src/git/prueba.rs:37), `carpeta` (crates/tc2/src/progreso/fichero.rs:125) y 2 mas
- `error` (crates/tc2/src/migrar/marcador.rs:50) ~ `error` (crates/tc2/src/estado/transaccion.rs:228), `error` (crates/tc2/src/estimacion/estimar.rs:376), `error` (crates/tc2/src/plataforma/personas.rs:301)
- `leer` (crates/tc2/src/migrar/marcador.rs:56) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 31 mas
- `escribir` (crates/tc2/src/migrar/marcador.rs:81) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:141), `escribir` (crates/tc2/src/espejo.rs:71), `escribir` (crates/tc2/src/estado/dueno.rs:81) y 10 mas
- `ida_y_vuelta` (crates/tc2/src/migrar/marcador.rs:107) ~ `ida_y_vuelta` (crates/tc2/src/lote/diario.rs:477)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `marcador` (crates/tc2/src/migrar/aplicar.rs:272) ~ `Marcador` (crates/tc2/src/migrar/marcador.rs:23)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `error_de_exclude` (crates/tc2/src/git/rama.rs:257) ~ `error` (crates/tc2/src/migrar/marcador.rs:50): 100 %
- `Marcador` (crates/tc2/src/migrar/marcador.rs:23) ~ `Ficha` (crates/tc2/src/situacion.rs:20): 100 %

