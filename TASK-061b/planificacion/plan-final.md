# Plan — TASK-061b: adaptador GitLab (parte b de TASK-061)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 40 min (de la rama abierta al cierre con merge; senales: un fichero de produccion, `gitlab.rs`; un fichero de tests, `plataforma_gitlab.rs`; retoque de la adenda F1-13; dos criterios; el flujo neutral ya existe y no se toca)

**Forma.** GitLab implementa el mismo trait `operaciones::EscribeEspejo` que GitHub (`github.rs:489-550`) y su `Plataforma::espejo_tablero` delega en `operaciones::espejo(self, self.con.personas(), titulo, cuerpo)`, como GitHub (`github.rs:876-877`). Toda la logica de la linea (validar, exigir la persona, marca y autor de la lista, numero menor, `sin-cambios`/`actualizado`, `duplicados`) se queda en `operaciones::espejo`: la misma linea byte a byte sale de la estructura; el adaptador solo traduce endpoints y JSON.

**Que se extiende (todo en `crates/tc2/src/plataforma/gitlab.rs`):**
1. **`Endpoint`** (lista cerrada, `gitlab.rs:109-200`): `IssuesAbiertos` (`GET {p}/issues?state=opened&per_page=100`), `CrearIssue` (`POST {p}/issues`), `EditarIssue(u64)` (`PUT {p}/issues/{iid}`). El comentario «Ningun `DELETE` ni `PATCH`» (`gitlab.rs:190-192`) sigue siendo cierto.
2. **Structs de respuesta** (dato no confiable, F1-8 Z2): `IssueGitLabApi { iid, description: Option<String> (default), author: Option<UsuarioApi> (default) }` e `IssueCreadoGitLabApi { iid }`. El autor reutiliza `UsuarioApi` y su `From` (`gitlab.rs:202-219`).
3. **`impl EscribeEspejo for GitLab`**, calcado del de GitHub: `persona()` con `self.exigir_persona(ESPEJO_TABLERO)`; `abiertos()` con `leer_paginas(..., Rol::Persona, PERMISO_LECTURA, ...)` (`iid` → `numero`, `description` → `cuerpo`, `author` → `autor`), sin filtro de MR; `crear()` con `POST {"title","description"}` y `traducir(..., PERMISO_ESCRITURA, ...)`, devuelve `iid`; `actualizar(n)` con `PUT {"description"}`.
4. **`impl Plataforma for GitLab`**: `espejo_tablero` delega en `operaciones::espejo`.
5. **Documentacion** (`docs/adr/F1-13-adaptador-de-plataforma.md`): la fila `espejo-tablero` de la tabla pasa de «(TASK-061b)» a las llamadas de GitLab, y la vineta «GitLab» de la adenda dice permisos, endpoints, fecha de comprobacion en la documentacion y «contra el mock, no contra GitLab real».

**Orden:** `Endpoint` y structs; `impl EscribeEspejo` y `espejo_tablero`; tests; adenda; `cargo test` y `cargo clippy -- -D warnings`.

**Frontera.** `operaciones.rs`, `mod.rs`, `conexion.rs`, `github.rs` y el catalogo i18n no se tocan. Coste: `/user`, una lista paginada (hasta `MAX_PAGINAS`) y como mucho una escritura.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (grep de `espejo|EscribeEspejo|IssueLeido|MARCA_ESPEJO` en `crates/`):
- `operaciones::espejo`, `EscribeEspejo`, `IssueLeido`, `ESPEJO_TABLERO`, `MARCA_ESPEJO` (`operaciones.rs:46-51, 122-205`): el flujo entero, sin copiarlo.
- `GitLab::exigir_persona` (`gitlab.rs:420`), `GitLab::ep` (`:416`), `Conexion::{leer_paginas, pedir, traducir, parsear, personas}`.
- `UsuarioApi` y `From<UsuarioApi> for Usuario` (`gitlab.rs:202-219`); no se crea un `AutorApi`.
- Textos de permiso `PERMISO_LECTURA` y `PERMISO_ESCRITURA` (`gitlab.rs:41-44`): ningun texto i18n nuevo.
- Tests: `comun::adaptadores::{github, gitlab}`, `comun::http_mock::{Mock, Simulada, serie}`, las constantes y el helper `gitlab(mock, roles)` de `plataforma_gitlab.rs`, y como forma del test cruzado `carrera_de_abrir_pr_da_la_misma_linea` (`plataforma_gitlab.rs:468-519`).

Nuevo, con motivo:
- `IssueGitLabApi` e `IssueCreadoGitLabApi`: GitHub usa `number`/`body`/`user`/`pull_request` y GitLab `iid`/`description`/`author`; un struct con `serde(alias)` mezclaria las dos API.
- Helper de test `issue_gl(iid, id, autor, cuerpo)` en `plataforma_gitlab.rs` (el `issue()` de `tests/plataforma.rs` da la forma de GitHub).
- **No se crea** `tests/plataforma_espejo.rs` (Diluvio para un test; ver D3).

Senalado y no tocado: con GitLab hecho, el defecto `no-soportada` de `Plataforma::espejo_tablero` y el texto `ESPEJO_NO_SOPORTADO` ya no los usa ningun adaptador real (ver D1).

## Lo que el rol no cubrio

Planificado con un solo rol (arquitectura). No se ha revisado en detalle: limite de tamano de `description` en instancias antiguas, issues confidenciales, permisos de edicion segun el rol (Guest, Reporter, autor) y paginacion por `Link` frente a keyset en issues. Reglas de dominio: nada nuevo (el cuerpo es de TASK-061c).

Contra los criterios:
- **C1 (misma linea en crear, sin cambios y actualizar):** cubierto por la forma y por `misma_linea_en_las_dos`.
- **C2 (sin persona, GitLab no llama; test y clippy en verde):** cubierto por `exigir_persona` y el token de `Rol::Persona`; `cargo test` y `clippy` al cerrar.

Suposiciones sobre la API de issues de GitLab, **comprobadas por quien orquesta en la documentacion** (<https://docs.gitlab.com/api/issues/>, Context7, 2026-12-08), no contra GitLab real:
- **S1 (comprobada).** Listado `GET /projects/:id/issues?state=opened` (`opened` o `closed`, no `open`). La paginacion por `Link` con `per_page=100` es la comun del adaptador (no se ha visto en la pagina de issues).
- **S2 (comprobada en la forma).** La respuesta del listado son issues (sin campo de MR); no hace falta el filtro de `pull_request` de GitHub.
- **S3 (comprobada).** El numero por proyecto es `iid`; se edita con `PUT /projects/:id/issues/:issue_iid`; la respuesta de `POST /projects/:id/issues` trae `iid` (y un `id` global distinto).
- **S4 (comprobada).** El cuerpo es `description` (puede venir `null`), limitado a 1 048 576 caracteres; crear acepta `title` y `description`, editar `description`.
- **S5 (comprobada).** `author` trae `id` y `username` (sin `bot` en los ejemplos): con `#[serde(default)]` vale `false`, y `es_persona` compara por `id`.
- **S6 (sin comprobar).** El rol minimo para crear y editar issues; se reutiliza `PERMISO_ESCRITURA` («api y Developer»), que pide de mas pero no de menos (D2).

## Riesgos aceptados y que los contiene

- **La API real difiere del mock** (arquitectura): lo contiene la comprobacion en la documentacion y decir en la adenda «contra el mock, no contra GitLab real». Sin e2e: crearia issues reales en el proyecto de pruebas.
- **Mensaje de permiso que pide de mas** (S6): se acepta; no bloquea a quien tiene Developer y evita un texto nuevo.
- **Confundir `id` con `iid`**: los mocks usan `id` distinto de `iid` (p. ej. `id: 9041`, `iid: 41`), asi la linea y la ruta del `PUT` cambian si se usa el campo equivocado.
- Los riesgos aceptados en TASK-061a (duplicados por carrera, issue cerrado a mano, marca citada por una persona de la lista, limite de tamano) valen igual: los decide el flujo neutral.

## Plan de pruebas

Tests nuevos, todos en `crates/tc2/tests/plataforma_gitlab.rs`, contra `Mock` y sin red. Ninguno pesado. 3 tests para 2 criterios.

**C1 — misma linea byte a byte en crear, sin cambios y actualizar**
1. **`misma_linea_en_las_dos`**: por escenario (crear, mismo cuerpo, cuerpo distinto), un mock de GitHub y otro de GitLab equivalentes (`number: 41` frente a `iid: 41` con `id: 9041`; mismo autor de la lista; en GitHub un PR con la marca, en GitLab un issue con la marca de autor de fuera). Compara `salida(false)` y `salida(true)` de las dos, fija la linea esperada y el registro de GitLab (`GET /api/v4/user`, `GET {P}/issues?state=opened&per_page=100`, `POST {P}/issues` con `{"title","description"}` o `PUT {P}/issues/41` con `{"description": v2}`). *Mutaciones*: `id` en vez de `iid`; `body` en vez de `description`; editar con `POST`; `state=open`.
2. **`espejo_tablero_gitlab_pagina_y_errores`**: espejo propio en la pagina 2 sin crear otro; `description: null` no rompe; 403 en el `GET` y en el `POST` da `espejo-tablero denegada` con el permiso de GitLab y sin `TOKEN`. *Mutaciones*: leer solo la primera pagina; `PERMISO_LECTURA` en `crear`.

**C2 — sin persona, GitLab no hace ninguna llamada**
3. **`espejo_tablero_gitlab_sin_persona_no_llama`**: con solo `Rol::Agente`, `rechazada motivo=identidad falta=persona` y cero llamadas; cuerpo sin marca, `uso motivo=cuerpo-sin-marca` sin llamar; persona fuera de la lista, `rechazada motivo=identidad` con solo `GET /api/v4/user`. *Mutaciones*: `Rol::Agente` en `abiertos()`; `persona()` que devuelva `Ok(())`.
`cargo test` y `cargo clippy -- -D warnings` en verde se comprueban al cerrar.

## Lo que necesita decision de una persona

**El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Ya decidido y no se reabre: escribe la persona con su token; un unico issue con el texto de `board`; adenda a F1-13 aceptada.

- **D1. Defecto `no-soportada` del trait.** (a) Dejarlo (recomendada: patron del trait, protege a un tercer proveedor). (b) Quitar el defecto y `ESPEJO_NO_SOPORTADO` (toca `mod.rs` y el catalogo, fuera del objetivo).
- **D2. Texto de permiso de escritura en GitLab.** (a) Reutilizar `PERMISO_ESCRITURA` (recomendada: sin texto nuevo). (b) Texto propio con el rol minimo (texto i18n nuevo es/en).
- **D3. Sitio del test cruzado.** (a) `plataforma_gitlab.rs`, junto a `carrera_de_abrir_pr_da_la_misma_linea` (recomendada). (b) `tests/plataforma_espejo.rs` nuevo.

**Respuestas de la persona (2026-12-08):**
- D1: se deja el defecto `no-soportada` del trait.
- D2: se reutiliza `PERMISO_ESCRITURA`.
- D3: el test cruzado va en `plataforma_gitlab.rs`.

La duracion (40 min) no pasa de 60: sin troceo.
