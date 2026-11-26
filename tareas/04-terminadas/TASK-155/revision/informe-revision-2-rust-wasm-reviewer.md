# Informe de revision — TASK-155 (ronda 2)

- Commit revisado: 085de3b06000337d93827e4f770fc163dfd2ea65
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/estado/tareas.rs:41 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos nuevos CRITICOS ni introducidos por la correccion.

### IMP-1 — corregido

- Comprobacion: `git grep -nE 'Fallo::rechazada\(' -- crates/tc2/src` no deja ningun `Fallo::rechazada(` seguido de `.con("id"` (ni en la misma linea ni en las seis siguientes). Las unicas ocurrencias de `con("id"` en produccion son de `Informe` y de `Mensaje` de otras operaciones, no de rechazos de tarea. El unico `Fallo::rechazada(motivo, m.con("id", id))` que queda es el propio cuerpo de `Fallo::de_tarea` (`estado/transaccion.rs:58-60`).
- Los dos cierres de `estado/tareas.rs` (lineas 41 y 71) son ahora `|motivo, m| Fallo::de_tarea(motivo, m, id)`; `por_estado` usa `Fallo::de_tarea` (`tareas.rs:130`); `ciclo/liberar.rs` (`activa`, `requiere-persona`), `revision/mod.rs` (`sin-rama`, `carril-no-soportado`, `sin-worktree`) y `toma/mod.rs` (`rama-invalida`, `tipo-release`) usan `de_tarea`.
- Orden de claves: en los sitios tocados el `id` pasa a ir al final del `Mensaje`. No cambia la salida: `Mensaje::con` guarda pares (nombre, valor) y el texto se rellena por nombre (`i18n/mod.rs`), no por posicion; no hay claves duplicadas ni tests de orden de salida que fallen (suite en verde).
- Nota (no es hallazgo): quedan dos cierres locales de una linea en `estado/tareas.rs` que delegan en `de_tarea`. Son la misma expresion repetida dos veces pero ya no duplican el formato del rechazo, que vive en un solo sitio.
- Reproduccion: suite completa en verde (ver abajo); el mutante de la ronda 1 sobre `de_tarea` pasa a afectar a todos los rechazos de tarea (ya no hay ruta que lo esquive).

### MEN-2 (ruta de `cambio_de_fase`) — verificado en el clon

- El test `cambio_de_fase_pone_la_fecha_y_la_fila` usa ahora `t.id` = `TASK-070` y pide la ruta `TASK-007/tarea.md`. Mutante `format!("{}/tarea.md", t.id)` en `estado/tareas.rs:114`: `cargo test -p tc2 --lib cambio_de_fase` falla (left `TASK-070/tarea.md`, right `TASK-007/tarea.md`). Mutante muerto. Revertido en el clon.

## Regla 4D

- Duplicacion: cumple (IMP-1 corregido: el formato del rechazo de tarea vive en `Fallo::de_tarea`; quedan dos cierres de una linea que delegan)
- Desviacion: cumple (la correccion solo cambia llamadas a `de_tarea`; sin cambios de comportamiento ni de alcance)
- Diluvio: cumple (`de_tarea` es un atajo de una linea que sustituye 9 construcciones `Fallo::rechazada(.., .con("id", id))`)
- Disfraz: cumple (el test de la ruta distingue `id` del pedido y del frontmatter; el mutante que lo viola queda en rojo)

## Reproduccion

- Clon de la rama `fix/task-155-regla-4d-preambulo-de-ordenes-con-dueno` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-155-r2\clon`, HEAD `0c82f02` (= 085de3b mas el commit de la peticion de revision 2, que solo anade ficheros de `tareas/`; el codigo revisado es el de 085de3b).
- Suite: `cargo test --workspace --no-fail-fast` una vez, exit 0: 51 binarios de test, **886 ok, 0 fallidos, 13 ignorados** (coincide con la ronda 1 y con la tarea).
- Mutante propio sobre `cambio_de_fase` (ver MEN-2): rojo.

## Revisado sin hallazgos

- `git grep` de `Fallo::rechazada(` con `con("id"` en `crates/tc2/src`: vacio, como pide la peticion.
- Firma y cuerpo de `Fallo::de_tarea` (`estado/transaccion.rs:58-60`): equivalente a los cierres que sustituye.
- Ordenes `activa` / `requiere-persona` de `liberar.rs`: mismas claves y misma causa; solo cambia el sitio de `id` en la lista interna.

## Lecturas fuera del contexto permitido

- crates/tc2/src/estado/transaccion.rs (`Fallo::de_tarea`, `Fallo::sobre`): para verificar el cuerpo del helper y el efecto sobre el informe.
- crates/tc2/src/i18n/mod.rs (`struct Mensaje`, `con`): para confirmar que las claves del mensaje se rellenan por nombre y no por posicion.
- `git grep` sobre `crates/tc2/src` (usos de `Fallo::rechazada` y `con("id"`): comprobacion pedida por la peticion.
- tareas/03-en-revision/TASK-155/tarea.md (linea 58, recuento de la verificacion): para contrastar el recuento.
- El informe de ronda 1 (`informe-revision-1-rust-wasm-reviewer.md`) y su seccion «Respuesta a la ronda 1»: para comprobar IMP-1 y MEN-2.

## Alcance y nota

- La ronda 2 solo verifica IMP-1 y el MEN-2 de ruta; no se revisa el resto de la rama ni los MENORES de la ronda 1 (se comprueban fuera de este informe).
- No se compilo a `wasm32`: el diff es del crate nativo `tc2`; no aplica el limite JS-WASM.
