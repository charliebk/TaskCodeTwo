# Informe de revision — TASK-181 (ronda 1)

- Commit revisado: f1f3f260
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/tarea/modelo.rs:184 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/ciclo/mod.rs:224 | implementacion |

**IMP-1: `id_unico` comprobaba el id antes de contar los argumentos.** Con un id invalido y argumentos de mas, devolvia `id-invalido`; develop devolvia `argumentos-de-mas`. Afecta a review, auto, start, finish y liberar.

Reproduccion: binario de develop contra binario de la rama, 10 ordenes, 18 entradas, en texto y en `--json` (360 ejecuciones). Salen 30 diferencias, todas de este caso: `<orden> TASK-1 a`, `<orden> TASK-1 a b c` y `<orden> -- TASK-001`. Las cinco ordenes con `id_primero` son identicas a develop.

**MEN-1: quedaban copias del patron sin sustituir:**
- `ciclo::orden_pausa` (pausa y reanudar);
- `plan::orden_plan`;
- `plan::orden_approve`, que comprueba el literal `HITO` entre medias.

Lo demas, sin hallazgos:
- `id_primero` conserva el orden `sin-id`, `id-invalido`, resto.
- Los patrones de descartar, resultado, autorrevision, reasignar y plan guardar cubren los mismos casos.
- `fmt` y `clippy` estan limpios, y `cargo test -p tc2 --lib` da 700 pasados.
- Mutantes: 3, todos muertos.

## Regla 4D

- Duplicacion: quedaban las copias de MEN-1
- Desviacion: IMP-1
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/lib.rs`: solo el despacho y las pruebas de uso, para localizar las ordenes.

## Estado de los hallazgos

- IMP-1, corregido en bcc30dab: `id_unico` devuelve `argumentos-de-mas` con mas de un argumento antes de mirar el id, como el `match` original. Se anade el caso `TASK-1 x` al test del helper; el mutante que quita el control lo pone rojo.
- MEN-1, corregido en bcc30dab: `orden_pausa` (pausa y reanudar) y `orden_plan` usan `id_primero`. `orden_approve` se queda como esta: entre el id y el resto comprueba `HITO` con su propio motivo, y no repite el patron.
