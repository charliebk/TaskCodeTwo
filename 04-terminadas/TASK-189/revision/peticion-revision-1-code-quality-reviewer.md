# Peticion de revision — TASK-189 (ronda 1)

- Tarea: TASK-189 — Hooks del proyecto en tc2 guardar y en los push de codigo
- Rama revisada: feature/task-189-hooks-del-proyecto-en-tc2-guardar-y-en-l
- Rama base: develop
- Commit revisado (HEAD): a097daa1042717122c6d09909cad0ba302b8a61b
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-189 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-189/tarea.md
- tareas/03-en-revision/TASK-189/planificacion/
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md

## Commits a revisar (git log develop..HEAD)

````
a097daa1 chore(TASK-189): autorrevision
1829f0ee feat(TASK-189): hooks del proyecto en guardar y en el push de la rama
816138b8 chore(TASK-189): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index e2d7e220..b35883cc 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -1000,3 +1000,28 @@ resuelva cada versión de git una ruta sin unidad. Tests:
 `/dev/null`; el segundo es un control de no regresión (rojo si `tc2`
 apuntara los hooks a la raíz de su unidad).
 
+## Adenda (TASK-189) — hooks del proyecto en `guardar` y en el push de código
+
+Decisión de Carlos (2026-12-13): **sí**, los hooks del proyecto vuelven, y
+solo en `tc2 guardar` (también el guardado de `pausa`) y en el push de la
+rama de la tarea (`push` de `pausa` y `reanudar`, y la publicación de
+`actualizar-rama`). Motivo: son las operaciones que equivalen al propio git
+de la persona; sin ellas no corrían su pre-commit de lint ni el pre-push de
+Git LFS, y un repo con LFS subía punteros sin objetos.
+
+Límites, para no reabrir F9-5:
+
+- Solo `commit` y `push`, y solo mientras dura esa operación (guardia
+  `Git::hooks_de_la_persona`). Crear o quitar worktrees, `fetch`, la rama de
+  estado, las aprobaciones, los tags y el resto de subcomandos siguen con el
+  `core.hooksPath` de la adenda TASK-192.
+- Un puerto con el entorno del agente (`Git::derivado`: el push de `review`
+  y de `lote`, con el token del bot) no ejecuta nunca hooks: un hook
+  versionado por un PR no ve ese token.
+- Un hook que falla hace fallar `guardar` o el push, como en el git de la
+  persona.
+
+Tests: `git::puerto::tests::los_hooks_de_la_persona_solo_en_commit_y_push` y
+`tests/git_push.rs::guardar_y_push_corren_los_hooks_del_proyecto`;
+`tests/seguridad.rs` (SEG-05) sigue en verde.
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
tareas/{01-en-diseno => 02-en-curso}/TASK-189/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-189/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-189/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `drop` (crates/tc2/src/git/puerto.rs:354) ~ `drop` (crates/tc2/src/actualizar_cli.rs:612), `drop` (crates/tc2/src/descarga.rs:450), `drop` (crates/tc2/src/git/estado.rs:272) y 6 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `HooksDeLaPersona` (crates/tc2/src/git/puerto.rs:348) ~ `hooks_de_la_persona` (crates/tc2/src/git/puerto.rs:430)

