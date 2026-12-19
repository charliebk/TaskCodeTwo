# Informe de revision — TASK-168 (ronda 3)

- Commit revisado: 93de8edea235a17028a29629d7fade82dc95b497 (el codigo es identico en d54a2e6, que solo anade la peticion de la ronda 3)
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/cli.rs:67 | implementacion |

Sin hallazgos nuevos (CRITICO, IMPORTANTE ni MENOR) en el diff de esta ronda.

## Alcance

- Diff de la ronda (2e23f2b..HEAD) en codigo: solo `crates/tc2/tests/cli.rs` (1 linea: la expectativa de stderr de `tc2_idioma_en_da_el_diagnostico_en_ingles_con_el_mismo_codigo` pasa a `usage: guardar "<message>" <paths...> [--json]\n`). El resto del diff son ficheros de `tareas/`, excluidos de la revision.
- Patrones Rust que casan: `crates/tc2/tests/cli.rs`.
- Limite JS-WASM: no aplica (crate nativo, sin cambios de firma `#[wasm_bindgen]`).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-168-r3-rust`, rama `fix/task-168-regla-4d-menores-de-codigo`, `CARGO_TARGET_DIR` dentro del clon.
- `cargo test -p tc2 --locked --test cli`: 6 passed, 0 failed (incluye IMP-1 corregido).
- `cargo test -p tc2 --locked --test git_binario`: 2 passed, 0 failed (`guardar_y_actualizar_rama_por_el_binario_cumplen_el_contrato` ok).
- `cargo test -p tc2 --locked --lib contrato`: 7 passed, 0 failed (incluye `mismo_informe_dos_idiomas`).
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos (Finished).
- Grep de `(uso|usage): guardar` en `crates/`: todas las expectativas vivas llevan `[--json]` (`contrato.rs:492,496`, `git_binario.rs:89`, `cli.rs:67`; y `i18n/catalogo/cli.rs:29-30` como fuente). No queda ningun test que fije el texto sin `[--json]`.
- Mutante: se quito `[--json]` solo del `en:` de `USO_GUARDAR` en `crates/tc2/src/i18n/catalogo/cli.rs`. Resultado: `cli.rs` en ROJO (`tc2_idioma_en_da_el_diagnostico_en_ingles_con_el_mismo_codigo`: left `"usage: guardar \"<message>\" <paths...>\n"`, right `"... [--json]\n"`; 5 passed, 1 failed). Restaurado con `git checkout`, arbol limpio.

## Revisado sin hallazgos

- `cli.rs:67`: la nueva expectativa coincide con la constante `USO_GUARDAR` (es y en) y falla con el mutante, asi que ya no es un test desactualizado ni un disfraz.
- Coherencia del texto: `USO_GUARDAR` es la unica fuente de la linea de uso; el cambio no toca codigos de salida ni firmas.

## Nota (MENOR, de la ronda 2, no bloquea)

- `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:222` sigue mostrando `stderr: uso: guardar "<mensaje>" <rutas...>` sin `[--json]`. Es un ejemplo historico de la adenda; no lo fija ningun test. Pendiente decidir si se actualiza.

## Regla 4D

- Duplicacion: cumple (la constante `USO_GUARDAR` sigue siendo unica).
- Desviacion: cumple (sin cambio de firmas ni de contrato de codigos de salida).
- Diluvio: cumple.
- Disfraz: cumple (el test corregido falla con el mutante).

## Lecturas fuera del contexto permitido

- `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:222`: solo lectura por grep, para confirmar que la nota MENOR sigue presente. Motivo: la nota de la ronda 2 apuntaba a esa linea.
