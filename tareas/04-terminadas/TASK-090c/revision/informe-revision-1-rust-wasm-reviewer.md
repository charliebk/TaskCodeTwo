# Informe de revision — TASK-090c (ronda 1)

- Commit revisado: 1a09530c8e6f6edbb5159d5f8e1572e788514226
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/lote/mod.rs:1004 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — La guarda de merge parcial de `Lote::fin` no tiene red de tests

- El bucle de `fin` espera (`esperando motivo=merge-pr`) en cuanto el `sha` de una `integrada` no esta en `origin/develop` (`mergeado = false; break;`).
- Mutante: `mergeado = false; break;` cambiado por `continue;`. Con el, `fin` daria por mergeado el lote si solo el ultimo `sha` esta en `develop` y cerraria las tareas antes de tiempo. `cargo test -p tc2 --test lote fin_` pasa 2 de 2 con el mutante.
- El caso real es poco probable (todas las integradas entran con el mismo merge del PR final), pero la guarda protege una escritura y no tiene prueba que falle sin ella.
- Correccion sugerida: un test con un `sha` de `integrada` ajeno a `develop` que compruebe que `fin` sigue en `esperando` y no cierra nada.

### Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo	ask-090c-r1-rust`, checkout en `1a09530c`, `CARGO_TARGET_DIR` propio.
- `cargo test -p tc2 --lib lote::`: 32 pasan. `cargo test -p tc2 --test lote`: 12 pasan (242 s).
- `cargo fmt --check` sin diferencias; `cargo clippy -p tc2 --all-targets --locked -- -D warnings` sin avisos. Sin `wasm32`: el diff no toca WebAssembly.
- Mutantes: M1 orden C/I/M, M2 fase `agente`, M3 sin filtrar `fuera`, M4 estimado y real cruzados, M5 error medio con 2 integradas, M7 sin `con_commits`: muertos. M6 (`break` por `continue` en la guarda de merge): sobrevive (MEN-1).
- Casos extremos: sin `## Duracion` sale «no disponible»; `relativo` usa base `max(real, 1)`, sin `inf` ni NaN.
- Carpeta borrada, sin procesos en marcha.

### Revisado sin hallazgos

- `filas_del_lote` pasa a `Result` y sus dos usos propagan con `?`; sin `unwrap` ni `panic` nuevos fuera de tests.
- `fin`: una transaccion por tarea con la `Terminar` de `finish`; una rechazada no bloquea a las demas; repetir converge a `sin-cambios`.
- Informe: `-` sin dato, reconciliadas en el error medio, sin la fila `agente`, sin «Hallazgos sin corregir».
- `informes_de` borrado sin usos restantes.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple, salvo la red de tests de MEN-1

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estimacion/duracion.rs` y `estimar.rs`: calculo de `relativo` (sin hallazgo).
- `crates/tc2/src/git/mod.rs` (`contiene`): semantica de la guarda de merge.

## Estado de los hallazgos

- MEN-1, corregido en 67708ab4: `fin_cierra_las_integradas_con_duracion` mergea en `develop` solo el `sha` de la primera integrada y comprueba que `fin` sigue en `esperando motivo=merge-pr` sin cerrar ninguna. El mutante M6 (`break` por `continue`) ahora muere. La correccion es un test en `crates/tc2/tests/lote.rs` (la guarda de `lote/mod.rs:1004` no cambia), por eso `verificar-menores`, que solo mira el fichero de la columna, lo dejo en `menores-pendientes.md`.
