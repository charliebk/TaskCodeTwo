# Peticion de revision — TASK-055b (ronda 1)

- Tarea: TASK-055b — Regla 4D en las instrucciones de la revisora y en el informe (parte b de TASK-055)
- Rama revisada: feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea
- Rama base: develop
- Commit revisado (HEAD): dbb64dad3123895ef1a2f1f804de5b3a3c5db1d6
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-055b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-055b/tarea.md
- tareas/03-en-revision/TASK-055b/planificacion/
- crates/tc2/esquemas/hallazgos.schema.json
- crates/tc2/tests/fixtures/hallazgos/diff.txt
- docs/ci/revision-ia.md

## Commits a revisar (git log develop..HEAD)

````
dbb64dad docs(TASK-055b): autorrevision 4D
5f2fb162 feat(TASK-055b): sin serde(default) redundante en Cabecera
404001eb feat(TASK-055b): regla 4D en las instrucciones, el contrato y el informe
3ad9a03a chore(TASK-055b): tarea en curso
1ed2d7bc merge(TASK-055b): develop en feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea para seguir con la parte
````

## Diff de tu dominio (3 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/esquemas/hallazgos.schema.json b/crates/tc2/esquemas/hallazgos.schema.json
index 0cc84f23..32b8156c 100644
--- a/crates/tc2/esquemas/hallazgos.schema.json
+++ b/crates/tc2/esquemas/hallazgos.schema.json
@@ -84,7 +84,11 @@
           "type": "string",
           "minLength": 1
         },
-        "evidencia": { "$ref": "#/$defs/evidencia" }
+        "evidencia": { "$ref": "#/$defs/evidencia" },
+        "regla_4d": {
+          "description": "opcional (TASK-055b): la D de la Regla 4D que incumple el hallazgo; el informe de la tarea la resume en ## Regla 4D",
+          "enum": ["duplicacion", "desviacion", "diluvio", "disfraz"]
+        }
       }
     },
     "evidencia": {
diff --git a/docs/ci/revision-ia.md b/docs/ci/revision-ia.md
index 133e9451..14203324 100644
--- a/docs/ci/revision-ia.md
+++ b/docs/ci/revision-ia.md
@@ -245,7 +245,7 @@ cita como dato: lo más que consigue es citar otro informe del mismo workflow.
 Cada revisora termina su respuesta con **un único** bloque ```` ```json ````
 con la lista de sus hallazgos (`[]` si no hay). Contrato:
 [`crates/tc2/esquemas/hallazgos.schema.json`](../../crates/tc2/esquemas/hallazgos.schema.json),
-versión 2 (`$defs/respuesta` es lo que va en el bloque). Cada hallazgo:
+versión 3 (`$defs/respuesta` es lo que va en el bloque). Cada hallazgo:
 
 | Clave | Qué es |
 |---|---|
@@ -256,6 +256,7 @@ versión 2 (`$defs/respuesta` es lo que va en el bloque). Cada hallazgo:
 | `linea` | línea del **lado nuevo** del diff que vio esa revisora (contexto o añadida) |
 | `descripcion` | qué falla y por qué |
 | `evidencia` | obligatoria en **todos**, también MENOR (decisión de la persona) |
+| `regla_4d` | opcional (TASK-055b): `duplicacion`, `desviacion`, `diluvio` o `disfraz`, la D de la Regla 4D que incumple; las instrucciones piden `IMPORTANTE` como mínimo en duplicación y disfraz reales. Otro valor, `hallazgo-invalido`. El informe de la tarea la resume en `## Regla 4D` (ids de los abiertos de cada D, o `cumple`) |
 
 Evidencia mínima por tipo (`tipo` y sus campos, llenos, ninguno de otro tipo):
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-055b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055b/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/fixtures/hallazgos/diff.txt"
````

````
crates/tc2/tests/fixtures/hallazgos/diff.txt | 9 +++++++++
 1 file changed, 9 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/actualizar_cli.rs:444), `texto` (crates/tc2/src/config/claves.rs:99), `texto` (crates/tc2/src/config/claves.rs:180) y 33 mas
- `ficha` (crates/tc2/src/hallazgos/mod.rs:266) ~ `Ficha` (crates/tc2/src/situacion.rs:20), `ficha` (crates/tc2/src/situacion.rs:210), `fecha` (crates/tc2/src/tarea/modelo.rs:511)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `nombre` (crates/tc2/src/carril.rs:39): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `nombre` (crates/tc2/src/config/mod.rs:369): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/desinstalar/mod.rs:115): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/doctor/capacidades.rs:144): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `motivo` (crates/tc2/src/estimacion/real.rs:112): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `motivo` (crates/tc2/src/git/remoto.rs:64): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/hallazgos/ronda.rs:32): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `nombre` (crates/tc2/src/identidad.rs:115): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/init/mod.rs:101): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/recursos.rs:56): 100 %
- ... y 4 mas

