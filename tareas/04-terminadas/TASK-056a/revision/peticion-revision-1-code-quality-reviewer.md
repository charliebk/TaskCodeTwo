# Peticion de revision — TASK-056a (ronda 1)

- Tarea: TASK-056a — primitivas Git de tag y notas (parte a de TASK-056)
- Rama revisada: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
- Rama base: develop
- Commit revisado (HEAD): ab75316fa133987c003e6d91124bf8b3219a1044
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-056a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-056a/tarea.md
- tareas/03-en-revision/TASK-056a/planificacion/
- docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md

## Commits a revisar (git log develop..HEAD)

````
ab75316f docs(TASK-056a): autorrevision 4D
d37eba39 docs(TASK-056a): adenda de F1-4, sin comando hotfix y notas de release sin fichero
477e24f0 feat(TASK-056a): primitivas git ultimo_tag, notas_release y mensaje en tag_anotado
9772847c chore(TASK-056a): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
index ab6d54d6..cfb95a86 100644
--- a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
+++ b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
@@ -586,3 +586,4 @@ con su evidencia en los tests de `crates/tc2/tests/estado_*.rs`:
   `TASK-NNN/revision/revision-ia-<sha12>.json` y `.md` con la tarea
   `en-revision`; exige red y, con el mismo contenido, sale `sin-cambios`.
 - Adenda (2026-11-28, TASK-166, 4D-85): la decisión 3 dice que la PoC comprueba con una lista permitida de subcomandos y argumentos, pero el puerto `Git` (`crates/tc2/src/git/puerto.rs`) lo hace en forma mixta y esta adenda lo deja escrito. Los subcomandos van con lista permitida: solo se lanza lo que nombra `enum Subcomando` (`puerto.rs:22`). Los argumentos van con lista prohibida por subcomando (`es_prohibido_solo`, `puerto.rs:653-686`: `--force*` en todos, `push -f/-d/--delete/--mirror/--prune/--all/+/:`, `branch -f/-d/-D/-m/-M/-c/-C`, `worktree -f`, `tag -d/-f/-s/-u`, `merge --abort`, `commit --amend` y las firmas fuera de `ejecutar_firmado`, `read-tree -u/-m/--reset/--prefix`), que `es_prohibido` (`puerto.rs:642`) despliega en los grupos de opciones cortas (`push -qf` cuenta como `-q -f`) y cierra ante la duda (un valor pegado como `-mfoo` también se despliega). Las formas exactas sí son lista permitida: `update-ref` solo con `<ref> <nuevo> [<viejo>]` o `-d <ref> <viejo>` bajo `PREFIJO_REFS_PROPIAS` (`forma_de_update_ref`, `puerto.rs:624`), `pull` solo con `--ff-only` (`puerto.rs:613`) y las entradas por stdin de la adenda de TASK-127. La «lista permitida de subcomandos y argumentos» de la decisión 3 se refiere al detector de la PoC B2b (H9), no al puerto; pasar los argumentos del puerto a lista permitida es una decisión aparte, de riesgo alto para una ola de tests.
+- Adenda (2026-12-02, TASK-056, F7-3; decisión de Carlos, puntos 4 y 6 del plan de TASK-056): dos filas de la decisión cambian. **Sin comando `hotfix`**: D1a lo ponía en la superficie pública, pero un hotfix es una tarea más, `tc2 new --tipo hotfix` + `start` (que ya sale del último tag de `origin/main`, adenda de TASK-033) + `review` + `finish`, como dice la [decisión 2 de F1-3](F1-3-flujo-de-ramas-worktrees-release.md); un comando aparte duplicaría ese ciclo. La superficie queda en `start`, `review`, `finish`, `release`, `init`, `doctor`, `guardar` y `actualizar-rama`, `validar-base` lo usa solo `start` y `tag-anotado`, `release` y `finish` de un hotfix. **`notas-release` sin fichero**: la fila decía «reescribe el mismo fichero»; las notas van en la descripción del PR de release y en el mensaje del tag anotado (`tag-anotado` gana el mensaje), sin fichero en el repo, porque el fichero de notas será el CHANGELOG de TASK-057, que las consumirá. `notas-release` es de solo lectura: una línea por merge del primer padre desde el tag anterior, con el filtro de F1-3 (divergencia 1) y el título y la referencia del PR (`#N` en GitHub, `!N` en GitLab; la rama en un merge de la 0.16; el asunto en cualquier otro). El último tag lo da una sola función (`git::ultimo_tag`), la misma de `start`.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-056a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-056a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-056a/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `mergear` (crates/tc2/src/git/notas.rs:135) ~ `merge_pr` (crates/tc2/src/plataforma/github.rs:705), `merge_pr` (crates/tc2/src/plataforma/gitlab.rs:826), `merge_pr` (crates/tc2/src/plataforma/mod.rs:466) y 3 mas
- `rama_con_commit` (crates/tc2/src/git/notas.rs:141) ~ `rama_con_commit` (crates/tc2/tests/plataforma_e2e.rs:101)

