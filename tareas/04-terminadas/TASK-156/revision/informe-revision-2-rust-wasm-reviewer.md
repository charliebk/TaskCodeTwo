# Informe de revision — TASK-156 (ronda 2)

- Commit revisado: df6d10dbd6212995a75bf2e87794c6f1b9283374
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/seleccion/orden.rs:243 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/revision/mod.rs:208 | implementacion |

Verificacion de la ronda 2 (sin hallazgos nuevos):

- IMP-1 (`no_se_lee` unificada): queda un unico `no_se_lee` en `crate::lectura`, con el parametro `ruta_en_linea`. Se comparo cada llamador con su version anterior: `init`, `desinstalar`, `config`, `actualizar_cli`, `version` y `lib.rs` conservan `ruta=` donde lo ponian; `seleccion`, `revisoras`, `hallazgos` y `desinstalar` (ruta de HKCU) mantiene la misma linea de salida. No quedan `fallo_io` ni helpers locales.
- IMP-2 (`review` con `con_dueno`): tests nuevos `review_de_una_tarea_de_otra_persona_dice_quien_la_lleva` y `review_de_una_tarea_de_formato_1_da_su_arreglo`. Mutante: `return Err(estado::con_dueno(i, ...))` -> `return Err(i)` y `_ => return Err(estado::con_dueno(gr, ...))` -> `_ => return Err(gr)`; `cargo test -p tc2 --test revision` pasa de verde a 2 fallos (5 ok, 2 failed). Muere.
- Suite: `cargo test --workspace --no-fail-fast` en el clon de `fix/task-156-regla-4d-alta-importar-y-regeneracion-de` (HEAD ec5e194, que solo anade la peticion sobre df6d10d): 51 binarios de test, 893 ok, 0 fallidos, 13 ignorados (ronda 1: 889 ok).
- `cargo fmt --all --check`: sin salida, codigo 0.
- Los tests de MEN-1 (`--rutas` y `--tarea-fichero` por encima de `TOPE_RUTAS`) estan en `seleccion.rs` y `revisoras.rs`; no se han mutado. MEN-2 y MEN-3 los comprueba quien coordina.
- Limite JS-WASM: no aplica (crate nativo, sin `wasm-bindgen`).

## Regla 4D

- Duplicacion: cumple (el `no_se_lee` local de `seleccion` y el `fallo_io` de `hallazgos` se sustituyen por el de `lectura`)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (IMP-2 cubierto por tests que mueren con el mutante)

## Lecturas fuera del contexto permitido

- crates/tc2/src/estado/dueno.rs: funcion `con_dueno` y `con_arreglo`, para verificar el mutante de IMP-2.
