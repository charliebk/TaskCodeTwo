# Peticion de revision — TASK-166 (ronda 1)

- Tarea: TASK-166 — Regla 4D: Tests que no prueban
- Rama revisada: fix/task-166-regla-4d-tests-que-no-prueban
- Rama base: develop
- Commit revisado (HEAD): a06883c178883f686d5f510eebcaae7ae4528f43
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-166 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-166/tarea.md
- tareas/03-en-revision/TASK-166/planificacion/
- docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md

## Commits a revisar (git log develop..HEAD)

````
a06883c chore(TASK-166): resultado y autorrevision
89601fd fix(TASK-166): arrastre MEN-1 de TASK-162 sin expect_err por clippy
6ad0d40 fix(TASK-166): formato de 4D-81 y 4D-82 (cargo fmt)
ea4a848 fix(TASK-166): arrastre MEN-1 de TASK-162 tests de tablero, tabla de modelo y modo congelado
986090a fix(TASK-166): 4D-85 adenda al ADR F1-4 sobre lista prohibida de argumentos
9191280 fix(TASK-166): 4D-84 la lista hostil de INY-13 cubre HTML, emoji y tabla
bc0ae81 fix(TASK-166): 4D-83 cada ruta hostil llega al diff con su contenido
b5170c9 fix(TASK-166): 4D-82 la guarda de i18n ve Err(format!), .con con literal y externo
c8ee1d5 fix(TASK-166): 4D-81 casos de target y protocolo en el binario nuevo
c6f985d chore(TASK-166): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
index 0d02c43..9d2036e 100644
--- a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
+++ b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
@@ -582,3 +582,4 @@ con su evidencia en los tests de `crates/tc2/tests/estado_*.rs`:
   de estado la operación `revision-guardar`, que publica
   `TASK-NNN/revision/revision-ia-<sha12>.json` y `.md` con la tarea
   `en-revision`; exige red y, con el mismo contenido, sale `sin-cambios`.
+- Adenda (2026-11-28, TASK-166, 4D-85): la decisión 3 dice que la PoC comprueba con una lista permitida de subcomandos y argumentos, pero el puerto `Git` (`crates/tc2/src/git/puerto.rs`) lo hace en forma mixta y esta adenda lo deja escrito. Los subcomandos van con lista permitida: solo se lanza lo que nombra `enum Subcomando` (`puerto.rs:22`). Los argumentos van con lista prohibida por subcomando (`es_prohibido_solo`, `puerto.rs:653-686`: `--force*` en todos, `push -f/-d/--delete/--mirror/--prune/--all/+/:`, `branch -f/-d/-D/-m/-M/-c/-C`, `worktree -f`, `tag -d/-f/-s/-u`, `merge --abort`, `commit --amend` y las firmas fuera de `ejecutar_firmado`, `read-tree -u/-m/--reset/--prefix`), que `es_prohibido` (`puerto.rs:642`) despliega en los grupos de opciones cortas (`push -qf` cuenta como `-q -f`) y cierra ante la duda (un valor pegado como `-mfoo` también se despliega). Las formas exactas sí son lista permitida: `update-ref` solo con `<ref> <nuevo> [<viejo>]` o `-d <ref> <viejo>` bajo `PREFIJO_REFS_PROPIAS` (`forma_de_update_ref`, `puerto.rs:624`) y las entradas por stdin de la adenda de TASK-127. La «lista permitida de subcomandos y argumentos» de la decisión 3 se refiere al detector de la PoC B2b (H9), no al puerto; pasar los argumentos del puerto a lista permitida es una decisión aparte, de riesgo alto para una ola de tests.
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-166/tarea.md                                                     |  47 ------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-166/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-166/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-166/tarea.md                                                      | 159 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 159 insertions(+), 47 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

