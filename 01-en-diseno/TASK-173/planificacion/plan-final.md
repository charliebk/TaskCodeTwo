# Plan — TASK-173: tc2 finish encola en la merge queue

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 90 min (de la rama abierta al cierre con merge; senales: 2 ficheros de codigo, `plataforma/github.rs` y su catalogo, y 2 de tests, `tests/plataforma.rs` y `tests/terminar.rs`; 2 criterios; una capa nueva, la llamada GraphQL)

La decision de encolar va dentro de `merge-pr` de GitHub (`GitHub::merge_con`,
solo sin lote), asi `finish` y `release`, que ya llaman a `merge_pr` por
`terminar::integrar_pr`, la heredan sin tocar su flujo:

1. Tras leer el PR (abierto y con el head evaluado, como hoy), se leen las
   reglas de la rama base (`GET /repos/{repo}/rules/branches/{base}`, el
   endpoint que ya usa `estado-puertas`). Una regla de tipo `merge_queue`
   significa cola activa. 404 o el aviso de plan: sin cola (lo de hoy); otro
   fallo, el informe traducido de siempre.
2. Sin cola: el `PUT .../merge` de hoy, sin cambios (C2).
3. Con cola (C1), por GraphQL (`POST /graphql`, endpoint nuevo
   `Endpoint::Graphql`):
   - consulta `repository(owner,name).pullRequest(number){id isInMergeQueue
     mergeQueueEntry{position}}`;
   - si ya esta en la cola: `merge-pr esperando motivo=en-cola pr=N
     posicion=P` (repetir `finish` no vuelve a encolar);
   - si no: mutacion `enqueuePullRequest(input:{pullRequestId,
     expectedHeadOid: sha evaluado})` y la misma linea `esperando`;
   - `errors` de GraphQL o respuesta sin los campos: `rechazada
     motivo=cola-rechazada` (sin copiar el texto externo) o `invalida`.
4. `finish` ya propaga la espera de `integrar_pr` sin escribir el estado
   (como con las puertas pendientes): queda `esperando` con `pr=` y
   `rama=`. Cuando GitHub mergea, el PR deja de estar abierto y el siguiente
   `finish` entra por la rama «sin PR» que ya existe (la rama esta en
   `origin/<base>`) y cierra la tarea.

## Reutilizacion (Regla 4D)

- Se reutiliza: `Endpoint::ReglasRama` y `ReglaApi` (tipo de regla),
  `es_aviso_de_plan`, `con.pedir`/`con.parsear`/`traducir`/`invalida`,
  `merge_fallido`, el camino de espera de `terminar::integrar_pr` y la
  rama «sin PR» de `finish`.
- Se crea: `Endpoint::Graphql` y la funcion `encolar` en `github.rs`, con
  sus structs de respuesta; un texto `COLA_RECHAZADA` y la descripcion de
  `en-cola` en el catalogo. No hay cliente GraphQL previo.

## Riesgos aceptados y que los contiene

- Sin E2E con cola real (decision de Carlos: basta el mock): solo repos de
  organizacion o Enterprise la tienen. Se anota en el Resultado.
- Si la cola mergea con squash, la rama no queda en `origin/<base>` y el
  `finish` siguiente daria `sin-pr`: fuera de alcance (tc2 usa el merge
  commit), se anota.
- GitLab (merge trains) queda fuera.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 (con cola, encola en vez de mergear): 2 tests.
  - `tests/plataforma.rs` contra el mock: reglas con `merge_queue`,
    `pullRequest` fuera de la cola -> mutacion con `pullRequestId` y
    `expectedHeadOid`, linea `esperando motivo=en-cola`, ningun `PUT`;
    ya en la cola -> `esperando` sin mutacion; `errors` -> `cola-rechazada`.
  - `tests/terminar.rs` con el doble: `merge_pr` en `esperando motivo=en-cola`
    deja `finish` en `esperando` con `pr=` y la tarea `en-revision`.
- C2 (sin cola, mergea por la API): 1 test en `tests/plataforma.rs`:
  reglas sin `merge_queue` (y 404) -> `PUT .../merge` y `merge-pr ok`; los
  tests de merge existentes siguen en verde sin cambios.
- Ningun test pesado.

## Lo que necesita decision de una persona

Decidido por Carlos (2026-12-09): entera sin trocear, pese a pasar de la
hora; las pruebas contra el mock HTTP bastan, sin E2E con cola real.
