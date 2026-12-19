# Peticion de revision — TASK-061a (ronda 1)

- Tarea: TASK-061a — operación espejo-tablero en el puerto y adaptador GitHub (parte a de TASK-061)
- Rama revisada: feature/task-061-f8-4-espejo-opcional-en-issues-de-github
- Rama base: develop
- Commit revisado (HEAD): 755991ab40c6ded3c2980dbe2a289655f08b8d9c
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-061a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-061a/tarea.md
- tareas/03-en-revision/TASK-061a/planificacion/
- docs/adr/F1-13-adaptador-de-plataforma.md

## Commits a revisar (git log develop..HEAD)

````
755991ab chore(TASK-061a): criterios y autorrevision
aa081af3 fix(TASK-061a): el espejo compara el cuerpo sin finales de linea CRLF
48cff130 feat(TASK-061a): operacion espejo-tablero en el puerto y adaptador GitHub
94cbfcd4 chore(TASK-061a): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-13-adaptador-de-plataforma.md b/docs/adr/F1-13-adaptador-de-plataforma.md
index 45da8929..c4c9defb 100644
--- a/docs/adr/F1-13-adaptador-de-plataforma.md
+++ b/docs/adr/F1-13-adaptador-de-plataforma.md
@@ -6,6 +6,7 @@
 - Depende de: [ADR F1-4](F1-4-operaciones-git-y-contrato-de-salida.md) (puerto `Plataforma`, lista cerrada, contrato de salida y códigos 0–7), [ADR F1-5](F1-5-puertas-en-github.md) (modelo neutral de puertas, `aplicar-puertas`, `leer-puertas`, D2a y D3a), [ADR F1-6](F1-6-identidades-agente-revisor-persona.md) (operación → identidad, contrato del firmante, decisión 6), [ADR F1-7](F1-7-verificacion-ci-perfiles-cache-runners.md) (caché en el check `verificacion`), [ADR F1-8](F1-8-seguridad-modelo-de-amenazas.md) (dos clases de jobs, `carril` con la definición de la base, runner propio), [ADR F1-10](F1-10-carriles-y-modo-automatico.md) (carril mínimo con los dos nombres de cada renombrado), [ADR F1-11](F1-11-extensiones-declaradas.md) (comandos sí, hooks solo como atajo opcional), [ADR F1-12](F1-12-actualizacion-entre-versiones.md) (nombres `tc2` y `taskcodetwo`) y [ADR F1-14](F1-14-distribucion-e-instalacion.md) (HTTP con TLS del sistema, sin `gh` ni `glab`)
 - Adenda (2026-11-17, TASK-032, F3-5): operación nueva de lectura `prs-abiertos(rol)` → lista de `{número, rama, sha, borrador}` de los PR/MR abiertos **del propio repo**, por número; campos mínimos (D2 y D3 de TASK-032: sin checks ni aprobaciones). Rol `agente` o `persona` (el `revisor` se rechaza); permiso `pull_requests:read` en GitHub (el mismo que ya usa `abrir-pr` para buscar el PR existente) y el permiso de lectura del adaptador en GitLab (`read_api` o `api` y rol Developer, el mismo de `abrir-pr`). Los PR de forks no cuentan: en GitHub se descarta el que tiene `head.repo.id` distinto de `base.repo.id` (o nulo, fork borrado); en GitLab, el que tiene `source_project_id` distinto de `target_project_id`. Borrador: `draft` en GitHub; `draft` o `work_in_progress` (obsoleto) en GitLab. Campos de GitLab comprobados contra la documentación de la API de MR (2026-11-17), no contra la API real. Una rama que no pasa `rama_valida` se salta (no puede casar con una tarea); un sha que no es de 40 hex es `respuesta-invalida`. Paginación con `Link rel=next` hasta `MAX_PAGINAS` (10 × 100); con más, `error motivo=demasiadas-paginas` y `board` sale con `plataforma=error`. El tope HTTP de 30 s es **por llamada**, no por operación: en el peor caso una consulta paginada podría esperar 10 × 30 s; sin red cae en la primera llamada (tope de conexión de 10 s). Probado contra el mock (`tests/prs_abiertos.rs`), no contra GitHub ni GitLab reales
 - Adenda (2026-11-17, TASK-035, F3-8): **`leer-puertas` gana lecturas** (decisión 4) y devuelve además `aprobaciones`, `checks_requeridos`, `todos_los_checks` y `checks_publicados`. GitHub: los `parameters` de las reglas que ya trae `GET /rules/branches/{rama}` (`required_status_checks[].context`, `required_approving_review_count`) y una llamada más, `GET /commits/heads/{rama}/check-runs` (la página da la rama como `heads/BRANCH_NAME`: [doc](https://docs.github.com/en/rest/checks/runs), 2026-11-17; esquema de reglas: [doc](https://docs.github.com/en/rest/repos/rules), 2026-11-17, que no trae ejemplo de respuesta: los nombres salen del esquema de rulesets). GitLab: `GET /projects/:id` (`only_allow_merge_if_pipeline_succeeds`: GitLab no exige checks por nombre; con «Pipelines must succeed» cuenta el pipeline entero, `todos_los_checks`), `GET /repository/branches/:rama` (`commit.id`: [doc](https://docs.gitlab.com/api/branches/), 2026-11-17) y `GET /repository/commits/:sha/statuses` (la página documenta `:sha` como «hash of the commit» y no dice que acepte una rama: [doc](https://docs.gitlab.com/api/commits/), 2026-11-17; por eso se lee antes la rama). El campo `only_allow_merge_if_pipeline_succeeds` sale en los ejemplos de respuesta de la [API de proyectos](https://docs.gitlab.com/api/projects/) (2026-11-17), no en su tabla de atributos: si no viene, `checks_requeridos` es `None` y `doctor` dice `no-comprobado`. Lo que no se lee nunca se da por bueno. **Operación nueva de lectura `leer-plan(rol)`** (agente o persona): GitHub, `GET /repos/{o}/{r}` (`private`, `visibility`, `owner.type`; [doc](https://docs.github.com/en/rest/repos/repos), 2026-11-17; `internal` cuenta como privado); GitLab, `GET /projects/:id` (`namespace.id`) y `GET /namespaces/:id` (`plan`: la [API de namespaces](https://docs.gitlab.com/api/namespaces/), 2026-11-17, lo da con los ejemplos `free`, `ultimate` y `default` y no dice quién lo ve). Solo `free`, `premium` y `ultimate` se reconocen; cualquier otro valor, o el namespace ilegible, es «plan no comprobado», salvo el 403 de `approval_rules`, que sigue diciendo Free (decisión 3). **Corrige la decisión 3 en GitLab**: el E2E de F2-9 observó que en Free `approval_rules` da 200 con la lista vacía, no 403; por eso el plan sale del namespace. **`capacidades` en F3-8**: la tabla de la decisión 2 compilada (`doctor/capacidades.rs`); nombres de plan `github-free-publico-usuario`, `github-free-privado-usuario`, `github-pro-privado-usuario`, `github-free-publico-org`, `github-team-privado-org`, `github-free-privado-org` (nuevo: 9/1/10) y `gitlab-free|premium|ultimate`; `enterprise-privado-org` no se distingue de Team con lo observable y sale como Team (la cola sustituida: lo conservador). La configuración (`motivo=config arreglo=tc2-init`) solo se comprueba en las garantías que `leer-puertas` lee: en GitHub, G01 (`deletion` y `non_fast_forward`), G02 (`pull_request`), G03 (`required_approving_review_count`), G04 (`dismiss_stale_reviews_on_push`), G05 (`require_last_push_approval`) y G09 (`required_status_checks`), todos de `GET /rules/branches/{rama}` (los cuatro parámetros de `pull_request` son obligatorios en el esquema de [rulesets](https://docs.github.com/en/rest/repos/rules), 2026-11-17); en GitLab, G02 (`push_access_levels`), G03 (`approval_rules`) y G06 (`code_owner_approval_required`); las demás siguen al plan. Si la configuración de una de esas garantías no se pudo leer (las puertas de `develop` fallaron, o en GitLab el 403 de `approval_rules` con un plan legible que las da), sale `garantia Gnn no-comprobado motivo=puertas-no-leidas|permiso-insuficiente`, no cuenta como impuesta y la primera línea añade `no-comprobadas=N` (ronda 1 de TASK-035, H1 y H4). Un `null` donde la API da una lista, un booleano o un número (`required_status_checks`, `push_access_levels`, `code_owner_approval_required`, `approvals_required`) se lee como vacío, `false` o 0: lo conservador. `doctor` lee las puertas de `develop` y `main` con una sola lectura de lo común al repo (`rulesets`; en GitLab, ramas protegidas, `approval_rules` y proyecto) y los checks publicados solo en `develop`; si esos checks no se leen, `check … no-comprobado` da el motivo y, en un 403, `permiso=checks:read` en GitHub (permiso «Checks» de lectura de una GitHub App: [doc](https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps), 2026-11-17) o `permiso=read_api` en GitLab. Arreglos: `repo-publico-o-github-pro`, `org-publica-o-enterprise-cloud`, `gitlab-premium`, `ninguno-limite-de-la-plataforma` y `tc2-init`. Línea de `doctor`: las cuentas van en su primera línea (`plan=… impuestas=N sustituidas=M no-disponibles=K`, sin la línea aparte `doctor puertas …` de la sección C, que no cabría en las 5) y cada garantía no impuesta es un hallazgo `garantia Gnn aviso motivo=… capacidad=sustituida por=…|no-disponible arreglo=…`. Probado contra el mock (`tests/doctor.rs`), no contra GitHub ni GitLab reales
+- Adenda (2026-12-08, TASK-061, F8-4): operación nueva de escritura de persona `espejo-tablero(titulo, cuerpo)`, un único issue con el tablero; ver la sección «Adenda (F8-4, TASK-061)» al final.
 - Decide: Carlos, con sus decisiones del 2026-11-14 (nombres `tc2`, `taskcodetwo` y rama `taskcodetwo/tareas`; comandos deterministas antes que hooks; seguridad y trabajo en grupo imprescindibles; sin trocear y fiel a los datos; GitHub y GitLab solo lectura) y la consigna «la opción recomendada» (D1a a D8a del plan de TASK-015)
 
 ## Contexto
@@ -380,6 +381,7 @@ no se ha configurado nada en ninguna plataforma):
    | `leer-permisos-ci` | `GET /actions/permissions/workflow` | ninguna: el job token es fijo (G16); informa `fuente=plataforma` |
    | firma del `approve` (`carril`) | `GET /commits/{sha}` | `GET /repository/commits/{sha}/signature` |
    | `prs-abiertos` (adenda de TASK-032) | `GET /pulls?state=open&per_page=100`, paginado | `GET /merge_requests?state=opened&per_page=100`, paginado |
+   | `espejo-tablero` (adenda de TASK-061) | `GET /user` (persona de la lista), `GET /issues?state=open&per_page=100` paginado (sin los PR que mezcla) y, como mucho, `POST /issues` o `PATCH /issues/{n}` | (TASK-061b) |
 
    La caché de F1-7 cuesta lo mismo en las dos: una lectura por commit (hasta
    7, F1-7) con `check-runs` o con `pipelines?sha=`.
@@ -582,3 +584,38 @@ veredicto` da `error motivo=respuesta-invalida`. Permiso: `checks:read` (y
 `pull_requests:read` para el head), que el agente ya tiene (F1-6). Por
 defecto, `rechazada motivo=no-soportada`: GitLab no tiene revisión en CI.
 Lo usa `tc2 review` para guardar el informe en la carpeta de la tarea.
+
+## Adenda (F8-4, TASK-061) — operación `espejo-tablero`
+
+La lista cerrada del puerto gana `espejo-tablero(titulo, cuerpo)`, solo de
+**persona** (como `merge-pr`, sin parámetro de rol): escribe un único issue,
+«Tablero de TaskCode», con el texto que le pasan, para que quien no use el
+CLI vea el tablero (RR-10: los issues son espejo opcional, nunca fuente; F1-1
+alternativa C). La lanza a mano la persona con su token y terminal; el
+agente sigue sin permiso de issues (F1-6, tabla 2). Decisiones de la persona
+del 2026-12-08 en el plan de TASK-061.
+
+- **Flujo neutral** (`operaciones::espejo`, la misma línea en las dos
+  plataformas): valida sin llamar (título como `abrir-pr`; el cuerpo tiene
+  que llevar la marca `<!-- tc2:espejo-tablero -->`, si no `uso
+  motivo=cuerpo-sin-marca`), exige la persona de la lista y lee los issues
+  abiertos. Solo cuentan los que llevan la marca **y** tienen autor de
+  `personas.yml` (por `id`, `Usuario::es_persona`): un issue con la marca de
+  otra cuenta no suplanta el espejo. Sin ninguno, `ok issue=N` (crea); con
+  el mismo cuerpo (salvo blancos finales), `sin-cambios issue=N` sin
+  escribir; si no, reescribe el de número menor, `ok issue=N
+  actualizado=si`. Dos personas a la vez pueden dejar dos issues (los
+  issues no dan «ya existe» como los PR): se acepta y la línea lo dice con
+  `duplicados=M`. Lo leído del issue no sale en la línea ni vuelve al
+  estado: una edición a mano en la plataforma se sobrescribe.
+- **GitHub**: permisos `issues:read` e `issues:write` del token de la
+  persona; endpoints comprobados en la documentación de la API de issues
+  (<https://docs.github.com/en/rest/issues/issues>, 2026-12-08), contra el
+  mock y no contra GitHub real. El transporte gana `PATCH` (solo para
+  `EditarIssue`). Con más de `MAX_PAGINAS` × 100 issues abiertos, `error
+  motivo=demasiadas-paginas` (falla cerrado). El límite de tamaño del
+  cuerpo no se ha comprobado: si se pasa, sale el error de la plataforma.
+- **GitLab**: TASK-061b. Hasta entonces, el defecto del trait: `rechazada
+  motivo=no-soportada`.
+- **La orden** `tc2 espejo` y el cuerpo (texto de `board` sin hora ni marcas
+  de inactividad) son de TASK-061c.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-061a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061a/tarea.md                                    | 14 ++++++++++----
 3 files changed, 10 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `persona` (crates/tc2/src/plataforma/github.rs:490) ~ `persona` (crates/tc2/src/ciclo/liberar.rs:394), `persona` (crates/tc2/src/ciclo/mod.rs:798), `persona` (crates/tc2/src/init/inventario.rs:757) y 9 mas
- `abiertos` (crates/tc2/src/plataforma/github.rs:494) ~ `abierto` (crates/tc2/src/hallazgos/mod.rs:1493), `abierto` (crates/tc2/src/hallazgos/mod.rs:2693), `Abierto` (crates/tc2/src/metricas/fuente.rs:109) y 5 mas
- `crear` (crates/tc2/src/plataforma/github.rs:513) ~ `crear` (crates/tc2/src/git/rama.rs:347), `crear` (crates/tc2/src/plataforma/gitlab.rs:501), `crear` (crates/tc2/src/plataforma/operaciones.rs:71) y 1 mas
- `actualizar` (crates/tc2/src/plataforma/github.rs:535) ~ `actualizar` (crates/tc2/src/actualizar_cli.rs:162), `actualizar` (crates/tc2/src/git/remoto.rs:449)
- `persona` (crates/tc2/src/plataforma/operaciones.rs:134) ~ `persona` (crates/tc2/src/ciclo/liberar.rs:394), `persona` (crates/tc2/src/ciclo/mod.rs:798), `persona` (crates/tc2/src/init/inventario.rs:757) y 9 mas
- `abiertos` (crates/tc2/src/plataforma/operaciones.rs:138) ~ `abierto` (crates/tc2/src/hallazgos/mod.rs:1493), `abierto` (crates/tc2/src/hallazgos/mod.rs:2693), `Abierto` (crates/tc2/src/metricas/fuente.rs:109) y 5 mas
- `crear` (crates/tc2/src/plataforma/operaciones.rs:141) ~ `crear` (crates/tc2/src/git/rama.rs:347), `crear` (crates/tc2/src/plataforma/github.rs:422), `crear` (crates/tc2/src/plataforma/gitlab.rs:501) y 1 mas
- `actualizar` (crates/tc2/src/plataforma/operaciones.rs:144) ~ `actualizar` (crates/tc2/src/actualizar_cli.rs:162), `actualizar` (crates/tc2/src/git/remoto.rs:449)
- `cuerpo` (crates/tc2/src/plataforma/operaciones.rs:505) ~ `Cuerpo` (crates/tc2/src/tarea/cuerpo.rs:61), `cuerpo` (crates/tc2/src/transcripcion.rs:263)
- `lanzar` (crates/tc2/src/plataforma/operaciones.rs:509) ~ `lanzar` (.github/scripts/probar-lanzador.sh:52), `lanzar` (crates/tc2/src/git/puerto.rs:539), `Lanzar` (crates/tc2/src/lote/diario.rs:316) y 8 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `persona` (crates/tc2/src/plataforma/github.rs:490) ~ `persona` (crates/tc2/src/plataforma/operaciones.rs:134)
- `abiertos` (crates/tc2/src/plataforma/github.rs:494) ~ `abiertos` (crates/tc2/src/plataforma/operaciones.rs:138)
- `crear` (crates/tc2/src/plataforma/github.rs:513) ~ `crear` (crates/tc2/src/plataforma/operaciones.rs:141)
- `actualizar` (crates/tc2/src/plataforma/github.rs:535) ~ `actualizar` (crates/tc2/src/plataforma/operaciones.rs:144)
- `espejo_tablero` (crates/tc2/src/plataforma/github.rs:876) ~ `espejo_tablero` (crates/tc2/src/plataforma/mod.rs:484)

