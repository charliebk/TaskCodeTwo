# Peticion de revision — TASK-059 (ronda 1)

- Tarea: TASK-059 — F8-2 Presupuesto de tokens por carril con desglose
- Rama revisada: feature/task-059-f8-2-presupuesto-de-tokens-por-carril-co
- Rama base: develop
- Commit revisado (HEAD): fb55fbb4a5f8f23aa1c55db22134b9ca1f854198
- Fecha: 2026-12-05
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-059 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-059/tarea.md
- tareas/03-en-revision/TASK-059/planificacion/
- crates/tc2/esquemas/config.schema.json

## Commits a revisar (git log develop..HEAD)

````
fb55fbb4 docs(TASK-059): cita el commit en la autorrevision 4D
c6085a60 feat(TASK-059): presupuesto de tokens por carril y desglose en 5 fases
09632383 chore(TASK-059): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 14; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/esquemas/config.schema.json b/crates/tc2/esquemas/config.schema.json
index a62fcb1d..e141d963 100644
--- a/crates/tc2/esquemas/config.schema.json
+++ b/crates/tc2/esquemas/config.schema.json
@@ -201,6 +201,11 @@
               "const": true,
               "description": "solo se puede exigir, no quitar"
             },
+            "presupuesto_tokens": {
+              "description": "tope de tokens del carril (suma de fases con dato); ausente, sin tope",
+              "minimum": 1,
+              "type": "integer"
+            },
             "revisoras_extra": {
               "default": [],
               "description": "revisoras que se anaden",
@@ -252,6 +257,11 @@
               "const": true,
               "description": "solo se puede exigir, no quitar"
             },
+            "presupuesto_tokens": {
+              "description": "tope de tokens del carril (suma de fases con dato); ausente, sin tope",
+              "minimum": 1,
+              "type": "integer"
+            },
             "revisoras_extra": {
               "default": [],
               "description": "revisoras que se anaden",
@@ -303,6 +313,11 @@
               "const": true,
               "description": "solo se puede exigir, no quitar"
             },
+            "presupuesto_tokens": {
+              "description": "tope de tokens del carril (suma de fases con dato); ausente, sin tope",
+              "minimum": 1,
+              "type": "integer"
+            },
             "revisoras_extra": {
               "default": [],
               "description": "revisoras que se anaden",
@@ -354,6 +369,11 @@
               "const": true,
               "description": "solo se puede exigir, no quitar"
             },
+            "presupuesto_tokens": {
+              "description": "tope de tokens del carril (suma de fases con dato); ausente, sin tope",
+              "minimum": 1,
+              "type": "integer"
+            },
             "revisoras_extra": {
               "default": [],
               "description": "revisoras que se anaden",
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-059/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-059/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-059/tarea.md                                    | 7 ++++++-
 3 files changed, 6 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `fila` (crates/tc2/src/lote/informe.rs:262) ~ `fila` (crates/tc2/src/auto/fase.rs:248), `fila` (crates/tc2/src/ciclo/operacion.rs:532), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 9 mas
- `Dictamen` (crates/tc2/src/metricas/presupuesto.rs:10) ~ `Dictamen` (crates/tc2/src/hallazgos/mod.rs:1393)
- `dictamen` (crates/tc2/src/metricas/presupuesto.rs:38) ~ `Dictamen` (crates/tc2/src/hallazgos/mod.rs:1393)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Dictamen` (crates/tc2/src/metricas/presupuesto.rs:10) ~ `dictamen` (crates/tc2/src/metricas/presupuesto.rs:38)

