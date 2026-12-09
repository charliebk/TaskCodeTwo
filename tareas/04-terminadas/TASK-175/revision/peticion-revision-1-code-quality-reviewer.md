# Peticion de revision — TASK-175 (ronda 1)

- Tarea: TASK-175 — orden que escriba la Autorrevision en la rama de estado
- Rama revisada: feature/task-175-orden-que-escriba-la-autorrevision-en-la
- Rama base: develop
- Commit revisado (HEAD): 1ebdb8f02758ea8e82939478cddfde2414cd2ec4
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-175 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-175/tarea.md
- tareas/03-en-revision/TASK-175/planificacion/
- docs/referencia.en.md
- docs/referencia.md
- plugin/skills/auto/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
1ebdb8f0 chore(TASK-175): autorrevision
92c366bd refactor(TASK-175): linea_4d sin la comprobacion redundante
d2295ae3 feat(TASK-175): tc2 autorrevision anota la linea 4D en la rama de estado
4ead12cf chore(TASK-175): tarea en curso
````

## Diff de tu dominio (3 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index a45bbb7b..b0b122ec 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -10,6 +10,7 @@ All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To
 | [`actualizar-rama`](#actualizar-rama) | Brings the new changes of its base into the task branch. |
 | [`approve`](#approve) | Approves the plan of a task or asks for changes; also approves a milestone. |
 | [`auto`](#auto) | Takes a task through its whole cycle in automatic mode, stopping at the human gates. |
+| [`autorrevision`](#autorrevision) | Adds a 4D self-review line to ## Autorrevision of a task in progress or under review. |
 | [`ayuda`](#ayuda) | Lists the tc2 commands or explains one; it is the same as docs/referencia.en.md. |
 | [`board`](#board) | Shows the task board by state. |
 | [`compatible`](#compatible) | Says whether this tc2 supports a range of protocol versions. |
@@ -77,6 +78,14 @@ Takes a task through its whole cycle in automatic mode, stopping at the human ga
 tc2 auto [--json] TASK-NNN
 ```
 
+## autorrevision
+
+Adds a 4D self-review line to ## Autorrevision of a task in progress or under review.
+
+```text
+tc2 autorrevision [--json] TASK-NNN <4D line>
+```
+
 ## ayuda
 
 Lists the tc2 commands or explains one; it is the same as docs/referencia.en.md.
diff --git a/docs/referencia.md b/docs/referencia.md
index ee3671d4..b17eda96 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -10,6 +10,7 @@ Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para
 | [`actualizar-rama`](#actualizar-rama) | Trae a la rama de la tarea lo nuevo de su base. |
 | [`approve`](#approve) | Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito. |
 | [`auto`](#auto) | Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas. |
+| [`autorrevision`](#autorrevision) | Anota una linea de la autorrevision 4D en ## Autorrevision de una tarea en curso o en revision. |
 | [`ayuda`](#ayuda) | Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md. |
 | [`board`](#board) | Muestra el tablero de tareas por estado. |
 | [`compatible`](#compatible) | Dice si este tc2 admite un rango de versiones del protocolo. |
@@ -77,6 +78,14 @@ Lleva una tarea por su ciclo entero en modo automatico y para en las puertas hum
 tc2 auto [--json] TASK-NNN
 ```
 
+## autorrevision
+
+Anota una linea de la autorrevision 4D en ## Autorrevision de una tarea en curso o en revision.
+
+```text
+tc2 autorrevision [--json] TASK-NNN <linea 4D>
+```
+
 ## ayuda
 
 Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md.
diff --git a/plugin/skills/auto/SKILL.md b/plugin/skills/auto/SKILL.md
index ceaebc0a..c6c1f63b 100644
--- a/plugin/skills/auto/SKILL.md
+++ b/plugin/skills/auto/SKILL.md
@@ -30,7 +30,8 @@ dice la linea. No decide ninguna fase ni ninguna parada; las decide el CLI
      reutilizalo o extiendelo; prohibido copiarlo con pequenas
      diferencias. Antes de pedir la revision (la lanza el siguiente `tc2 auto`), haz la
      autorrevision de la Regla 4D y anotala en `## Autorrevision` de
-     `tarea.md`: busca el helper existente antes de crear uno, cita el
+     `tarea.md` con `tc2 autorrevision TASK-NNN "- 4D — <sha>: ... N tests
+     mutados"`: busca el helper existente antes de crear uno, cita el
      criterio de aceptacion que motiva cada cambio y comprueba por mutacion
      cada test nuevo (rompe lo que prueba y mira que falla).
    - `accion=continuar` y `motivo=revision-ia-pendiente`: espera unos
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-175/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-175/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-175/tarea.md                                          | 6 +++++-
 3 files changed, 5 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `nueva` (crates/tc2/src/ciclo/autorrevision.rs:36) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 66 mas
- `nombre` (crates/tc2/src/ciclo/autorrevision.rs:45) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 56 mas
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225), `anotacion` (crates/tc2/src/ciclo/liberar.rs:302) y 36 mas
- `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:59) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/liberar.rs:229), `exige_red` (crates/tc2/src/ciclo/liberar.rs:312) y 34 mas
- `aplicar` (crates/tc2/src/ciclo/autorrevision.rs:65) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234) y 39 mas
- `anotar` (crates/tc2/src/ciclo/autorrevision.rs:134) ~ `anotar` (crates/tc2/src/estado/frescura.rs:323), `Anotar` (crates/tc2/src/lote/diario.rs:373), `anotar` (crates/tc2/src/lote/mod.rs:774) y 5 mas
- `motivo` (crates/tc2/src/ciclo/autorrevision.rs:138) ~ `motivo` (crates/tc2/src/ciclo/resultado.rs:132), `Motivo` (crates/tc2/src/config/mod.rs:360), `motivo` (crates/tc2/src/desinstalar/texto.rs:40) y 14 mas
- `una` (crates/tc2/src/ciclo/autorrevision.rs:145) ~ `una` (crates/tc2/src/config/mod.rs:414), `una` (crates/tc2/src/hallazgos/mod.rs:2099), `una` (crates/tc2/src/hallazgos/orden.rs:131)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/ciclo/resultado.rs:63): 100 %
- `anotar` (crates/tc2/src/ciclo/autorrevision.rs:134) ~ `poner` (crates/tc2/src/ciclo/resultado.rs:128): 100 %
- `motivo` (crates/tc2/src/ciclo/autorrevision.rs:138) ~ `motivo` (crates/tc2/src/ciclo/resultado.rs:132): 100 %
- `nueva` (crates/tc2/src/ciclo/autorrevision.rs:36) ~ `nueva` (crates/tc2/src/ciclo/operacion.rs:205): 93 %
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:155): 93 %
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:507): 93 %
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/toma/operacion.rs:140): 93 %
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:361): 92 %

