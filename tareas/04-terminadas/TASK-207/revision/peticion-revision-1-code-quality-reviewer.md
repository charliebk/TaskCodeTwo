# Peticion de revision — TASK-207 (ronda 1)

- Tarea: TASK-207 — el lote no integra con la verificacion en rojo
- Rama revisada: fix/task-207-el-lote-no-integra-con-la-verificacion-e
- Rama base: develop
- Commit revisado (HEAD): 89230d36a11699cd265df1b176dfa4c6dcb0a67a
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-207 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-207/tarea.md
- tareas/03-en-revision/TASK-207/planificacion/
- plugin/skills/auto/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
89230d36 chore(TASK-207): resultado y autorrevision
821b4ff1 fix(TASK-207): el lote no integra con la verificacion en rojo
cd6138a8 chore(TASK-207): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/plugin/skills/auto/SKILL.md b/plugin/skills/auto/SKILL.md
index c6c1f63b..c8ee6040 100644
--- a/plugin/skills/auto/SKILL.md
+++ b/plugin/skills/auto/SKILL.md
@@ -53,6 +53,8 @@ Para una secuencia de tareas sin preguntas (`/auto lote TASK-a..TASK-b
   delegues (`delegar=`) es sobre esa tarea, igual que arriba.
 - `accion=continuar` sin `delegar` (`crear-rama-lote`, `reservar`,
   `integrar`, una orden ejecutada o `revision-ia-pendiente`): repite.
+  Con `motivo=verificacion-pendiente` (el check `verificacion` de la tarea
+  aun corre en CI), espera unos minutos antes de repetir.
 - `etapa=final` o `etapa=fin` con `motivo=merge-pr`: el lote termino y su
   unico PR (`pr`) contra `develop` espera a la persona.
 - Cuando la persona lo mergea, una llamada mas cierra las tareas del lote
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-207/tarea.md                                                     | 44 --------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-207/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-207/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-207/tarea.md                                                      | 65 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 65 insertions(+), 44 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `estado_de_check` (crates/tc2/src/revision/mod.rs:186) ~ `estado_check` (crates/tc2/src/plataforma/gitlab.rs:591), `EstadoCheck` (crates/tc2/src/plataforma/puertas.rs:43)

