# Peticion de revision — TASK-209b (ronda 1)

- Tarea: TASK-209b — auto sin parada (parte b de TASK-209)
- Rama revisada: feature/task-209-revision-local-y-cierre-sin-puertas
- Rama base: develop
- Commit revisado (HEAD): fbb120a124667905bd5580a384da30a13a927c45
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-209b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-209b/tarea.md
- tareas/03-en-revision/TASK-209b/planificacion/
- plugin/skills/auto/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
fbb120a1 docs(TASK-209b): resultado y autorrevision
124f4567 test(TASK-209b): bucle auto en local, lector por sha y rechazo del lote
f6e2d2b6 feat(TASK-209b): auto delega la revision local y no para en sin-revisor
be521619 chore(TASK-209b): tarea en curso
ad026b25 merge(TASK-209b): develop en feature/task-209-revision-local-y-cierre-sin-puertas para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/plugin/skills/auto/SKILL.md b/plugin/skills/auto/SKILL.md
index c8ee6040..d56fc6ad 100644
--- a/plugin/skills/auto/SKILL.md
+++ b/plugin/skills/auto/SKILL.md
@@ -34,6 +34,18 @@ dice la linea. No decide ninguna fase ni ninguna parada; las decide el CLI
      mutados"`: busca el helper existente antes de crear uno, cita el
      criterio de aceptacion que motiva cada cambio y comprueba por mutacion
      cada test nuevo (rompe lo que prueba y mira que falla).
+   - `accion=continuar` y `delegar=local` (modo sin puertas,
+     `revision-ia=local`): el head de la rama esta sin revisar y no hay
+     check que esperar. Lanza un agente revisor distinto del que implemento
+     por cada skill de `revisoras`, con el modelo `modelo`, sobre el diff de
+     `worktree` contra su base y el plan de `plan`. Valida la respuesta de
+     cada uno con `tc2 hallazgos validar --respuesta <fichero> --diff
+     <diff> --revisora <skill> --salida <validados.json>`, junta el
+     veredicto con `tc2 hallazgos veredicto --salida <dir> --hallazgos
+     <validados.json...>` y guardalo con `tc2 review TASK-NNN --informe
+     <dir>` (todo fuera del repo). No toques el codigo y nunca merges: el
+     merge lo hace la persona. Despues repite: el siguiente `tc2 auto` lee
+     ese informe.
    - `accion=continuar` y `motivo=revision-ia-pendiente`: espera unos
      minutos (el check corre en CI) y repite.
    - `accion=continuar` sin `delegar`: repite.
@@ -70,6 +82,9 @@ Para una secuencia de tareas sin preguntas (`/auto lote TASK-a..TASK-b
   squash (merge commit).
 - `etapa=parar`: el lote para; dile a la persona `tarea`, `motivo` y `pr`.
   Nunca lo arregles saltandote la parada.
+- En modo sin puertas (`modo_revision: local`) el CLI no da paso al lote
+  (`etapa=parar motivo=lote-sin-modo-local`): ahi mergea la persona; lleva
+  cada tarea con `tc2 auto`.
 - El CLI rechaza el lote si el entorno trae la credencial de la persona
   (`TC2_TOKEN_PERSONA`): lanzalo en una sesion sin ella. Lanza los agentes
   sin entrada por teclado (sin stdin): nadie escribe en el lote mientras
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-209b/tarea.md                                                                        | 45 ---------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-209b/tarea.md                                                                         | 67 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 67 insertions(+), 45 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `skill_auto_delega_la_revision_local` (crates/tc2/src/auto/mod.rs:491) ~ `skill_auto_pide_la_autorrevision_al_implementador` (crates/tc2/src/auto/mod.rs:431): 88 %

