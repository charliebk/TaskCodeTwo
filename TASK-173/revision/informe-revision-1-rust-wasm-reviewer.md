# Informe de revision — TASK-173 (ronda 1)

- Commit revisado: 9b12aa1d39989810397f7b2f63e789c6bf8ced58
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/plataforma/github.rs:644 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/tests/plataforma.rs:1650 | implementacion |

**MEN-1: la ruta GraphQL no sirve para GitHub Enterprise Server.** `Endpoint::Graphql` da `/graphql` y `llamar` hace `base + ruta` (`http.rs:252`). Con una base GHES (`https://host/api/v3`, que `deteccion.rs` admite) queda `https://host/api/v3/graphql`; la documentacion de GitHub dice `https://HOSTNAME/api/graphql`. Deducido por lectura, sin GHES real; no empeora lo de antes (con la cola activa el merge por la API tampoco funcionaba). Correccion: derivar la ruta GraphQL de la base quitando `/v3`, o aceptarlo y anotarlo (el plan solo cubre github.com).

**MEN-2: ramas nuevas sin test que las mate.** Mutantes supervivientes: M1 quitar la guarda `lote.is_none()` (el mock da 404 a las reglas sin registrar), M4 quitar `es_aviso_de_plan` en `cola_activa`, M7 ignorar `!r.exito()` en `graphql`, M8 ignorar `!r.exito()` al leer las reglas, M11 `pullRequest: null` sin `errors` debe dar `invalida`. Correccion: un test pequeno por rama.

Ninguno bloquea el cierre.

### Reproduccion

- Clon con `CARGO_TARGET_DIR` propio: `--test plataforma` 16/16, `--test terminar` 15/15, `--lib plataforma::` 39/39; `fmt --check` y `clippy -D warnings` limpios.
- API contrastada con la documentacion publica de GitHub: `enqueuePullRequest(pullRequestId: ID!, expectedHeadOid: GitObjectID)` devuelve `mergeQueueEntry`; `isInMergeQueue: Boolean!`, `mergeQueueEntry.position: Int!`; `merge_queue` es un tipo de regla de repositorio (la pagina de `rules/branches` no enumera tipos: deducido de la de rulesets).
- 11 mutantes sobre `github.rs`: 6 muertos (tipo `merge_queues`, 404 deja de ser sin cola, sin mirar `isInMergeQueue`, ignorar `errors`, `sha` vacio, sin `posicion`), 5 supervivientes (MEN-2).
- Sin `unwrap` ni `expect` en el diff; carpeta borrada.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-2

## Lecturas fuera del contexto permitido

- `plataforma/http.rs:252`, `conexion.rs`, `errores.rs`, `operaciones.rs` y `deteccion.rs`: composicion de la URL (MEN-1) y comportamiento de `es_aviso_de_plan`, `traducir`, `invalida`, `merge_fallido`.
- `docs.github.com` (GraphQL de pull requests, REST de reglas, guia de GHES): verificar la API, como pedia el encargo.

## Estado de los hallazgos

- MEN-1, aceptado: cambiar la composicion de la URL del cliente HTTP para GHES excede la tarea (el plan cubre github.com y no hay GHES con que probarlo); queda anotado en el Resultado como limite.
- MEN-2, corregido en da9eb2fe: test `cola_ramas_de_lote_plan_y_fallos` (lote con `merge_queue` sigue con `PUT`, aviso de plan es sin cola, otro 403 en las reglas y 401 de GraphQL dan `denegada` sin `PUT`, `pullRequest` nulo sin `errors` da `respuesta-invalida`); los cinco mutantes M1, M4, M7, M8 y M11 quedan muertos.
