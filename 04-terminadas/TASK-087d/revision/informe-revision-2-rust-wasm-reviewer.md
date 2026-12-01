# Informe de revision — TASK-087d (ronda 2)

- Commit revisado: 71a8c9ae9a009e319bb054ad41432cf6704d7d11 (HEAD de la rama al revisar: baec7648, que solo anade la peticion; el codigo no cambia entre ambos)
- Revisor: rust-wasm-reviewer (general-purpose, haiku, verificacion acotada)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/mod.rs:512 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Nota: no se abre ningun hallazgo nuevo. La unica diferencia de la ronda es un test (`crates/tc2/tests/lote.rs`, commit a87b1f79); el codigo de produccion no cambia.

### IMP-1 — verificado como corregido

Ningun test cubria llamar sin flags con el presupuesto ya en el diario. La ronda 2 anade al test `presupuesto_para_y_reanuda_ampliado` (lote.rs:957-967) una llamada con `sin_flags.presupuesto = Default::default()` tras el `lanzado`, que debe parar con `presupuesto-de-lote` y `presupuesto=1500`, sin escribir nada en el diario.

Comprobacion con el mutante de la linea 512 (`Some(d) => (self.p.presupuesto, ampliar(d.presupuesto(), self.p.presupuesto).1),`) en el clon:
- Con el codigo de la rama: `presupuesto_para` 1/1 verde.
- Con el mutante: 1 fallido, en lote.rs:961 (`motivo` distinto de `presupuesto-de-lote`). Es decir, el test ya detecta el defecto que reportaba IMP-1.

## Alcance

Ficheros del diff de la ronda: `crates/tc2/tests/lote.rs` (solo tests, +12 lineas) y la carpeta de tareas. Ningun fichero de produccion cambia, asi que no hay ampliacion de superficie ni de `unsafe`, `#[wasm_bindgen]` o dependencias. El limite JS-WASM no aplica (CLI nativo).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-087d-r2`, rama `feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in`, `CARGO_TARGET_DIR` dentro del clon. Clon borrado al terminar (sin cambios ni commits sin subir).
- `cargo test -p tc2 --test lote --locked -- presupuesto_para`: 1 passed, 0 failed (126,9 s).
- Mutante linea 512 (sustitucion de la rama `Some(d)`), mismo comando: 1 failed, panic en `crates/tc2/tests/lote.rs:961`, 0 passed (64,2 s). Rojo, como se pedia. Restaurado con `git checkout` en el clon antes de borrarlo.
- No se ejecutaron `cargo fmt`, clippy ni la suite completa: la peticion de la ronda acota la verificacion a los tests de lo que se verifica.

## Revisado sin hallazgos

- El nuevo bloque de test: la expectativa (`presupuesto-de-lote`, `1500`) se deriva del escenario anterior del propio test (el diario con `tokens` 1500 y el gasto de TASK-002), no de la salida de la implementacion. El estado queda como estaba: `publicado` igual al `diario` anterior.
- El `sin_flags` no es una parada pendiente (el diario de la ronda previa no tiene evento `parada`), asi que el camino es el de `ampliar` contra el diario, no el de `parado`. Coherente con el comentario de IMP-1.
- Las aserciones posteriores siguen validas: el bloque de `--reanudar` comprueba que hay exactamente un evento `presupuesto` con `tokens` 3000, y la llamada sin flags no escribe ninguno.
- Test nuevo frente a regresion: falla con el defecto (ver mutante), cumpliendo el criterio de que el test sea rojo si se revierte el cambio.

## Regla 4D

- Duplicacion: cumple (no hay helpers nuevos).
- Desviacion: cumple (sin cambios de firma).
- Diluvio: cumple.
- Disfraz: cumple (el test llama a `correr` y aserta motivo, presupuesto y diario).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/lote/mod.rs` (solo lineas 495-530): para localizar la linea 512 y el bloque que muta el mutante. Motivo: verificar que el mutante aplica sobre la rama de produccion correcta.
