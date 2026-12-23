> Nota (ronda 2, re-planificacion por carril riesgo-alto): se reutiliza la salida de ronda 1 de este rol (a su vez de TASK-205) sin relanzarlo; no cambia lo que este rol aporta.

> Nota: TASK-255 es la parte b del troceo de TASK-205. Se reutiliza la salida del rol arquitectura de TASK-205 (ronda 1) sin relanzar el brainstorm; aplica aqui lo relativo al llamador workflow_run, el perfil del lint, docs, adenda F1-8 y el E2E. La parte de github.rs ya se hizo en TASK-254 (develop 98e3aa68).

# Salida del brainstorm: TASK-205, rol arquitectura (ronda 1)

## Enfoque propuesto, con rutas y nombres concretos

Dos partes independientes, en dos commits en este orden: workflow y documentación primero, `github.rs` después.

**1. Llamador de `carril` con `workflow_run` de `verificacion`.** Mismo patrón que `revision-ia` (`docs/ci/revision-ia.md:132-156`).
- El reutilizable `.github/workflows/carril.yml` no cambia de contrato: `workflow_call` con `head-sha`, `base`, `rama` y `tc2-sha`. Solo cambian el comentario de uso (líneas 21-36) y la mención a D1b.
- Llamador del proyecto:
  - `on: workflow_run: {workflows: [verificacion], types: [completed]}`
  - `if: github.event.workflow_run.event == 'pull_request' && github.event.workflow_run.pull_requests[0] != null`
  - `head-sha: workflow_run.head_sha`, `base: workflow_run.pull_requests[0].base.ref`, `rama: workflow_run.head_branch`
  - permisos `{contents: read, actions: read, checks: write}`, sin `secrets`.
- Mantiene la propiedad de D1b: `workflow_run` corre el llamador de la rama por defecto, que el PR no puede cambiar; no necesita la política 33943.
- Colgarlo de `verificacion`: `develop` exige `verificacion`, `revision-ia` y `carril` (`puertas.rs:207`); `revision-ia` ya espera a `verificacion`. `carril` no alarga el camino crítico y corre una vez por cada `verificacion`.

**2. Checks de la cabeza de `develop` cuando es un merge commit** (`crates/tc2/src/plataforma/github.rs`).
- Helper privado `impl GitHub { fn checks_de_cabeza(&self, op, rol, rama) -> Paso<Vec<CheckRunApi>> }`:
  1. `GET commits/{rama}` (`Endpoint::Commit`) para fijar el SHA y leer `parents`.
  2. Check-runs de ese SHA (`Endpoint::CheckRuns`).
  3. Con dos padres, también los del segundo padre (cabeza del PR mergeado), sumados.
- Lo usan los dos sitios que hoy leen los check-runs de la cabeza de `develop`: `preparar_puertas` (1241-1249) y `puertas_de_rama` (1385-1399, de donde sale `checks_publicados` que `doctor/plataforma.rs:148-164` convierte en `check-sin-publicar`). Arreglar solo uno sería Duplicación (4D).

**Orden de construcción.** 1) Adenda de ADR. 2) Perfil del lint y su test. 3) `docs/ci/carril.md` y cabecera de `carril.yml`. 4) Helper en `github.rs` y test con `http_mock`. 5) E2E: llamador en la rama por defecto del repo E2E, borrar la política 33943, un PR, e `init --aplicar-puertas` sobre `develop` integrado con merge commit, sin fast-forward.

**Alternativas descartadas.**
- `pull_request` directo: reabre la amenaza A8 de F1-8. No.
- Disparador propio `carril-disparo`: dos ficheros por proyecto y otro perfil de lint; solo si `verificacion` pudiera no correr en algún PR.
- Leer «el PR mergeado» (`commits/{sha}/pulls`): endpoint nuevo y búsqueda ambigua. El segundo padre es exacto porque el ruleset solo admite merge (`puertas.rs:375`).

## Qué se extiende y qué se crea

- Se extiende `.github/workflows/carril.yml`: solo el comentario de uso.
- Se extiende `docs/ci/carril.md`, «Llamador» (34-55): YAML nuevo; en «Límites», que los PR de forks no tienen `carril`. Junto con el diagnóstico `CHECKS_SIN_ORIGEN_VISTO` (`i18n/catalogo/plataforma.rs:393-396`), que debería decir «cabeza de develop o el PR que la integró».
- Se crea el perfil `LLAMADOR_CARRIL` en `xtask/src/workflows.rs` junto a `LLAMADOR_REVISION` (464): `eventos: ["workflow_run"]`, `sin_escritura: false`, `herencia_admitida: None`.
- Se crea un test que extraiga el llamador de `docs/ci/carril.md`, como `llamador_de_revision_ia_hereda_solo_hacia_revision_ia` (3463).
- Se extiende `CommitApi` (`github.rs:308`) con `#[serde(default)] parents: Vec<{sha}>`.
- Se crea el helper `checks_de_cabeza`; `Endpoint::CheckRunsDeRama` queda sin uso y se borra.
- No se toca `puertas.rs`, ni `gitlab.rs`, ni nada que genere workflows (no hay).

## Límites que cruza

- ADR: F1-8 D2 / D1b «`carril` en `pull_request_target`» (`docs/adr/F1-8-seguridad-modelo-de-amenazas.md:113, 362, 391, 520`), F1-5 decisión 6 (465), F1-10 (30). Hace falta adenda a F1-8 D2: `carril` pasa a `workflow_run`.
- Contrato con los proyectos: el llamador cambia y hay que reemplazarlo en la rama por defecto (en el E2E, `main`).
- Frontera `plataforma` → `doctor`: cambia el contenido de `ReglasLeidas.checks_publicados`, no su tipo.
- Permisos en `aplicar-puertas`: se añade lectura de `commits/{ref}` (`contents: read`).
- Coste: de 1 a 2-3 peticiones, sin crecer con los datos.

## La decisión de diseño que más me preocupa

Colgar `carril` de `workflows: [verificacion]`: acopla un check obligatorio al `name:` de otro workflow y a que corra en todos los PR. Si se renombra o se salta con filtros de rutas, `carril` no se publica y `develop` se bloquea sin diagnóstico. Es el acoplamiento que ya acepta `revision-ia`; si `verificacion` puede faltar, la respuesta es el disparador propio, y debe decidirlo explícitamente el unificador.

## Suposiciones no verificadas

- Que `workflow_run` no lo bloquea la misma política por defecto que `pull_request_target` (se confirma con el run E2E sin la política 33943).
- Que el check-run de `workflow_run` con `GITHUB_TOKEN` lleva `app.id = 15368`.
- Que `verificacion` corre siempre en los PR del E2E, sin filtros `paths:`.
- Que en GitLab no pasa lo mismo (`gitlab.rs:1079`).
- Que no hay «guía de init» aparte: `--aplicar-puertas` solo aparece en `referencia.md` y los ADR.
