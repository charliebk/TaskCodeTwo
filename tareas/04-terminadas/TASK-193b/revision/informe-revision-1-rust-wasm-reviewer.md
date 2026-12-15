# Informe de revision — TASK-193b (ronda 1)

- Commit revisado: 775ce2a7
- Revisor: rust-wasm-reviewer (agente independiente)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-6 | MENOR | aceptado | crates/distribucion/src/lib.rs (clase_de_tag) | implementacion |
| MEN-7 | MENOR | aceptado | xtask/src/lanzadores.rs (test del cli.lock) | implementacion |

**MEN-6.** Con la version `0.1.0-rc.1`, el tag `v0.1.0-rc.1-x` tambien da `Prerelease`. Es coherente con la regla de siempre, pero el test no lo fija. Aceptado: es la regla del sufijo sobre la version, y `comprobar-tag` y `preparar` lo tratan igual.

**MEN-7.** El test comprueba que el sha256 tiene 64 caracteres, pero no que sea hexadecimal. Aceptado: el hash lo escribe `cargo xtask cli-lock` desde `SHA256SUMS`, y su coincidencia con la release consta en la evidencia (attestation y comparacion de 6 de 6).

No hay CRITICOS ni IMPORTANTES.

Base:

- `distribucion`: 15/15.
- xtask `el_cli_lock`: 1/1.
- tc2 `--test plugin --test actualizar_cli`: 14/14.

Casos de `clase_de_tag` con `0.1.0-rc.1`:

- `v0.1.0-rc.1`: `Prerelease`.
- `v0.1.0-rc.1-x`: `Prerelease` (MEN-6).
- `v0.1.0-rc.1-`, `v0.1.0-rc.1.2`, `v0.1.0-rc.10` y `v0.1.0`: `Err`.
- `v0.1.0` con `0.1.0`: `Estable`.

`comparar("0.0.0-anterior", ...)` da `Less` frente a `0.1.0-rc.1` y frente a `0.1.0`.

Mutaciones, todas en rojo: `clase_de_tag` con `if false`; `format!("{VERSION_X}-anterior")`; en el lock, la version, la base y un sha256 corto; y la url ssh en el marketplace.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `actualizar_cli.rs` (`elegir`), `release.yml` (`preparar` y `publicar`), `xtask/src/main.rs`, `marketplace.json` y `cli.lock`.
