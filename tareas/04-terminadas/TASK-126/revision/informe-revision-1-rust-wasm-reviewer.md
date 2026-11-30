# Informe de revision — TASK-126 (ronda 1)

- Revisor: rust-wasm-reviewer
- Commit revisado: 3ce1c1749b98e69625f810dc6607abb14fd36db9 (HEAD de la rama al clonar: 8f2faecc, solo peticion)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Descripcion | Estado |
|---|---|---|---|

## Alcance

Ficheros del diff Rust: `alta.rs`, `importar/mod.rs`, `lib.rs`, `toma/mod.rs`, `toma/operacion.rs`, `tests/estimacion.rs`. Sin cambios de firma exportada con `#[wasm_bindgen]` ni limite JS-WASM (crate CLI nativo).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-126-r1-rust`, `CARGO_TARGET_DIR` propio.
- `cargo fmt --all --check`: ok. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: ok.
- `cargo test --locked -p tc2 --test estimacion`: 13 pasan, 0 fallan (incluye `sin_log_en_new_import_y_start` y `con_log_sin_clave_historia`). No se repitio la suite entera (la peticion/tarea trae 1007 verdes).
- Mutantes (restaurados reescribiendo con fecha nueva, `git status` limpio):
  1. `importar_en` sin `con_historia` -> `sin_log_en_new_import_y_start` ROJO (falla en el `import` de la linea 799).
  2. `orden_new` sin `con_historia` -> mismo test ROJO (falla en `new`).
- E2E: el commit con padre inexistente rompe solo `git log` (el test lo asserta con `git_intento`), y `new`/`import --simular`/`import`/`start` salen ok con `estimacion-n=6`.

## Revisado sin hallazgos

- `con_historia` solo se llama en el camino de exito en `new`, `importar_en` y `toma`; el resto de usos (`estimar`, rellenar) ya lo llamaban.
- Accesores `Alta::commits()` y `Tomar::commits()`: devuelven `&Commits`, sin clones; el `leido` previo de `toma` se sustituye sin cambio de semantica (se lee tras la transaccion, el valor no muta).
- `importar_en` accede a `op.commits` directamente (campo ya visible); sin duplicacion real: los dos `commits()` son accesores de tipos distintos.
- Robustez del test: depende de que git resuelva con `rev-parse` un commit con padre ausente; el propio test comprueba que `git log` falla antes de seguir.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estimacion/mod.rs` y `historico.rs` (definicion de `con_historia`, `leido`, `de_historia`), para confirmar que la clave solo depende de `leido()`.