# Peticion de revision — TASK-090c (ronda 1)

- Tarea: TASK-090c — metricas finales del lote (parte c de TASK-090)
- Rama revisada: feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de
- Rama base: develop
- Commit revisado (HEAD): 1a09530c8e6f6edbb5159d5f8e1572e788514226
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-090c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-090c/tarea.md
- tareas/03-en-revision/TASK-090c/planificacion/
- plugin/skills/auto/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
1a09530c chore(TASK-090c): autorrevision
9b14c24d test(TASK-090c): la rechazada primero en el orden
1beb4fdd feat(TASK-090c): metricas finales del lote y cierre en la etapa fin
ee5cf5ce chore(TASK-090c): tarea en curso
14a31af4 merge(TASK-090c): develop en feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/plugin/skills/auto/SKILL.md b/plugin/skills/auto/SKILL.md
index 451a1cbb..a8f06aef 100644
--- a/plugin/skills/auto/SKILL.md
+++ b/plugin/skills/auto/SKILL.md
@@ -54,6 +54,11 @@ Para una secuencia de tareas sin preguntas (`/auto lote TASK-a..TASK-b
   `integrar`, una orden ejecutada o `revision-ia-pendiente`): repite.
 - `etapa=final` o `etapa=fin` con `motivo=merge-pr`: el lote termino y su
   unico PR (`pr`) contra `develop` espera a la persona.
+- Cuando la persona lo mergea, una llamada mas cierra las tareas del lote
+  (`etapa=fin` con `cerradas=`), como `finish`: cada una tiene que tener
+  rellena su `## Resultado`. Las que no puede cerrar salen en
+  `sin-cerrar=<id>:<motivo>`; dile a la persona el motivo y, cuando lo
+  arregle, repite la llamada.
 - `etapa=parar`: el lote para; dile a la persona `tarea`, `motivo` y `pr`.
   Nunca lo arregles saltandote la parada.
 - El CLI rechaza el lote si el entorno trae la credencial de la persona
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-090c/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-090c/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-090c/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `fase` (crates/tc2/src/lote/informe.rs:505) ~ `fase` (crates/tc2/src/auto/fase.rs:33), `fase` (crates/tc2/src/auto/mod.rs:330), `Fase` (crates/tc2/src/carril.rs:163) y 5 mas
- `fin` (crates/tc2/src/lote/mod.rs:992) ~ `fin` (crates/tc2/src/progreso/lote.rs:189), `Fin` (crates/tc2/src/verificacion/ejecutar.rs:295)
- `calibracion_de` (crates/tc2/src/metricas/agregado.rs:78) ~ `Calibracion` (crates/tc2/src/metricas/agregado.rs:46), `calibracion` (crates/tc2/src/metricas/agregado.rs:59)

