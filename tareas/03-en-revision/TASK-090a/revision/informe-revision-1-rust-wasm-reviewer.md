# Informe de revision — TASK-090a (ronda 1)

- Commit revisado: 4a63f6fc2da6ede0da8c819e480ef4f46718f114
- Revisor: rust-wasm-reviewer (general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/terminar/mod.rs (resumen_de) y crates/tc2/tests/terminar.rs | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/estimacion/duracion.rs (fila_de) | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/metricas/resumen.rs (texto) | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/terminar/mod.rs (paso, segundo traer) | implementacion |

**IMP-1.** Ningun test cubre que la `## Duracion` llegue a `Resumen.duracion` en `finish`. El test de integracion solo comprueba `resumen.id` y `resumen.rondas`, y la fixture no tiene cifras. El mutante `let duracion = None;` en `resumen_de` sobrevive: lib 665 OK y terminar 12 OK. Asi se podria romper el criterio 4 con la suite en verde. Propuesta: comprobar `resumen.duracion` en los dos `finish` (el primero y el repetido).

**MEN-1.** `error_min` se redondea aparte de `estimado_min` y `real_min`. Con `estimado 51.6` y `real 40.4` la fila queda `52 | 40 | 11`, y la resta no cuadra (test temporal, ejecutado una vez). Propuesta: documentarlo o calcular el error con los minutos ya redondeados.

**MEN-2.** La guarda `d.motivo.is_none()` es redundante con lo que escribe `duracion::escribir`, que nunca pone motivo y filas a la vez. El mutante que la quita sobrevive. En la practica es un mutante equivalente.

**MEN-3.** Hay un segundo fetch despues del merge solo para releer el `git log`. Si falla, la seccion pone `historia: sin-log`. Es correcto y esta documentado, pero cuesta un fetch mas por `finish`. Se ha revisado leyendo el codigo; el caso de carrera no se reprodujo.

Reproduccion:

- Clon propio con su `CARGO_TARGET_DIR`, borrado al terminar.
- `cargo test -p tc2 --locked --lib`: 665 OK. `--test terminar`: 12 OK.
- clippy `-D warnings` y `fmt --check`, limpios.
- 16 mutantes: sobreviven dos (IMP-1 y MEN-2) y otro no compilo.

## Estado de los hallazgos

- IMP-1, corregido en 834bd7ed: el test de integracion comprueba que `resumen.duracion` trae el motivo en los dos `finish`. El mutante `duracion = None` ahora muere.
- MEN-1, corregido en 834bd7ed: `error_min` es la resta de los minutos redondeados. Lo cubre el test `el_error_de_la_fila_cuadra_con_sus_minutos`, y su mutante muere.
- MEN-2, aceptado: es un mutante equivalente, porque `escribir` nunca pone motivo y filas a la vez. La guarda se queda como defensa ante un `## Duracion` editado a mano.
- MEN-3, aceptado: es una decision conocida. El fetch extra es necesario para que el `git log` tenga los commits recien mergeados; si falla, la seccion lo dice con `historia: sin-log`.

## Regla 4D

- Duplicacion: cumple. Los candidatos son por nombre o por un cuerpo trivial: `escribir_con`/`escribir`, `error_fase` y `fila_de_tarea` extraen codigo que ya existia y lo reutilizan.
- Desviacion: cumple. Solo cambian `terminar::orden` y `terminar_en` (devuelven el resumen), y los usos estan adaptados.
- Diluvio: cumple. Cada tipo nuevo tiene un uso real.
- Disfraz: IMP-1

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/mod.rs` (`traer`, `historia`), `estimacion/forma.rs` (`minutos`), `estimacion/historico.rs` (`Commits::leido`) y `estimacion/real.rs` (cabecera). Sin hallazgos.
