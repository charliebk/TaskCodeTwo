# Informe de revision — TASK-217a (ronda 1)

- Commit revisado: dc5fe1cc628a5dc09256d100a35bd2d12b4d3cc1
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio en 030050d2, ya borrado)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | MENOR | corregido (56395643) | crates/tc2/src/desinstalar/texto.rs:206 | implementacion |
| H2 | MENOR | aceptado | crates/tc2/src/doctor/mod.rs:393 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. Los cuatro criterios se cumplen.

### H1 — El reconocedor no ve la status line `node "<ruta>/taskctl" estado` de la 0.23

`status_line_de_taskctl` hacia `starts_with("taskctl")`; la 0.23 instala tambien `node "<cache>/taskctl" estado ...` cuando `taskctl` no esta en el PATH (`taskcode-plugin/0.23.0/dist/src/fs/status-line.js`), y doctor daria `legado status-line ok` con ella activa. Deducido del codigo, sin ejecutar.

### H2 — Con `entorno config` no ok, `legado` se omite sin rastro

`formato2 = config.estado == Estado::Ok`: con `sin-base`/`sin-config` no sale ningun `legado`, ni `no-comprobado`. Coherente con el plan; `entorno config` ya senala el problema.

### Reproduccion

- `cargo fmt --check` y `cargo clippy -p tc2 --all-targets --locked -- -D warnings` limpios.
- `cargo test -p tc2 --lib -- inventario doctor desinstalar::texto`: 45 ok; `--test doctor`: 14 ok; `--test desinstalar`: 28 ok.
- Mutaciones en rojo: precedencia de `statusLine` y de `enabledPlugins` (gana el primero), quitar cada `no-comprobado`, `formato2 = true`, otro criterio en el reconocedor.

Resolucion: H1 corregido en 56395643 (rama `node "<ruta>/taskctl" estado` con su caso en `status_line_de_taskctl_reconoce_la_de_taskcode`; mutacion `false` en esa rama lo pone rojo; `--test desinstalar` 28 ok y `--test doctor` 14 ok). H2 aceptado: el aviso solo aplica al formato 2 confirmado y `entorno config` ya avisa del problema de config.

## Regla 4D

- Duplicacion: cumple (el candidato por cuerpo frente a `contencion_frente_a_denegacion` es falso positivo por forma de test; reconocedor unico; `statusLine` solo en `inventario.rs`)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/doctor.rs` (diff), `crates/tc2/src/doctor/entorno.rs` (`config`), ids de `Incidencia` en `inventario.rs`, `crates/distribucion/src/lib.rs:45`, y `taskcode-plugin/0.23.0/dist/src/fs/status-line.js` (origen de H1).
