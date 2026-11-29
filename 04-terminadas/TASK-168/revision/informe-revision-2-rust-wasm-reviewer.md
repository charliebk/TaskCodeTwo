# Informe de revision — TASK-168 (ronda 2)

- Commit revisado: 2e23f2b25f17a97b4577315c907a73c5002ce81f (HEAD de la rama, 9842fc8, solo anade la peticion y el informe; sin cambios de codigo)
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/cli.rs:67 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**IMP-1: la correccion deja en rojo `tc2_idioma_en_da_el_diagnostico_en_ingles_con_el_mismo_codigo`.**
El test de `crates/tc2/tests/cli.rs` (linea 67) fija el texto viejo en ingles: `"usage: guardar \"<message>\" <paths...>\n"`. Tras el cambio de `USO_GUARDAR` el binario imprime `... <paths...> [--json]`. Reproducido: `cargo test -p tc2 --locked --test cli` da `5 passed; 1 failed` con ese test como fallo (`left: "usage: guardar ... [--json]\n"`, `right: "usage: guardar ... <paths...>\n"`). En la base `36dfe52` el mismo test pasaba, luego lo introduce la correccion. El comportamiento nuevo es el pedido; lo que esta mal es el test que no se actualizo. La peticion solo menciona `git_binario.rs` y `contrato.rs`, y por eso no se vio. Correccion propuesta: en `cli.rs:67` cambiar la expectativa a `"usage: guardar \"<message>\" <paths...> [--json]\n"`. Como la suite del crate queda roja, la propuesta de veredicto es `cambios-solicitados`.

Nota (MENOR, no es hallazgo de la tabla; ya existia en la base y la correccion no lo toca): `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:222` muestra como ejemplo de salida la linea `stderr: uso: guardar "<mensaje>" <rutas...>` sin `[--json]`. Es un ejemplo historico de la adenda; si se quiere que el ADR refleje el texto actual, actualizarlo en la misma correccion.

## Alcance

Ficheros del diff de la ronda (`36dfe52..2e23f2b`) que casan con los patrones de Rust: `crates/tc2/src/contrato.rs`, `crates/tc2/src/i18n/catalogo/cli.rs`, `crates/tc2/tests/git_binario.rs`. No cambia ninguna firma `#[wasm_bindgen]` ni tipo que cruce el limite JS-WASM (crate nativo): no aplica leer llamador ni `.d.ts`. No hay `unsafe`, ni numerica en coma flotante, ni dependencias nuevas.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-168-r2-rust`, rama `fix/task-168-regla-4d-menores-de-codigo`, `CARGO_TARGET_DIR` dentro del clon. El repo original no se toco (solo se escribe este informe, sin commitear). El clon se borra al terminar.
- `cargo test -p tc2 --locked --lib`: 475 passed, 2 ignored, 0 fallos. Los dos tests que fijan el texto nuevo de `contrato.rs` (`mismo_informe_dos_idiomas`) pasan.
- `cargo test -p tc2 --locked --test git_binario`: 2 passed, 0 fallos (`guardar_y_actualizar_rama_por_el_binario_cumplen_el_contrato` ok con `[--json]`).
- `cargo test -p tc2 --locked --test cli` (no pedido en la peticion, se ejecuta porque el texto viejo puede estar en otros tests): 5 passed, 1 FAILED (IMP-1).
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio. `cargo fmt --check -p tc2`: ok.
- Grep de `uso: guardar` / `usage: guardar` en el arbol (sin `target`): en codigo y tests vivos solo aparecen `contrato.rs:492,496` y `git_binario.rs:89` (ya con `[--json]`), `cli.rs:67` (viejo, IMP-1), y `catalogo/cli.rs:29-30` (nuevo). Los demas sitios son historicos: `docs/adr/F1-4...:222` (nota MENOR) y `tareas/04-terminadas/**` (no se tocan).
- Mutante: en `catalogo/cli.rs` se quito `[--json]` de `USO_GUARDAR` (es y en). Resultado en ROJO: `git_binario::guardar_y_actualizar_rama_por_el_binario_cumplen_el_contrato` (`git_binario.rs:87`) y `contrato::tests::mismo_informe_dos_idiomas` (`contrato.rs:490`). Los dos tests nuevos matan el mutante. Restaurado con `git checkout`, `git status` limpio.

## Revisado sin hallazgos

- `contrato.rs` (tests): el `assert_eq!` multilinea de `es.stderr` y `en.stderr` compara el texto exacto con `[--json]` en ambos idiomas; la rama `json` sigue comprobando solo el prefijo `"diagnostico":"uso: guardar` / `usage: guardar`, que no cambia. No es disfraz: falla con el mutante.
- `catalogo/cli.rs`: el cambio es solo el sufijo en es y en; mismo `USO_GUARDAR` que usan `lib.rs:308` y `git/guardar.rs:24`, asi que el texto nuevo llega a los dos sitios y al `--json`.
- `git_binario.rs`: solo cambia la expectativa de stderr; ejerce el binario real.

## Regla 4D

- Duplicacion: cumple (no se anade copia; la constante sigue siendo unica).
- Desviacion: cumple (sin cambio de firmas ni de contrato de codigos de salida; el cambio es de texto de uso ya pedido en la ronda 1).
- Diluvio: cumple.
- Disfraz: cumple en los tests nuevos (fallan con el mutante). IMP-1 es un test desactualizado, no un disfraz.

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/cli.rs` (completo, lineas 50-80): para localizar el test rojo tras el grep; motivo: el texto viejo aparecio en este fichero y no estaba en la lista permitida.
- `crates/tc2/src/lib.rs:308` y `crates/tc2/src/git/guardar.rs:24`: para ver que usan la misma constante `USO_GUARDAR`.
- `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:222` (solo lectura de la linea de ejemplo, nota MENOR).
