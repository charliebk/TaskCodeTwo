# Peticion de revision — TASK-170a (ronda 1)

- Tarea: TASK-170a — reutilizacion obligatoria en approve (parte a de TASK-170)
- Rama revisada: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
- Rama base: develop
- Commit revisado (HEAD): 7ffac94c809e847397a9aaf70dc7e3f65cf4f26a
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-170a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-170a/tarea.md
- tareas/03-en-revision/TASK-170a/planificacion/
- plugin/skills/auto/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
7ffac94c docs(TASK-170a): autorrevision 4D
e3a242bb feat(TASK-170a): approve exige la seccion Reutilizacion (Regla 4D)
6cbcf2ac chore(TASK-170a): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/plugin/skills/auto/SKILL.md b/plugin/skills/auto/SKILL.md
index a433e3e9..451a1cbb 100644
--- a/plugin/skills/auto/SKILL.md
+++ b/plugin/skills/auto/SKILL.md
@@ -24,7 +24,11 @@ dice la linea. No decide ninguna fase ni ninguna parada; las decide el CLI
      implementa (o corrige lo de `informe`) en `worktree`, con el modelo
      `modelo`, y haz commit de tus ficheros con `tc2 guardar`. Nunca
      `git add -A`: un worktree con cambios sin guardar para el bucle.
-     Antes de pedir la revision (la lanza el siguiente `tc2 auto`), haz la
+     Antes de crear una funcion, un script o un bloque de config, busca
+     todos los usos de lo que vas a hacer y el helper existente que ya lo
+     hace (el que cita `## Reutilizacion (Regla 4D)` del plan), y
+     reutilizalo o extiendelo; prohibido copiarlo con pequenas
+     diferencias. Antes de pedir la revision (la lanza el siguiente `tc2 auto`), haz la
      autorrevision de la Regla 4D y anotala en `## Autorrevision` de
      `tarea.md`: busca el helper existente antes de crear uno, cita el
      criterio de aceptacion que motiva cada cambio y comprueba por mutacion
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/tarea.md                                                       | 10 +++++++++-
 7 files changed, 9 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `plan_ok` (crates/tc2/src/plan/aprobar.rs:600) ~ `plano` (crates/tc2/src/dato.rs:54)

