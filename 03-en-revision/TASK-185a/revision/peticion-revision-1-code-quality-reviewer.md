# Peticion de revision — TASK-185a (ronda 1)

- Tarea: TASK-185a — `## Modelos` y la orden `tc2 modelos` (parte a de TASK-185)
- Rama revisada: feature/task-185-columna-modelo-en-coste-para-medir-el-mo
- Rama base: develop
- Commit revisado (HEAD): 21dabab3899d494db25158ce74563bacc3053a7b
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-185a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-185a/tarea.md
- tareas/03-en-revision/TASK-185a/planificacion/
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
21dabab3 chore(TASK-185a): autorrevision
0380bfc8 docs(TASK-185a): referencia con tc2 modelos
024a3627 feat(TASK-185a): tc2 modelos anota el modelo de cada fuente de ## Coste
91cac15f feat(TASK-185a): modelo de una transcripcion y transcripcion de un subagente
be6998fb feat(TASK-185a): seccion ## Modelos en tarea.md
0abb9616 chore(TASK-185a): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 10; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index d5070a49..43ca9123 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -30,6 +30,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 | [`liberar`](#liberar) | Releases an assigned task so someone else can take it. |
 | [`lote`](#lote) | Chains several tasks in automatic mode with a token or time budget. |
 | [`metricas`](#metricas) | Measures time per phase, rounds, findings and tokens per task and per version. |
+| [`modelos`](#modelos) | Records in ## Modelos the model each agent and session of ## Coste used, read from its transcript. |
 | [`new`](#new) | Creates a task with its title, goal and criteria. |
 | [`next`](#next) | Says which task is ready to start, by dependencies and priority. |
 | [`pausa`](#pausa) | Pauses a task in progress and saves a note to resume it. |
@@ -239,6 +240,14 @@ Measures time per phase, rounds, findings and tokens per task and per version.
 tc2 metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta YYYY-MM-DD] [--repo DIR]...
 ```
 
+## modelos
+
+Records in ## Modelos the model each agent and session of ## Coste used, read from its transcript.
+
+```text
+tc2 modelos [--json] TASK-NNN
+```
+
 ## new
 
 Creates a task with its title, goal and criteria.
diff --git a/docs/referencia.md b/docs/referencia.md
index 50a28cf8..71ec1e8c 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -30,6 +30,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 | [`liberar`](#liberar) | Suelta una tarea asignada para que otra persona pueda tomarla. |
 | [`lote`](#lote) | Encadena varias tareas en modo automatico con un presupuesto de tokens o de tiempo. |
 | [`metricas`](#metricas) | Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version. |
+| [`modelos`](#modelos) | Anota en ## Modelos el modelo que uso cada agente y sesion de ## Coste, leido de su transcripcion. |
 | [`new`](#new) | Da de alta una tarea con su titulo, objetivo y criterios. |
 | [`next`](#next) | Dice que tarea esta lista para empezar, por dependencias y prioridad. |
 | [`pausa`](#pausa) | Pausa una tarea en curso y guarda una nota para retomarla. |
@@ -239,6 +240,14 @@ Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version.
 tc2 metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta AAAA-MM-DD] [--repo DIR]...
 ```
 
+## modelos
+
+Anota en ## Modelos el modelo que uso cada agente y sesion de ## Coste, leido de su transcripcion.
+
+```text
+tc2 modelos [--json] TASK-NNN
+```
+
 ## new
 
 Da de alta una tarea con su titulo, objetivo y criterios.
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/peticion-unificador-1.md              | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/plan-final.md                                    | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/tarea.md                                                       | 9 ++++++++-
 7 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `nueva` (crates/tc2/src/ciclo/modelos.rs:73) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/autorrevision.rs:36) y 67 mas
- `nombre` (crates/tc2/src/ciclo/modelos.rs:82) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 57 mas
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225) y 37 mas
- `exige_red` (crates/tc2/src/ciclo/modelos.rs:96) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:59), `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:166) y 36 mas
- `aplicar` (crates/tc2/src/ciclo/modelos.rs:102) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/autorrevision.rs:65) y 40 mas
- `tarea` (crates/tc2/src/ciclo/modelos.rs:134) ~ `tarea` (crates/tc2/src/ciclo/operacion.rs:123), `tarea` (crates/tc2/src/lote/mod.rs:883), `tarea` (crates/tc2/src/lote/planificar.rs:143) y 10 mas
- `linea` (crates/tc2/src/ciclo/modelos.rs:153) ~ `linea` (crates/tc2/src/auto/mod.rs:108), `linea` (crates/tc2/src/contrato.rs:153), `linea` (crates/tc2/src/desinstalar/mod.rs:214) y 20 mas
- `anotar` (crates/tc2/src/ciclo/modelos.rs:194) ~ `anotar` (crates/tc2/src/ciclo/autorrevision.rs:125), `anotar` (crates/tc2/src/estado/frescura.rs:323), `Anotar` (crates/tc2/src/lote/diario.rs:373) y 6 mas
- `modelos` (crates/tc2/src/tarea/modelos.rs:43) ~ `modelo` (crates/tc2/src/plataforma/puertas.rs:199), `modelo` (crates/tc2/src/seleccion/tabla.rs:258), `modelo` (crates/tc2/tests/plataforma.rs:19) y 3 mas
- `cuerpo` (crates/tc2/src/tarea/modelos.rs:129) ~ `cuerpo` (crates/tc2/src/plataforma/operaciones.rs:508), `cuerpo` (crates/tc2/src/referencia.rs:38), `Cuerpo` (crates/tc2/src/tarea/cuerpo.rs:61) y 1 mas
- `mapa` (crates/tc2/src/tarea/modelos.rs:142) ~ `mapa` (xtask/src/workflows.rs:148)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49): 100 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/ciclo/resultado.rs:63): 100 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:155): 93 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:507): 93 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/toma/operacion.rs:140): 93 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:361): 92 %
- `modelo_valido` (crates/tc2/src/tarea/modelos.rs:33) ~ `nombre_valido` (crates/tc2/src/importar/fichero.rs:138): 86 %

