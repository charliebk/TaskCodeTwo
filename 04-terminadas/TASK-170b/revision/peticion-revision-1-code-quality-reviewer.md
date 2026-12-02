# Peticion de revision — TASK-170b (ronda 1)

- Tarea: TASK-170b — autorrevision 4D exigida en review y Disfraz mas estricto (parte b de TASK-170)
- Rama revisada: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
- Rama base: develop
- Commit revisado (HEAD): f3cb0d2c15da377c95af335e1f74f7f14afacfc1
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-170b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-170b/tarea.md
- tareas/03-en-revision/TASK-170b/planificacion/
- crates/tc2/esquemas/hallazgos.schema.json
- docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
- docs/ci/revision-ia.md

## Commits a revisar (git log develop..HEAD)

````
f3cb0d2c docs(TASK-170b): autorrevision 4D
5f2e4ad0 docs(TASK-170b): adenda a F1-9 con la autorrevision 4D exigida en review
5576942e feat(TASK-170b): Disfraz mas estricto y severidad minima de la regla 4D
b9daecf7 feat(TASK-170b): el sha de la autorrevision 4D es de la rama y no de la base
6e9f5b83 feat(TASK-170b): review exige la autorrevision 4D desde la 2.0.0
af28a6e0 feat(TASK-170b): lector de la linea 4D de la autorrevision
654d3f0a refactor(TASK-170b): sacar git::contiene de commit_disponible
b07f9803 chore(TASK-170b): tarea en curso
e48f9c42 merge(TASK-170b): develop en feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl para seguir con la parte
````

## Diff de tu dominio (3 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/esquemas/hallazgos.schema.json b/crates/tc2/esquemas/hallazgos.schema.json
index 32b8156c..f4fc3bfb 100644
--- a/crates/tc2/esquemas/hallazgos.schema.json
+++ b/crates/tc2/esquemas/hallazgos.schema.json
@@ -292,6 +292,7 @@
             "fuera-de-tope",
             "hallazgo-invalido",
             "id-repetido",
+            "severidad-bajo-minimo-4d",
             "sin-evidencia",
             "evidencia-incompleta",
             "linea-fuera-del-diff",
diff --git a/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md b/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
index c217906f..09a899af 100644
--- a/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
+++ b/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
@@ -8,6 +8,7 @@
 - Adenda (2026-11-16, TASK-116): la rama de estado, el cerrojo, las refs propias y la carpeta de worktrees que nombra este ADR se leen con los nombres de la [adenda de TASK-116 en F1-12](F1-12-actualizacion-entre-versiones.md#adenda-de-task-116-2026-11-16-todos-los-nombres-de-la-huella)
 - Adenda (2026-11-17, TASK-029): clave opcional `lote` para el import en bloque; ver [la adenda al final](#adenda-f3-2-task-029--clave-opcional-lote)
 - Adenda (2026-11-17, TASK-081): filas `liberar` y `reasignar`; `reasignar` resuelve los `asignado_a` heredados; ver [la adenda al final](#adenda-f3-10-task-081--filas-liberar-y-reasignar)
+- Adenda (2026-12-02, TASK-170b): `## Autorrevision` pasa a exigida en `review` para las tareas aprobadas desde la 2.0.0, con la línea 4D y su sha de la rama; ver [la adenda al final](#adenda-f7-5-task-170b--autorrevisión-4d-exigida-en-review)
 
 ## Contexto
 
@@ -573,3 +574,33 @@ Evidencia: `crates/tc2/tests/liberar.rs`
 `c3_reasignar_y_el_nuevo_sigue_en_la_rama`, `c12_heredado_queda_como_objeto`)
 y los unitarios de `ciclo/liberar.rs` y `tarea/cuerpo.rs`
 (`ultima_fecha_de_las_transiciones`).
+
+## Adenda (F7-5, TASK-170b) — autorrevisión 4D exigida en `review`
+
+Sin claves ni estados nuevos. `## Autorrevision` deja de ser opcional
+(tabla de secciones de arriba; RF-22) para una parte de las tareas:
+
+- **Cuándo se exige**: en `review` (`en-curso` o ya `en-revision`), si la
+  última fila `approve` de `## Transiciones` lleva una versión igual o
+  posterior a `AUTORREVISION_4D_DESDE` (`2.0.0`), comparada con la única
+  comparación de versiones de `tc2`. Sin fila `approve`, con una versión
+  anterior (las `0.16.x`/`0.20.x` de taskctl, las `2.0.0-rc.N`) o con una
+  que no es semver, no se exige: la columna `version` mezcla la de taskctl
+  y la de `tc2`, y un umbral `0.x` bloquearía las tareas de taskctl.
+- **Formato**: la última línea que empieza por `- 4D` de la sección manda;
+  tiene que ser `- 4D — <sha>: ... N tests mutados` o
+  `- 4D ronda K — <sha>: ... N tests mutados`, con `<sha>` en hexadecimal
+  minúscula de 7 a 64 cifras y `N` un entero sin signo; `N = 0` vale (una
+  tarea sin tests nuevos). Sin la línea, o si la última está mal formada,
+  `review` rechaza con `motivo=sin-autorrevision-4d` antes de empujar.
+- **El sha es de la rama**: tiene que existir, ser ancestro de la rama
+  local de la tarea (no igual a su último commit: anotar la línea crea
+  commits detrás) y no estar ya en `origin/<base>`; si no,
+  `motivo=autorrevision-4d-fuera-de-rama` con `commit=` y `rama=`, también
+  antes del push. Un sha de una ronda anterior de la misma rama sigue
+  valiendo.
+
+Evidencia: los unitarios `autorrevision_4d_toma_la_ultima_linea`
+(`tarea/cuerpo.rs`), `review_exige_la_autorrevision_4d` y
+`aprobada_antes_del_umbral_no_se_bloquea` (`revision/operacion.rs`) y
+`contiene_el_sha_de_la_rama_y_no_el_de_la_base` (`revision/mod.rs`).
diff --git a/docs/ci/revision-ia.md b/docs/ci/revision-ia.md
index 14203324..b1921f86 100644
--- a/docs/ci/revision-ia.md
+++ b/docs/ci/revision-ia.md
@@ -269,7 +269,9 @@ Evidencia mínima por tipo (`tipo` y sus campos, llenos, ninguno de otro tipo):
 Motivos de rechazo (ids estables, en el orden en que se comprueban):
 `sin-bloque`, `bloque-repetido`, `json-invalido` (no se cierra, no es JSON o
 no es una lista), `fuera-de-tope` (más de 100 hallazgos),
-`hallazgo-invalido`, `id-repetido`, `sin-evidencia`, `evidencia-incompleta`,
+`hallazgo-invalido`, `id-repetido`, `severidad-bajo-minimo-4d` (con
+`regla_4d` por debajo de la severidad mínima de esa D), `sin-evidencia`,
+`evidencia-incompleta`,
 `linea-fuera-del-diff`, `mutante-no-coincide`, `mutante-sin-cambio`,
 `borde-sin-diferencia` y `paso-rojo-no-esta`. Que haya rechazos no es un
 fallo de la orden: sale `ok`, y qué hallazgos ponen el check en rojo lo
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-170b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170b/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `contiene` (crates/tc2/src/git/mod.rs:163) ~ `contiene` (crates/tc2/src/inventario.rs:189), `contiene` (crates/tc2/src/plataforma/personas.rs:224)
- `aprobada` (crates/tc2/src/revision/operacion.rs:296) ~ `aprobadas` (crates/tc2/src/plan/aprobar.rs:322)
- `numero` (crates/tc2/src/tarea/cuerpo.rs:490) ~ `numero` (crates/tc2/src/alta.rs:663), `numero` (crates/tc2/src/estado/pendientes.rs:89), `numero` (crates/tc2/src/seleccion/tabla.rs:156) y 3 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Autorrevision4d` (crates/tc2/src/tarea/cuerpo.rs:442) ~ `autorrevision_4d` (crates/tc2/src/tarea/cuerpo.rs:311)

