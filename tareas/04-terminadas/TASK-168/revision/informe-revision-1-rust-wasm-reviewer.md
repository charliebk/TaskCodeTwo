# Informe de revision — TASK-168 (ronda 1)

- Commit revisado: 36dfe528739c40e9155f124a46abb3f48b36693a (la rama avanza hasta bcb1f3d, que solo anade la peticion de revision)
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos.

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

## Alcance

Ficheros Rust del diff: `alta.rs`, `hallazgos/mod.rs`, `hallazgos/orden.rs`, `importar/mod.rs`, `inventario.rs`, `lib.rs`, `main.rs`, `recursos.rs`, `solape.rs`, `tests/cli.rs`, `tests/hallazgos.rs`. Es un crate nativo: no hay `#[wasm_bindgen]` ni cambio de firma exportada al limite JS-WASM, asi que no aplica leer llamador ni `.d.ts`. No hay `unsafe` nuevo ni numerica en coma flotante.

## Reproduccion

- Clon en `%LOCALAPPDATA%/pruebas-claude/TaskCodeTwo/task-168-r1-rust`, rama `fix/task-168-regla-4d-menores-de-codigo`, `CARGO_TARGET_DIR` propio dentro del clon. El repo original no se toco.
- `cargo test --workspace --locked --no-fail-fast`: 28 binarios de test, 679 tests ok segun el recuento de `test result` del log, 0 fallos, 0 lineas `FAILED`. Medido dos veces (una antes y otra despues de las mutaciones, esta ultima sobre codigo restaurado).
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: limpio. `cargo fmt --check`: ok.
- Mutaciones (cada una sobre copia, restaurada despues con `touch`); todas en ROJO:

| Mutante | Test que lo mata |
|---|---|
| quitar `\|tope` de la cabecera `veredicto=<...>` de `orden.rs` (4D-95) | `cabecera_nombra_todos_los_dictamenes` |
| `("ronda", ronda)` -> `("ronda", abiertos)` en `SUBORDENES` (4D-97) | `cada_suborden_despacha_a_la_suya` |
| una respuesta de solo `cierres` deja de aceptarse en `validar_con` (4D-96) | `respuesta_solo_con_cierres_cumple_el_esquema_y_se_acepta` |
| `con_json` solo mira el primer argumento (4D-103) | `json_en_cualquier_posicion_se_quita_de_los_argumentos` y `json_detras_en_guardar_actualizar_rama_y_new` |
| `uso_de_tc2` devuelve codigo 1 en vez de `Resultado::Uso.codigo()` (4D-103) | `sin_orden_o_desconocida_es_uso_con_su_mensaje` |
| `ExitCode::from(1)` para el argumento no UTF-8 en `main.rs` (4D-104) | `argumento_no_utf8_sale_con_el_codigo_de_uso` |

- Reordenado de `ejecutar_en` (4D-103), comparado con la version de `develop` y ejecutando el binario: `estado --stdin` sigue siendo un brazo exacto antes de cualquier otra cosa (imprime la linea de estado, rc 0); `--version` y `-V` exactos dan `tc2 0.0.0`, rc 0; `-V --json` y `estado` suelto siguen siendo «orden desconocida» (rc 2) como antes; sin argumentos, «falta la orden» con el uso global, rc 2, mismo texto. `guardar`, `actualizar-rama` y `new` pasan a aceptar `--json` en cualquier posicion (era solo en primera): es el cambio pedido y consta en la adenda del ADR F1-4. Los 25 brazos restantes conservan su despacho; no hay patrones inalcanzables (clippy limpio).
- 4D-102: `tablero::carpeta_actual` construye el mismo `Informe` (operacion, `Resultado::Error`, diagnostico `CARPETA_ACTUAL` con `error`) que las siete copias que sustituye; el catalogo es el mismo (`i18n::catalogo::cli`). Los llamadores que emitian `.salida_en(json, idioma)` lo siguen haciendo.

## Revisado sin hallazgos

- `alta.rs` e `importar/mod.rs`: se elimina el envoltorio `leidas`, ambos llaman a `estado::tareas`; mismo orden y mismos argumentos.
- `hallazgos/orden.rs`: la tabla `SUBORDENES` conserva las siete subordenes; `instrucciones` sigue aparte, `[]` sigue dando `sin-suborden` y lo desconocido `suborden-desconocida`.
- `inventario.rs`, `solape.rs`, `recursos.rs`, cabeceras de `hallazgos/mod.rs`: refactor y comentarios sin cambio de comportamiento (el `incidencias` de los tests ya existia en el modulo).
- Tests nuevos: ejercen la promesa observable y mueren con el mutante correspondiente; no hay tests que descarten el resultado.

## Regla 4D

- Duplicacion: cumple (se quitan 7 copias de `current_dir`, el despacho repetido de `--json`, el envoltorio `leidas` y el `sanear` de `solape.rs`)
- Desviacion: cumple (sin cambio de firmas publicas; el unico cambio de comportamiento, `--json` en cualquier posicion, esta documentado en el ADR)
- Diluvio: cumple
- Disfraz: cumple (los tests nuevos fallan con el mutante)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/tablero.rs` (`carpeta_actual`), `crates/tc2/src/contrato.rs` (`Resultado::codigo`), `crates/tc2/src/progreso/mod.rs` (`ESTADO`), `crates/tc2/src/hallazgos/mod.rs` en `validar_con` y `crates/tc2/esquemas/hallazgos.schema.json`: para comprobar que el informe de 4D-102 es identico y que esquema y codigo coinciden en 4D-96.
- `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md` (diff): adenda de 4D-103.
- `git show origin/develop:crates/tc2/src/lib.rs`: el despacho anterior, para compararlo con el reordenado.
