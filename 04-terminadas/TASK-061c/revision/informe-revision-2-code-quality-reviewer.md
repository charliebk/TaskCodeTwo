# Informe de revision — TASK-061c (ronda 2)

- Commit revisado: 172cdb1f230e9410c8e5f9e2e45b2ff4d49645e9
- Revisor: code-quality-reviewer (agente independiente, general-purpose haiku, verificacion acotada)
- Veredicto: aprobada

Pase acotado al delta de la correccion (8ebdcd4..172cdb1f: espejo.rs, catalogo tablero.rs, tests/tablero.rs, ADR). Veredicto propuesto por el revisor: aprobada.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/tests/tablero.rs (espejo_se_niega_sin_escribir) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/espejo.rs (`escribir`, enum `Fallo`) | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/lib.rs:799-803 (`orden_tablero`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. Sin hallazgos nuevos: ningun fallo abierto por la correccion.

- **MEN-1, corregido.** El test nuevo cubre las tres ramas: frescura en stderr y rechazo sin escribir (`sin-frescura` con `remoto=`/`sincronizado=` y cero peticiones al mock), argumentos de mas por el binario (`uso`) y `Consulta::NoConfigurada` (`motivo=plataforma`).
- **MEN-2, corregido de forma estructural.** El aviso solo existe en `Fallo::SinFrescura` y la frescura se comprueba antes de hablar con la plataforma: ningun otro rechazo se da con estado viejo.
- **MEN-3, corregido por test.** `lib.rs` no cambia; el test pasa por el binario con `espejo x` y el mutante que quita el brazo `espejo::NOMBRE` lo pone en rojo. El brazo explicito queda como mejora opcional.

## Reproduccion

Clon temporal en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-061c-r2-cq` con `CARGO_TARGET_DIR` propio, borrado al terminar; repo original sin tocar.

- `cargo test -p tc2 --test tablero`: 11 passed, 0 failed.
- Mutantes sobre `espejo_se_niega_sin_escribir`, todos MATADOS: anular la comprobacion de frescura; anular el rechazo de argumentos; `motivo=plataforma` por `motivo=identidad`; quitar el brazo `espejo::NOMBRE` de `lib.rs`; quitar el aviso a stderr.
- No ejecutados: suite completa, clippy y fmt (fuera de lo pedido).

Notas: el rechazo sin `origin` respondiendo es decision de la persona, documentada en el ADR. La frescura va antes que la identidad (un agente con estado viejo recibe `sin-frescura`); coherente, sin efecto en seguridad.

## Regla 4D

Duplicacion, Desviacion, Diluvio y Disfraz: cumple. `Fallo` con dos variantes es lo minimo; el test aserta codigo, motivo, cero peticiones, stderr y salida exacta.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/lib.rs` (790-810): el despacho de MEN-3.
- `crates/tc2/src/tablero.rs` (`tablero_en`) y `crates/tc2/src/estado/frescura.rs` (`aviso`, `porque`): semantica de la frescura.
- `crates/tc2/tests/comun/{mod,remoto,http_mock}.rs`: helpers del test nuevo.
