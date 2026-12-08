# Informe de revision — TASK-062a (ronda 1)

- Commit revisado: f98f83c986daa5161b534129c780e83a1cf6f3d2
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, independiente)
- Veredicto: aprobada

Valoracion del revisor: aprobado (sin CRITICO ni IMPORTANTE; 3 MENOR).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/referencia.rs (`orden`, brazo `[nombre]`) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/tests/referencia.rs | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/lib.rs (`uso_global`) | implementacion |

### MEN-1
`tc2 ayuda plan guardar` da `motivo=argumentos-de-mas` y codigo 2, aunque `plan guardar` es una subforma documentada en el uso de `plan`. La ayuda solo explica la orden de primer nivel. Reproduccion: `tc2 ayuda plan guardar` -> rc=2, `ayuda uso motivo=argumentos-de-mas`.

### MEN-2
La rama `argumentos-de-mas` de `ayuda` no la cubre ningun test. Mutante `[nombre] => match` -> `[nombre, ..] => match`: los 4 tests de `--test referencia` siguen en verde; `tc2 ayuda a b` pasaria a aceptarse en silencio.

### MEN-3
El mensaje de «orden desconocida» no anuncia `--help`/`-h` (`ayuda` si aparece como una orden mas del uso). `tc2 --json --help` da «orden desconocida» (rc=2), igual que `tc2 --json version` antes de este diff: el `--json` va tras la orden.

### Reproduccion
- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-062a-r1-rust`, con `CARGO_TARGET_DIR` propio.
- `cargo fmt --check`: limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio.
- `cargo test --locked -p tc2 --test referencia`: 4/4. `--lib`: 648 pasan, 2 ignorados. `--test cli`: 6/6.
- Sin compilacion a `wasm32`: el crate es nativo; sin `#[wasm_bindgen]` ni `unsafe`; sin `unwrap`/`expect` fuera de tests.
- Binario: `tc2 --help` y `-h` rc=0 con 37 ordenes ordenadas; `tc2 -h plan --json` y `tc2 ayuda --json plan` rc=0 con JSON valido; `TC2_IDIOMA=en` en ingles; `ayuda estado`, `ayuda nada` y `ayuda a b` rc=2; `docs/referencia.md` sin `\r` y con `eol=lf`.

| Mutante | Resultado |
|---|---|
| Quitar el alias `"--help"` del `match` | ROJO |
| Quitar `sort_by_key` | ROJO (deriva) |
| `QUE_` ya no se empareja (`replacen("::USO_", "::USO_")`) | ROJO |
| Brazo `[]` deshabilitado | ROJO |
| Cambiar `QUE_START` sin regenerar | ROJO |
| `[nombre]` -> `[nombre, ..]` | VERDE (MEN-2) |

Revisado sin hallazgos: los `QUE_*` de los 24 catalogos; los cuatro criterios con test propio y mutante rojo; tabla determinista y deriva en los dos idiomas; `uso_global` sin segundo recorrido; hueco de la decision 4 coincide con lo declarado.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/referencia.rs` (parte de tests del diff, excluida del embebido).
- `.gitattributes` y `docs/referencia.md` en el clon, para comprobar `eol=lf` y ausencia de CR.

Corregidos en f75fd4a3; los aceptados, con su motivo en el ## Resultado de tarea.md.
