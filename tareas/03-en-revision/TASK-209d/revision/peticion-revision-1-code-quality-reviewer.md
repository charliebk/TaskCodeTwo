# Peticion de revision — TASK-209d (ronda 1)

- Tarea: TASK-209d — TASK-206 en Ci (parte d de TASK-209)
- Rama revisada: feature/task-209-revision-local-y-cierre-sin-puertas
- Rama base: develop
- Commit revisado (HEAD): bdd9128d604a9b78b06fb2865b619c365ac44182
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-209d (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-209d/tarea.md
- tareas/03-en-revision/TASK-209d/planificacion/
- docs/adr/F1-13-adaptador-de-plataforma.md

## Commits a revisar (git log develop..HEAD)

````
bdd9128d docs(TASK-209d): resultado y autorrevision
0bb2e653 test(TASK-209d): finish en ci tras merge a mano y pr-mergeado contra el mock
93507233 feat(TASK-209d): finish en ci cierra la rama mergeada a mano con el check del PR mergeado
3aa175de chore(TASK-209d): tarea en curso
43157ca0 merge(TASK-209d): develop en feature/task-209-revision-local-y-cierre-sin-puertas para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 16; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-13-adaptador-de-plataforma.md b/docs/adr/F1-13-adaptador-de-plataforma.md
index ebc9d436..80d6a4f7 100644
--- a/docs/adr/F1-13-adaptador-de-plataforma.md
+++ b/docs/adr/F1-13-adaptador-de-plataforma.md
@@ -667,3 +667,44 @@ comas, la misma fuente que los `TC2_TOKEN_*`). Si no, `detectar` rechaza
 ni se lee ningún token. Un mock en 127.0.0.1 también se declara en la lista;
 no hay excepción para el bucle local. GitHub Enterprise con la API en otro
 subdominio se declara igual.
+
+## Adenda (TASK-209d) — operación `pr-mergeado`
+
+La lista cerrada del puerto gana `pr-mergeado(rol, rama, base, merge)`
+(agente o persona; el revisor no), una sola operación nueva aceptada por
+Carlos (2026-12-16, en la parada de TASK-209). La usa `tc2 finish` en modo
+`ci` cuando la persona ya mergeó a mano la rama de la tarea: con el merge
+de primer padre de `origin/<base>` cuyo segundo padre es la punta de la
+rama (lo comprueba Git, sin conectar), `pr-mergeado` da el número del PR, y
+el check se lee después con `leer-revision`, sin tocarla, exigiendo que su
+`sha` sea esa punta.
+
+- **GitHub**: la misma lista que `verificacion-de-rama`
+  (`GET /repos/{o}/{r}/pulls?head=<dueño>:<rama>&state=all`, paginada, con
+  el mismo filtro de repo propio, que ahora comparten en un helper), y de
+  ella solo los PR con `merged_at` no nulo, cabeza `rama`, base `base` y
+  `merge_commit_sha` igual a `merge`. El filtro de mergeado es necesario:
+  GitHub da `merge_commit_sha` también en un PR abierto o cerrado sin
+  merge (el del merge de prueba). Con exactamente uno, su número; sin
+  ninguno, `rechazada motivo=sin-pr-mergeado`; con más de uno, `rechazada
+  motivo=pr-mergeado-ambiguo prs=<n,...>`: nunca se elige a ciegas.
+  Permisos: los de `verificacion-de-rama` (`pull_requests:read`, y
+  `checks:read` para la lectura del check que sigue). Probado contra el
+  mock (`tests/plataforma.rs`); el E2E ampliado
+  (`revision_ia_publica_el_veredicto_y_review_lo_lee`, `#[ignore]`) mergea
+  el PR y comprueba que `pr-mergeado` lo encuentra y que `leer-revision`
+  del PR mergeado da el mismo `sha` y título; su ejecución real la decide
+  la persona.
+- **GitLab**: el defecto del trait, `rechazada motivo=no-soportada`, sin
+  pedir nada: GitLab no publica el check `revision-ia` (adenda F6-5), así
+  que no hay informe que leer y `finish` en `ci` tras un merge a mano
+  rechaza sin escribir (decisión de Carlos del 2026-12-17). Leer el status
+  `revision-ia` de GitLab queda para una tarea nueva. El E2E de GitLab
+  (`#[ignore]`) lo comprueba sobre un MR mergeado de verdad.
+- **Lo que decide `finish`** (no el adaptador): el modo y el `revisor_id`
+  salen de la configuración del primer padre del merge (la base de antes),
+  nunca de la de después, para que la rama no elija su revisor; el check
+  pendiente, cancelado, rojo o de otro commit da `rechazada` con motivo
+  propio, nunca `esperando`; con el informe verde de la CI de ese commit ya
+  guardado, cierra sin conectar.
+
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-209d/tarea.md                                                                        | 49 -------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-209d/tarea.md                                                                         | 71 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 71 insertions(+), 49 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `texto_de` (crates/tc2/src/config/mod.rs:654) ~ `texto_de` (crates/tc2/src/git/puerto.rs:760), `texto_de` (crates/tc2/src/plataforma/personas.rs:267), `texto_de` (crates/tc2/tests/comun/catalogo.rs:28)
- `un_doble_vacio_no_admite_pr_mergeado` (crates/tc2/src/plataforma/prueba.rs:33) ~ `un_doble_vacio_no_admite_merge_pr` (crates/tc2/src/plataforma/prueba.rs:24), `un_doble_vacio_no_admite_merge_pr` (crates/tc2/tests/soporte.rs:508)
- `Guardado` (crates/tc2/src/revision/mod.rs:608) ~ `guardado` (crates/tc2/src/estado/prueba.rs:92), `Guardada` (crates/tc2/src/identidad.rs:182)
- `informe_de` (crates/tc2/src/revision/mod.rs:665) ~ `informe_de` (crates/tc2/src/siguiente.rs:116), `informes_de` (crates/tc2/src/metricas/mod.rs:278)
- `guardar` (crates/tc2/src/revision/mod.rs:680) ~ `guardar` (crates/tc2/src/confianza/mod.rs:313), `guardar` (crates/tc2/src/estado/dueno.rs:28), `guardar` (crates/tc2/src/estado/pendientes.rs:99) y 4 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `pr_mergeado` (crates/tc2/src/plataforma/github.rs:1044) ~ `pr_mergeado` (crates/tc2/src/plataforma/mod.rs:478)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `texto_de` (crates/tc2/src/config/mod.rs:654) ~ `texto_de_base` (crates/tc2/src/config/mod.rs:646): 100 %
- `de_commit` (crates/tc2/src/config/mod.rs:589) ~ `de_base` (crates/tc2/src/config/mod.rs:581): 96 %
- `terminar_en_ci_con_merge_exige_el_informe_ci_del_commit` (crates/tc2/src/ciclo/operacion.rs:1060) ~ `terminar_en_local_exige_el_informe_del_commit_mergeado` (crates/tc2/src/ciclo/operacion.rs:1030): 91 %
- `rechazo_sin_pr` (crates/tc2/src/terminar/mod.rs:318) ~ `puertas_sin_origen` (crates/tc2/src/terminar/mod.rs:507): 88 %
- `pr_mergeado` (crates/tc2/src/plataforma/mod.rs:478) ~ `leer_revision` (crates/tc2/src/plataforma/mod.rs:457): 87 %
- `puertas_sin_origen` (crates/tc2/src/terminar/mod.rs:507) ~ `roto` (crates/tc2/src/roadmap/mod.rs:151): 86 %

