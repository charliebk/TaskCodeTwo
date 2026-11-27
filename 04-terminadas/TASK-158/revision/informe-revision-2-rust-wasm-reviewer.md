# Informe de revision — TASK-158 (ronda 2)

- Commit revisado: 85658953b79c51689f76de3a491a65870182067d
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/identidad.rs:647 | implementacion |

Verificacion acotada (ronda 2): solo se comprueba IMP-1 y el fallo que pueda abrir la correccion (diff 8565895 respecto de a4858af). No hay hallazgos nuevos.

### IMP-1 — verificado como corregido
- Donde: crates/tc2/src/identidad.rs:647, 710, 742, 800; crates/tc2/src/ciclo/mod.rs:380
- Que pasa: ya no hay copias literales de `Cuenta { proveedor, id, login }` en los tests unitarios. Se usa `estado::prueba::cuenta(id, login)` (GitHub, `pub(crate)`), y `ciclo/mod.rs::persona` lo usa tambien.
- Comprobacion: `git grep "Cuenta {"` en `crates/tc2/src` deja solo la definicion del tipo, el ayudante `estado::prueba::cuenta` y las dos construcciones de produccion (identidad.rs:174 y :241).
- Equivalencia: los `gh` de identidad.rs:672 y :728 son `Proveedor::GitHub`, asi que `cuenta(7, "ana")` produce la misma cuenta que antes en cada sitio. Solo cambian tests (`#[cfg(test)]`).
- Fallo que la correccion podria abrir: sombreado `let cuenta = cuenta(7, "ana")` (identidad.rs:710, 742) y closure `let cuenta = |login| cuenta(7, login)` (identidad.rs:800). Compila (la suite lo confirma) y el valor del RHS usa la funcion, no el binding nuevo. Sin efecto en el comportamiento.
- Imports: los que sobraban se han quitado (`Cuenta`, `Proveedor` en ciclo/mod.rs); clippy con `-D warnings` no marca ninguno.

## Regla 4D

- Duplicacion: cumple (IMP-1 resuelto; los demas usos de la copia estan asignados a TASK-159 y TASK-160, ver Nota)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el diff no cambia expectativas ni anade tests)

## Alcance

2 ficheros `.rs` en el diff de la correccion (`crates/tc2/src/ciclo/mod.rs`, `crates/tc2/src/identidad.rs`), ambos dentro de `#[cfg(test)]`. Sin Cargo.toml ni lock. Limite JS-WASM: sin cambios de firma exportada ni `#[wasm_bindgen]`; no aplica.

## Reproduccion

- Clon de la rama en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-158-r2\clon`, fijado en `8565895`. Sin commits ni cambios propios en el clon.
- `CARGO_TARGET_DIR` propio.
- `cargo fmt --all --check`: limpio.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos.
- Suite: `cargo test --workspace --no-fail-fast`, una sola vez: 51 bloques de resultado, **895 pasados, 0 fallidos, 13 ignorados**. Coincide con la ronda 1 (895 en verde, 13 ignorados).
- No se compila a `wasm32` (el crate es CLI nativo; no aplica a esta correccion).

## Revisado sin hallazgos

- Diff de la correccion (`identidad.rs` y `ciclo/mod.rs`, solo tests): reemplazo de construcciones por el ayudante, sin cambio de expectativas.
- Imports sobrantes: ninguno tras la correccion (clippy limpio).

## Nota (fuera de esta ronda)

Las copias de soporte en el crate de integracion (`tests/actualizar_cli.rs` `Carpeta`, `tests/comun/ops.rs` `sin_catalogo`, `tests/revision.rs` `ana`) y `tests/comun/remoto.rs:233` `cuenta` estan asignadas a las olas 9 y 10 (TASK-159 y TASK-160); no se abren aqui. MEN-1 de la ronda 1 sigue `aceptado` y no se reverifica.

## Lecturas fuera del contexto permitido

- ninguna
