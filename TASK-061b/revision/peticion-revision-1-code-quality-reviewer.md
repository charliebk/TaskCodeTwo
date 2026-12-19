# Peticion de revision — TASK-061b (ronda 1)

- Tarea: TASK-061b — adaptador GitLab (parte b de TASK-061)
- Rama revisada: feature/task-061-f8-4-espejo-opcional-en-issues-de-github
- Rama base: develop
- Commit revisado (HEAD): 3eb42de1d0e4bb6afe163e07e2f9a5a156743d94
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-061b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-061b/tarea.md
- tareas/03-en-revision/TASK-061b/planificacion/
- docs/adr/F1-13-adaptador-de-plataforma.md

## Commits a revisar (git log develop..HEAD)

````
3eb42de1 chore(TASK-061b): criterios y autorrevision
817d013b feat(TASK-061b): espejo-tablero en el adaptador GitLab
867fbcc9 chore(TASK-061b): tarea en curso
c0ccb0bd merge(TASK-061b): develop en feature/task-061-f8-4-espejo-opcional-en-issues-de-github para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-13-adaptador-de-plataforma.md b/docs/adr/F1-13-adaptador-de-plataforma.md
index 66ee5eb7..3f403274 100644
--- a/docs/adr/F1-13-adaptador-de-plataforma.md
+++ b/docs/adr/F1-13-adaptador-de-plataforma.md
@@ -381,7 +381,7 @@ no se ha configurado nada en ninguna plataforma):
    | `leer-permisos-ci` | `GET /actions/permissions/workflow` | ninguna: el job token es fijo (G16); informa `fuente=plataforma` |
    | firma del `approve` (`carril`) | `GET /commits/{sha}` | `GET /repository/commits/{sha}/signature` |
    | `prs-abiertos` (adenda de TASK-032) | `GET /pulls?state=open&per_page=100`, paginado | `GET /merge_requests?state=opened&per_page=100`, paginado |
-   | `espejo-tablero` (adenda de TASK-061) | `GET /user` (persona de la lista), `GET /issues?state=open&per_page=100` paginado (sin los PR que mezcla) y, como mucho, `POST /issues` o `PATCH /issues/{n}` | (TASK-061b) |
+   | `espejo-tablero` (adenda de TASK-061) | `GET /user` (persona de la lista), `GET /issues?state=open&per_page=100` paginado (sin los PR que mezcla) y, como mucho, `POST /issues` o `PATCH /issues/{n}` | `GET /user` (persona de la lista), `GET /projects/:id/issues?state=opened&per_page=100` paginado y, como mucho, `POST /issues` o `PUT /issues/:iid` |
 
    La caché de F1-7 cuesta lo mismo en las dos: una lectura por commit (hasta
    7, F1-7) con `check-runs` o con `pipelines?sha=`.
@@ -622,7 +622,17 @@ del 2026-12-08 en el plan de TASK-061.
   `EditarIssue`). Con más de `MAX_PAGINAS` × 100 issues abiertos, `error
   motivo=demasiadas-paginas` (falla cerrado). El límite de tamaño del
   cuerpo no se ha comprobado: si se pasa, sale el error de la plataforma.
-- **GitLab**: TASK-061b. Hasta entonces, el defecto del trait: `rechazada
-  motivo=no-soportada`.
+- **GitLab** (TASK-061b): el mismo flujo neutral, así que la línea es la
+  de GitHub byte a byte (RR-15). El número es el `iid` del proyecto (no el
+  `id` global), el cuerpo es `description` (puede venir `null`; límite de
+  1 048 576 caracteres) y se edita con `PUT /issues/:iid`; la lista de
+  issues no trae MR. Permisos: los textos de lectura y escritura del
+  adaptador (`api` o `read_api` y rol Developer); el rol mínimo real para
+  issues no se ha comprobado y puede ser menor (se pide de más, no de
+  menos). Endpoints comprobados en la documentación de la API de issues
+  (<https://docs.gitlab.com/api/issues/>, 2026-12-08), contra el mock y no
+  contra GitLab real. El defecto `rechazada motivo=no-soportada` del trait
+  se conserva para un tercer proveedor (decisión de la persona en el plan
+  de TASK-061b).
 - **La orden** `tc2 espejo` y el cuerpo (texto de `board` sin hora ni marcas
   de inactividad) son de TASK-061c.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-061b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061b/tarea.md                                    | 12 +++++++++---
 3 files changed, 9 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `IssueApi` (crates/tc2/src/plataforma/gitlab.rs:239) ~ `IssueApi` (crates/tc2/src/plataforma/github.rs:147)
- `IssueCreadoApi` (crates/tc2/src/plataforma/gitlab.rs:249) ~ `IssueCreadoApi` (crates/tc2/src/plataforma/github.rs:160)
- `persona` (crates/tc2/src/plataforma/gitlab.rs:684) ~ `persona` (crates/tc2/src/ciclo/liberar.rs:394), `persona` (crates/tc2/src/ciclo/mod.rs:798), `persona` (crates/tc2/src/init/inventario.rs:757) y 12 mas
- `abiertos` (crates/tc2/src/plataforma/gitlab.rs:688) ~ `abierto` (crates/tc2/src/hallazgos/mod.rs:1493), `abierto` (crates/tc2/src/hallazgos/mod.rs:2693), `Abierto` (crates/tc2/src/metricas/fuente.rs:109) y 8 mas
- `crear` (crates/tc2/src/plataforma/gitlab.rs:704) ~ `crear` (crates/tc2/src/git/rama.rs:347), `crear` (crates/tc2/src/plataforma/github.rs:450), `crear` (crates/tc2/src/plataforma/github.rs:513) y 4 mas
- `actualizar` (crates/tc2/src/plataforma/gitlab.rs:723) ~ `actualizar` (crates/tc2/src/actualizar_cli.rs:162), `actualizar` (crates/tc2/src/git/remoto.rs:449), `actualizar` (crates/tc2/src/plataforma/github.rs:535) y 2 mas
- `espejo_tablero` (crates/tc2/src/plataforma/gitlab.rs:916) ~ `espejo_tablero` (crates/tc2/src/plataforma/github.rs:876), `espejo_tablero` (crates/tc2/src/plataforma/mod.rs:484), `espejo_tablero` (crates/tc2/tests/comun/plataforma.rs:40) y 1 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `IssueApi` (crates/tc2/src/plataforma/gitlab.rs:239) ~ `NivelApi` (crates/tc2/src/plataforma/gitlab.rs:260): 100 %
- `actualizar` (crates/tc2/src/plataforma/gitlab.rs:723) ~ `actualizar` (crates/tc2/src/plataforma/github.rs:535): 100 %
- `espejo_tablero` (crates/tc2/src/plataforma/gitlab.rs:916) ~ `espejo_tablero` (crates/tc2/src/plataforma/github.rs:876): 100 %
- `crear` (crates/tc2/src/plataforma/gitlab.rs:704) ~ `crear` (crates/tc2/src/plataforma/github.rs:513): 94 %
- `IssueApi` (crates/tc2/src/plataforma/gitlab.rs:239) ~ `CheckRunApi` (crates/tc2/src/plataforma/github.rs:249): 88 %

