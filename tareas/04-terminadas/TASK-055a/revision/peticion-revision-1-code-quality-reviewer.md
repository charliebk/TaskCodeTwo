# Peticion de revision — TASK-055a (ronda 1)

- Tarea: TASK-055a — Resultado obligatorio en finish y autorrevision en la peticion de implementacion (parte a de TASK-055)
- Rama revisada: feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea
- Rama base: develop
- Commit revisado (HEAD): 9ee531e6b60ae42c271a6ee70014d3905a0f4552
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-055a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-055a/tarea.md
- tareas/03-en-revision/TASK-055a/planificacion/
- plugin/skills/auto/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
9ee531e6 docs(TASK-055a): constancia de autorrevision
f26fe9a9 docs(TASK-055a): autorrevision 4D
ae586c38 feat(TASK-055a): la skill auto pide la autorrevision 4D al implementador
bb239b92 test(TASK-055a): finish sin Resultado relleno rechaza sin merge
f50849a5 feat(TASK-055a): finish exige el Resultado relleno
13954222 chore(TASK-055a): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/plugin/skills/auto/SKILL.md b/plugin/skills/auto/SKILL.md
index 39b557f9..a433e3e9 100644
--- a/plugin/skills/auto/SKILL.md
+++ b/plugin/skills/auto/SKILL.md
@@ -24,6 +24,11 @@ dice la linea. No decide ninguna fase ni ninguna parada; las decide el CLI
      implementa (o corrige lo de `informe`) en `worktree`, con el modelo
      `modelo`, y haz commit de tus ficheros con `tc2 guardar`. Nunca
      `git add -A`: un worktree con cambios sin guardar para el bucle.
+     Antes de pedir la revision (la lanza el siguiente `tc2 auto`), haz la
+     autorrevision de la Regla 4D y anotala en `## Autorrevision` de
+     `tarea.md`: busca el helper existente antes de crear uno, cita el
+     criterio de aceptacion que motiva cada cambio y comprueba por mutacion
+     cada test nuevo (rompe lo que prueba y mira que falla).
    - `accion=continuar` y `motivo=revision-ia-pendiente`: espera unos
      minutos (el check corre en CI) y repite.
    - `accion=continuar` sin `delegar`: repite.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-055a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055a/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

