# Peticion de revision — TASK-057b (ronda 1)

- Tarea: TASK-057b — hotfix, convergencia y adendas de ADR (parte b de TASK-057)
- Rama revisada: feature/task-057-f7-4-changelog-generado-al-publicar-no-e
- Rama base: develop
- Commit revisado (HEAD): 2748f86d7fe6261bfb98dea40be881be4027ad3f
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-057b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-057b/tarea.md
- tareas/03-en-revision/TASK-057b/planificacion/
- docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md
- docs/adr/F1-11-extensiones-declaradas.md
- docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md

## Commits a revisar (git log develop..HEAD)

````
2748f86d docs(TASK-057b): autorrevision 4D
e60363c9 docs(TASK-057b): adendas de CHANGELOG.md en F1-1, F1-4 y F1-11
b039e68f test(TASK-057b): CHANGELOG tras hotfix, convergencia y release posterior
e6c88130 feat(TASK-057b): el hotfix de finish publica su seccion del CHANGELOG
95c816d7 chore(TASK-057b): tarea en curso
cf4c49cf merge(TASK-057b): develop en feature/task-057-f7-4-changelog-generado-al-publicar-no-e para seguir con la parte
````

## Diff de tu dominio (3 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md b/docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md
index 3eafe1e6..1caafa83 100644
--- a/docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md
+++ b/docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md
@@ -191,3 +191,23 @@ anterior a 2.56 en general (lo anota F1-4). Además:
 - `tareas/` se añade a `info/exclude` del clon para que el worktree
   principal no la vea como sin seguimiento; el `.gitignore` de las ramas de
   código lo pone F3-1.
+
+## Adenda (F7-4, TASK-057) — la rama de estado gana CHANGELOG.md
+
+2026-12-02. La decisión 3 deja en la raíz de la rama de estado solo el
+`ROADMAP.md`; desde TASK-057 vive a su lado un `CHANGELOG.md` que tampoco
+toca ninguna tarea ni ninguna rama de código (el árbol de `main` sigue
+siendo el de `develop`):
+
+- Lo escriben solo quienes publican: `tc2 release` tras poner el tag y el
+  `finish` de un hotfix entre su tag de parche y la vuelta a `develop`, por
+  el punto único de escritura (`release::changelog::publicar`), con las
+  mismas líneas que el mensaje del tag. Un `finish` normal no lo toca.
+- Cada release es una sección `## vX.Y.Z (AAAA-MM-DD)` con una línea
+  `- <nota>` por merge, puesta encima de la anterior; las demás quedan
+  intactas byte a byte. Repetir no la duplica (`changelog=sin-cambios`).
+- Con el tag ya publicado y sin su sección, `release` la escribe y sale
+  `ok` con `changelog=escrito`.
+- Como `ROADMAP.md`, nunca se mergea ni se edita a mano, el lector de
+  tareas lo ignora y un derivado no puede declararlo en `escribe` (adenda
+  de TASK-057 en F1-11).
diff --git a/docs/adr/F1-11-extensiones-declaradas.md b/docs/adr/F1-11-extensiones-declaradas.md
index 317b8305..5a8a432e 100644
--- a/docs/adr/F1-11-extensiones-declaradas.md
+++ b/docs/adr/F1-11-extensiones-declaradas.md
@@ -7,6 +7,7 @@
 - Decide: Carlos, con la consigna «la opción recomendada» (D1a, D2a, D3a, D4a, D5a y D6a del plan de TASK-012, y las correcciones de la revisión 1), «no trocear», la restricción de que el plugin sea **eficiente y con ventajas medibles** y prefiera **comandos deterministas** a hooks, y la decisión del 2026-11-14: «todo lo que hace funcionar al plugin 2 debe estar en su repo y debe ser generalista; al actualizar a la 2 hay que quitar los parches que se aplicaron para mejorar la 0.16 dentro del repo»
 - Adenda (2026-11-16, TASK-116): la rama de estado, el cerrojo, las refs propias y la carpeta de worktrees que nombra este ADR se leen con los nombres de la [adenda de TASK-116 en F1-12](F1-12-actualizacion-entre-versiones.md#adenda-de-task-116-2026-11-16-todos-los-nombres-de-la-huella)
 - Adenda (2026-11-17, TASK-081, F3-10): el tope de claves de primer nivel sube a 13 con `dias_sin_actividad`; ver [la adenda del final](#adenda-f3-10-task-081--tope-de-13-claves-y-dias_sin_actividad)
+- Adenda (2026-12-02, TASK-057, F7-4): `tareas/CHANGELOG.md` pasa a ser una ruta reservada de `derivados[].escribe`, como `tareas/ROADMAP.md`: lo escriben solo `tc2 release` y el `finish` de un hotfix (adenda de TASK-057 en [F1-1](F1-1-carpeta-fija-y-rama-de-estado.md)) y un derivado no puede declararlo
 
 ## Contexto
 
@@ -563,7 +564,7 @@ workflow de TaskCode en cada PR (F5-1).
    | `derivados` | lista | comandos que `taskctl` ejecuta en las transiciones y que el check `estado` repite en el PR | lista de mapas |
    | `derivados[].comando` | orden | qué ejecuta | como `verificacion.comando` |
    | `derivados[].tipo` | `genera` o `comprueba` | si escribe ficheros o solo comprueba | uno de los dos |
-   | `derivados[].escribe` | rutas | lo único que un `genera` puede escribir, siempre bajo `tareas/` | obligatoria en `genera`, prohibida en `comprueba`; se **normaliza** antes de comparar (segmentos `.` y vacíos, `..` resuelto, sin `\`, `:`, comodines, caracteres de control ni nombres reservados de Windows); bajo `tareas/` y nunca `tareas/` entera ni `.git`; las reservadas (`tareas/ROADMAP.md`, `tareas/TASK-NNN/`) se comparan **sin distinguir mayúsculas**; en ejecución, no se acepta una ruta ignorada en la rama de estado, ni una que pase por un enlace simbólico o una unión, ni una cuyo destino real salga de `tareas/` |
+   | `derivados[].escribe` | rutas | lo único que un `genera` puede escribir, siempre bajo `tareas/` | obligatoria en `genera`, prohibida en `comprueba`; se **normaliza** antes de comparar (segmentos `.` y vacíos, `..` resuelto, sin `\`, `:`, comodines, caracteres de control ni nombres reservados de Windows); bajo `tareas/` y nunca `tareas/` entera ni `.git`; las reservadas (`tareas/ROADMAP.md`, `tareas/CHANGELOG.md`, `tareas/TASK-NNN/`) se comparan **sin distinguir mayúsculas**; en ejecución, no se acepta una ruta ignorada en la rama de estado, ni una que pase por un enlace simbólico o una unión, ni una cuyo destino real salga de `tareas/` |
    | `derivados[].fases` | lista | en qué transiciones corre (por defecto, en todas) | subconjunto no vacío de las fases de `taskctl` |
    | `derivados[].timeout` | segundos | tiempo máximo (por defecto 60, como `timeout_sincronizacion`) | entero de 1 a 600 |
    | `confianza_incluye` | globs | ficheros que la huella de confianza suma al cierre de cada orden (F1-8 dec. 5) | sin negación, rutas absolutas ni `..`, y nunca todo el árbol (`**`, `*`) |
diff --git a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
index e412bdc3..1014e726 100644
--- a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
+++ b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
@@ -408,7 +408,7 @@ para esta PoC: **no verificado** en la plataforma.
    | `actualizar-principal` | `finish`, `release` | `pull --ff-only` de `develop`; al día → `sin-cambios` |
    | `localizar-principal` | todo comando lanzado desde un worktree | lectura (primera entrada de `worktree list --porcelain`, F1-3) |
    | `tag-anotado` | `release`, `finish` de `hotfix` | compara el commit pedido con el del tag local (`refs/tags/<t>^{commit}`, aunque no esté publicado) y con el remoto (anotado o ligero); mismo commit → `sin-cambios`; en otro commit, local o remoto → 3 sin publicar nada (B1) |
-   | `notas-release` | `release` | sin fichero: notas en la descripcion del PR y en el mensaje del tag (adenda 2026-12-02); filtro de F1-3; tambien en `finish` de un hotfix |
+   | `notas-release` | `release` | sin fichero: notas en la descripcion del PR y en el mensaje del tag (adenda 2026-12-02); filtro de F1-3; tambien en `finish` de un hotfix; las mismas lineas van al `CHANGELOG.md` de la rama de estado (adenda 2026-12-02, TASK-057) |
    | `diff-tarea` | `review`; lectura del agente | lectura; la base la calcula el CLI (`merge-base` con la base de la rama); en el caso normal, resumen de una línea; el diff completo solo a petición |
    | `abrir-pr` | `review` | plataforma; devuelve el PR que haya (no verificado) |
    | `estado-puertas` | `review`, `finish` | plataforma; lectura (no verificado) |
@@ -587,3 +587,4 @@ con su evidencia en los tests de `crates/tc2/tests/estado_*.rs`:
   `en-revision`; exige red y, con el mismo contenido, sale `sin-cambios`.
 - Adenda (2026-11-28, TASK-166, 4D-85): la decisión 3 dice que la PoC comprueba con una lista permitida de subcomandos y argumentos, pero el puerto `Git` (`crates/tc2/src/git/puerto.rs`) lo hace en forma mixta y esta adenda lo deja escrito. Los subcomandos van con lista permitida: solo se lanza lo que nombra `enum Subcomando` (`puerto.rs:22`). Los argumentos van con lista prohibida por subcomando (`es_prohibido_solo`, `puerto.rs:653-686`: `--force*` en todos, `push -f/-d/--delete/--mirror/--prune/--all/+/:`, `branch -f/-d/-D/-m/-M/-c/-C`, `worktree -f`, `tag -d/-f/-s/-u`, `merge --abort`, `commit --amend` y las firmas fuera de `ejecutar_firmado`, `read-tree -u/-m/--reset/--prefix`), que `es_prohibido` (`puerto.rs:642`) despliega en los grupos de opciones cortas (`push -qf` cuenta como `-q -f`) y cierra ante la duda (un valor pegado como `-mfoo` también se despliega). Las formas exactas sí son lista permitida: `update-ref` solo con `<ref> <nuevo> [<viejo>]` o `-d <ref> <viejo>` bajo `PREFIJO_REFS_PROPIAS` (`forma_de_update_ref`, `puerto.rs:624`), `pull` solo con `--ff-only` (`puerto.rs:613`) y las entradas por stdin de la adenda de TASK-127. La «lista permitida de subcomandos y argumentos» de la decisión 3 se refiere al detector de la PoC B2b (H9), no al puerto; pasar los argumentos del puerto a lista permitida es una decisión aparte, de riesgo alto para una ola de tests.
 - Adenda (2026-12-02, TASK-056, F7-3; decisión de Carlos, puntos 4 y 6 del plan de TASK-056): dos filas de la decisión cambian. **Sin comando `hotfix`**: D1a lo ponía en la superficie pública, pero un hotfix es una tarea más, `tc2 new --tipo hotfix` + `start` (que ya sale del último tag de `origin/main`, adenda de TASK-033) + `review` + `finish`, como dice la [decisión 2 de F1-3](F1-3-flujo-de-ramas-worktrees-release.md); un comando aparte duplicaría ese ciclo. La superficie queda en `start`, `review`, `finish`, `release`, `init`, `doctor`, `guardar` y `actualizar-rama`, `validar-base` lo usa solo `start` y `tag-anotado`, `release` y `finish` de un hotfix. **`notas-release` sin fichero**: la fila decía «reescribe el mismo fichero»; las notas van en la descripción del PR de release y en el mensaje del tag anotado (`tag-anotado` gana el mensaje), sin fichero en el repo, porque el fichero de notas será el CHANGELOG de TASK-057, que las consumirá. `notas-release` es de solo lectura: una línea por merge del primer padre desde el tag anterior, con el filtro de F1-3 (divergencia 1) y el título y la referencia del PR (`#N` en GitHub, `!N` en GitLab; la rama en un merge de la 0.16; el asunto en cualquier otro). El último tag lo da una sola función (`git::ultimo_tag`), la misma de `start`.
+- Adenda (2026-12-02, TASK-057, F7-4): las notas de `notas-release` acaban también en el `CHANGELOG.md` de la rama de estado (adenda de TASK-057 en [F1-1](F1-1-carpeta-fija-y-rama-de-estado.md)), con las mismas líneas que el mensaje del tag y por el punto único de escritura (`release::changelog::publicar`), sin operaciones Git nuevas. `release` lo escribe tras el tag (paso 2 o 5) y el `finish` de un hotfix entre el tag de parche y la vuelta a `develop`; un fallo de esa transacción sale con su informe antes de la vuelta y repetir lo rehace. Las dos líneas ganan `changelog=<escrito|sin-cambios>`: `release ok tag=vX.Y.Z commit=<c> [pr=<n>] notas=<k> changelog=…` y `finish … [tag=vX.Y.Z changelog=… [vuelta=<n>]]`. Con el tag ya publicado y sin su sección, `release` sale `ok` (antes `sin-cambios`) porque escribe algo; repetir sigue en `sin-cambios`.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-057b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-057b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-057b/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

