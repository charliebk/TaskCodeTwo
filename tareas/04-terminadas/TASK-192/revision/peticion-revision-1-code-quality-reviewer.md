# Peticion de revision — TASK-192 (ronda 1)

- Tarea: TASK-192 — Hooks desactivados de verdad en Windows: core.hooksPath sin /dev/null (F9-6 N3)
- Rama revisada: fix/task-192-hooks-desactivados-de-verdad-en-windows
- Rama base: develop
- Commit revisado (HEAD): ff736919805cbcad365f42d9e9772d4f1864222c
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-192 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-192/tarea.md
- tareas/03-en-revision/TASK-192/planificacion/
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md

## Commits a revisar (git log develop..HEAD)

````
ff736919 chore(TASK-192): autorrevision
67e7a15d fix(TASK-192): core.hooksPath bajo un fichero que existe (N3)
650725eb chore(TASK-192): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index 6e10cbf8..7908e4c8 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -975,3 +975,25 @@ en la adenda TASK-191 de F1-13). Caso SEG-11 del catálogo
 `tests/fixtures/inyeccion/casos.json`, superficie `credenciales`. Riesgo
 residual: un host de `origin` comprometido recibe los tokens (es la propia
 plataforma).
+
+## Adenda (TASK-192) — `core.hooksPath` bajo un fichero
+
+Completa la adenda F9-5 (TASK-067a, «ningún git de `tc2` ejecuta hooks»).
+N3 de la auditoría externa: en Windows, `core.hooksPath=/dev/null` no es un
+fichero y `git rev-parse --git-path hooks/pre-commit` lo resuelve en la raíz
+de la unidad (`C:\dev\null\pre-commit`), una carpeta que cualquier usuario
+autenticado puede crear. Ahora el valor es un **fichero** que ya existe, y
+bajo él no puede haber ningún hook: el propio ejecutable de `tc2` (si no se
+sabe, `%SystemRoot%\System32\ntdll.dll`). Fuera de Windows sigue
+`/dev/null`, que allí es un fichero.
+
+Lo que se comprobó (Git 2.56.0.windows.4): con `/dev/null` y con `\dev\null`
+git **no** ejecutó un `pre-commit` puesto en `X:\dev\null` (unidad de
+`subst`); con la ruta completa `X:\dev\null`, sí. El ataque de N3 no se
+reprodujo en esa versión, y la auditoría tampoco lo ejecutó (usó una ruta
+análoga). El cambio se queda como defensa en profundidad: no depende de cómo
+resuelva cada versión de git una ruta sin unidad. Tests:
+`git::puerto::tests::los_hooks_se_buscan_bajo_un_fichero` y
+`tests/git_binario.rs::un_hook_en_la_raiz_de_la_unidad_no_corre_con_guardar`
+(Windows, con `subst`).
+
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-192/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-192/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-192/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

