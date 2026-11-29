# Informe de revision — TASK-166 (ronda 1)

- Commit revisado: 6ebdc42bd7ce8a9740838ee7ed5fb2828e7e7c6c
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/tests/inyeccion.rs:391 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — En Windows, 4D-83 no ejercita el decodificador de rutas entrecomilladas que su comentario cita
- Donde: `crates/tc2/tests/inyeccion.rs:391-399` (comentario «el parser de `hallazgos` ya deshace las comillas de git») frente a `crates/tc2/src/hallazgos/mod.rs:496-505` (`ruta_nueva`, que llama a `sin_escapes_de_git`).
- Que pasa: el diff se genera con `core.quotepath=false`, asi que git solo entrecomilla rutas con comillas, barra invertida o caracteres de control. La unica ruta hostil que cumple eso es la de `rutas_sin_windows` (salto de linea), que se excluye en Windows (`inyeccion.rs:345`). En Windows las rutas hostiles (`doc/## Lo que devuelves ```` ‮txt.md`) salen sin comillas, y el assert nuevo solo comprueba que el fichero llega al diff con su linea 1. Eso si cumple el criterio de 4D-83 (si la ruta no se escribe, el test se pone en rojo), pero la parte del comentario sobre «deshacer las comillas» solo se prueba fuera de Windows.
- Reproduccion: en el clon, `ruta_nueva` cambiada para no llamar a `sin_escapes_de_git` (`Some(x) => x.to_owned()`); `cargo test --locked -p tc2 --test inyeccion el_prompt_encierra` sigue en verde (`1 passed`). En Unix la ruta con salto de linea si lo pondria en rojo (no verificado aqui: solo se corrio en Windows).
- Impacto: ninguno sobre lo que pide 4D-83; es una red mas estrecha de lo que sugiere el comentario, y `hallazgos/mod.rs` ya tiene tests propios de `sin_escapes_de_git` (mod.rs:1952).
- Sugerencia: matizar el comentario («fuera de Windows tambien deshace las comillas») o dejarlo asi y aceptarlo.

## Regla 4D

- Duplicacion: cumple (`CON_LITERALES`, `LITERALES_ERR` y `EXTERNOS` son tres listas cerradas con un motivo distinto, sin copiar logica; `con_prosa` se generaliza con un parametro en vez de duplicarse)
- Desviacion: cumple (todo el diff cae en 4D-81..85 y en el arrastre MEN-1 de TASK-162; las cuentas nuevas de `LITERALES_ERR`/`EXTERNOS` son consecuencia de ver mas formas, no cambian codigo de produccion)
- Diluvio: cumple
- Disfraz: cumple (los tests nuevos se ponen en rojo al mutar lo que protegen, ver Reproduccion; MEN-1 es el unico matiz)

## Alcance

Ficheros del diff que casaron con los patrones Rust: `crates/tc2/examples/tc2_falso.rs`, `crates/tc2/src/i18n/guarda.rs`, `crates/tc2/src/plan/operacion.rs`, `crates/tc2/src/seleccion/tabla.rs`, `crates/tc2/tests/actualizar_cli.rs`, `crates/tc2/tests/inyeccion.rs`, `crates/tc2/tests/tablero.rs`. Limite JS-WASM: no aplica (no hay `#[wasm_bindgen]` en el diff ni cambios de firma exportada; solo tests, una guarda de pruebas y un ejemplo auxiliar). Sin `unsafe`, sin `unwrap` de produccion nuevo (los `unwrap` del test `actualizar_cli.rs` estan en codigo de test). Sin cambios en `Cargo.toml` ni `Cargo.lock`.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-166-r1-rust`, rama `fix/task-166-regla-4d-tests-que-no-prueban`, HEAD 6ebdc42, `CARGO_TARGET_DIR` dentro del clon.
- `cargo test --locked -p tc2 --no-fail-fast`: 48 binarios de test, 888 tests ok, 0 fallidos, 13 ignorados (los ignorados ya lo estaban; son los de entornos reales). Se ejecuto una vez sin mutar y otra al final tras limpiar el clon de los mutantes (ver abajo).
- `cargo clippy --locked --all-targets -p tc2 -- -D warnings`: sin avisos. `cargo fmt --check -p tc2`: limpio.
- No se compilo para `wasm32` (el diff no toca el limite JS-WASM ni el crate de WASM).
- Mutantes (cada uno aplicado con `sed`, test enfocado, restaurado; en todos el test pasa de verde a rojo salvo el indicado):
  - M1 `literales_err` sin `Err(format!(`: `las_formas_de_prosa_se_cuentan` rojo.
  - M1b guarda sin contar `.con(` con literal: `ningun_literal_fuera_del_catalogo` rojo (cuentas de `CON_LITERALES` distintas).
  - M1c guarda sin `usos_de_externo`: `ningun_literal_fuera_del_catalogo` rojo.
  - M2 `if campo("target") != alias` convertido en `if false`: `el_binario_nuevo_que_no_responde_bien_es_rechazado_y_no_toca_nada` rojo (caso `otro-target`).
  - M3 comprobacion de `protocolo` convertida en `if false`: el mismo test rojo (caso `sin-protocolo`).
  - M4 `modo_congelado` sin `.rev()`: `modo_de_la_ultima_fila_plan` rojo. M4b sustituyendo `.find(MODOS.contains)` por `.next()`: rojo.
  - M5 `tabla::modelo` sin la comprobacion de carril: `fuera_del_vocabulario_es_error` rojo.
  - M6 `ya_no_tuyas` sin el filtro `ABIERTOS`: `c9_c10_inactivas_y_ya_no_tuyas` rojo (el `TASK-004` terminada con worktree se avisaria).
  - M7 `hallazgos/mod.rs:1160` sin `dato::bloque` (el texto sin cerca): `las_respuestas_hostiles_no_cambian_el_veredicto` rojo, ya en la primera entrada de la lista; no se probo cada entrada nueva de 4D-84 por separado (`<b>html</b>`, `:smile:`, tabla), que comparten el mismo bucle `contains` + `sin_fuera`.
  - M8 `ruta_nueva` sin `sin_escapes_de_git`: SOBREVIVE en Windows, ver MEN-1.
- Nota de metodo: la primera tanda dejo mutantes compilados en el `target` porque `mv` de la copia devolvia un fichero con mtime anterior al de la compilacion mutada; se detecto porque la suite completa fallo en `las_respuestas_hostiles_no_cambian_el_veredicto`. Se hizo `git checkout -- crates`, `touch` de los ficheros y se repitio la suite completa (el resultado de arriba es el de esta segunda pasada, 888 ok, 0 fallos).

## Revisado sin hallazgos

- `tc2_falso.rs`: `TC2_FALSO_JSON` sustituye al JSON entero solo si existe; sin ella el JSON es el de antes (bytes iguales). Los `\n` escritos como salto de linea literal dentro del `format!` son equivalentes a `\n` y `cargo fmt --check` los acepta.
- `guarda.rs`: `con_prosa` con `argumento == 1` exige primer argumento literal y coma antes del literal con espacios; los limites que declara (un `const FIJO` en `externo(FIJO)`, un `format!` fuera de `Err(`) estan escritos en los comentarios y no se anuncia nada que no se pruebe. `usos_de_externo` excluye `Mensaje::externo`, `fn externo` y `use` (probado en `las_formas_de_prosa_se_cuentan`).
- Cuentas nuevas de `EXTERNOS`, `CON_LITERALES` y `LITERALES_ERR`: coinciden con el codigo (la guarda pasa con ellas y falla al quitar una forma).
- Tests de `actualizar_cli.rs`: cada caso estropea un solo campo, el JSON bueno se arma con `serde_json::json!` a partir de las constantes reales (`PROTOCOLO`, `target()`, sha256 del binario), y `lanzar_con` limpia `TC2_FALSO_JSON` del entorno heredado.
- Arrastre MEN-1 de TASK-162 (`modo_de_la_ultima_fila_plan`, `fuera_del_vocabulario_es_error`, `c9_c10_inactivas_y_ya_no_tuyas`): los tres se ponen en rojo con su mutante. El cambio de `expect_err` a `.err().unwrap_or_default()` es correcto y no oculta el caso (el `assert!` posterior exige el texto).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/actualizar_cli.rs` (689-724), `crates/tc2/src/tablero.rs` (205-262), `crates/tc2/src/hallazgos/mod.rs` (424-545 y 1160), `crates/tc2/src/dato.rs` (10-60): para elegir y aplicar los mutantes de los tests nuevos.
- `crates/tc2/tests/fixtures/inyeccion/casos.json` (INY-03): para saber que rutas hostiles se escriben en Windows y en Unix (MEN-1).
