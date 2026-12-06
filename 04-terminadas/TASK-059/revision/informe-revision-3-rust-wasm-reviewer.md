# Informe de revision — TASK-059 (ronda 3)

- Commit revisado: 7dcfa6a6353e0b177253144348556b30b3062db6
- Revisor: rust-wasm-reviewer (agente independiente)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/presupuesto.rs:66 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/ciclo/operacion.rs:434 | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/ciclo/operacion.rs:405 | implementacion |

### IMP-1 — la linea de coste dice `sin-fuente` si no hay JSONL ni usage

- Donde: `crates/tc2/src/metricas/presupuesto.rs:65-66` (`motivo_sin_fuente`) y `crates/tc2/src/ciclo/mod.rs:547-551` (`con_coste`)
- Que pasa: `motivo_sin_fuente` acepta `sin-config`, `sin-transcripcion` y `sin-uso`. `con_coste`, ante `Err` de la medida, escribe `coste-no-medido=sin-fuente`. `sesion-invalida`, `sesion-ambigua` e `ilegible` siguen fuera del match. `medir` sigue devolviendo `sin-transcripcion` cuando no hay fichero (`transcripcion.rs:201-203`) y `sin-uso` cuando el JSONL no trae usage (`transcripcion.rs:241-243`). El caso de c22 (`--sesion no-existe` con `CLAUDE_CONFIG_DIR` apuntando a un directorio que existe) es el de fichero ausente. La expectativa paso de `sin-transcripcion` a `sin-fuente` (`tests/ciclo.rs:1276`). `dictamen(None, Some(tope))` sigue en `SinFuente` y `excede()` sigue en falso.
- Reproduccion: diff `2f49dff..7dcfa6a` en `presupuesto.rs` y en `ciclo.rs`. `cargo test -p tc2 --lib --locked motivo_sin_fuente_mapea_host_sin_usage` → 1 passed. La Verificacion Rapida citada abajo incluye `c22` en verde con esa expectativa.
- Impacto: cerrado. Una pausa con `--sesion` y sin fichero (o sin usage) informa `sin-fuente` y no escribe `tokens_*` por ese fallo (`coste-sumado` ausente, punta del bare sin moverse).

### IMP-2 — `dictamen` y `anotar_operaciones_git` siguen en el camino real

- Donde: `crates/tc2/src/auto/mod.rs:257-266` y `crates/tc2/src/ciclo/operacion.rs:371-376` y `:434`; `crates/tc2/src/ciclo/mod.rs:592-594`
- Que pasa: este diff no toca ese cableado y no lo deshace. `auto::paso` sigue pidiendo `dictamen` y, si `excede()`, para con `presupuesto-tokens`. `SinFuente` no entra en ese `if`. Al entrar en pausa, `aplicar` llama a `aplicar_operaciones_git`. `paso_pausa` sigue pasando `tr.bytes_contrato`. Cero bytes siguen filtrados (`*b > 0`).
- Reproduccion: lectura de esos tres puntos sobre el arbol de `7dcfa6a` (el codigo Rust de HEAD `c14976e2` es el mismo: el commit de mas solo anade la peticion). Cubierto por la Verificacion Rapida citada. No se relanzo `c9`.
- Impacto: cerrado. El fallo de la ronda 1 (APIs solo llamadas desde tests) no reaparece.

### IMP-3 — la re-ejecucion conserva `tokens_operaciones_git`

- Donde: `crates/tc2/src/ciclo/operacion.rs:390-407` (`anotacion`) y `:492-517` (`desde_anotacion`); `ops_de` en `:525-530`
- Que pasa: si los bytes son mayores que 0, la anotacion los anade al final. `desde_anotacion` los lee en la cola de un campo (solo ops) o como septimo campo tras el coste. El `Pausar` reconstruido lleva `operaciones_git: Some(n)`. `aplicar` sobre una tarea que no esta en pausa vuelve a llamar a `anotar_operaciones_git`. Una anotacion antigua de solo instante, de retomada, o de coste de seis campos sigue leyendose: el campo nuevo solo aparece si la cola tiene 1 o 7 elementos, formas que el lector anterior ya rechazaba. `ops_de` no usa `unwrap` ni `expect`; un campo no numerico devuelve `None` y la anotacion queda ilegible, como el test de `x` y el de ocho campos.
- Reproduccion: `cargo test -p tc2 --lib --locked anotacion_conserva_operaciones_git` → 1 passed (anota 42, ida y vuelta, `aplicar` deja el frontmatter en 42; 0 no entra en el texto). `cargo test -p tc2 --lib --locked pendiente_con_coste_no_duplica` → 1 passed (coste + `|5` va y vuelve; el coste ilegible de seis campos sigue aplicando la pausa sin cifra).
- Impacto: cerrado. Una pausa pendiente con bytes de Git, al reconstruirse y aplicarse, deja `tokens_operaciones_git` en esa cifra. La segunda aplicacion sobre una tarea que ya esta en pausa no vuelve a sumar: `aplicar_operaciones_git` solo corre al entrar en pausa (`operacion.rs:429-434`), y el coste repetido sigue en el camino que no duplica la fila.

## Alcance

Ficheros Rust del diff `2f49dff..7dcfa6a`: `crates/tc2/src/ciclo/operacion.rs`, `crates/tc2/src/metricas/presupuesto.rs`, y el test `crates/tc2/tests/ciclo.rs` (solo la expectativa de `c22`). El commit `c14976e2` (HEAD de la rama) no cambia Rust: anade la peticion de esta ronda.

Limite JS-WASM: sin cambios de firma `#[wasm_bindgen]` ni de tipo que cruce a JavaScript. No hay `.d.ts` que leer por este diff.

## Reproduccion

No se clono el repo. El arbol de trabajo esta limpio en `feature/task-059-f8-2-presupuesto-de-tokens-por-carril-co`. HEAD es `c14976e2`; el Rust revisado es el de `7dcfa6a`.

Verificacion citada, del mismo codigo, sin repetirla: `cargo xtask verificar --perfil rapida`, exit 0 (fmt, clippy `-D warnings` y `cargo test --locked`).

Tests puntuales de esta ronda, sobre ese arbol:

- `cargo test -p tc2 --lib --locked motivo_sin_fuente_mapea_host_sin_usage` → 1 passed
- `cargo test -p tc2 --lib --locked anotacion_conserva_operaciones_git` → 1 passed
- `cargo test -p tc2 --lib --locked pendiente_con_coste_no_duplica` → 1 passed

No se muto el codigo. Quitar `sin-transcripcion` del match rompe el test de `motivo_sin_fuente` y deja `c22` esperando `sin-fuente` con el motivo crudo de fichero ausente. Quitar el `|n` de `anotacion` rompe `anotacion_conserva_operaciones_git`.

## Revisado sin hallazgos

En el diff: sin `unwrap`, `expect` ni `panic!` sobre la anotacion. `ops_de` filtra vacio, no digitos y cero, y propaga con `?` solo en un campo que el escritor no emite si vale 0. Sin `unsafe`, sin `f64`, sin dependencia nueva, sin firma exportada. Las anotaciones validas de antes (instante, retomada, coste de seis campos) siguen el mismo brazo. Un campo de ops ilegible no convierte la pausa en un exito a medias: `desde_anotacion` devuelve `None`, que es lo que el test fija.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

`ops_de` repite el filtro de digitos de `coste_de` en cuatro lineas, al lado del coste. No es una segunda medicion. El test de `c22` ya no afirma el motivo crudo: si la linea vuelve a `sin-transcripcion`, ese test queda rojo. `anotacion_conserva_operaciones_git` aplica la operacion reconstruida y mira el frontmatter.

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-059/revision/informe-revision-2-rust-wasm-reviewer.md` — texto de IMP-1, IMP-2 e IMP-3; la peticion solo trae la tabla.
- `skills/task-workflow/revision.md` — cabecera, tabla y linea de veredicto que la skill pide conservar.
- `crates/tc2/src/ciclo/mod.rs` — `con_coste` (547-551) y `paso_pausa` (592-594). El contexto listaba `operacion.rs`, y el mapeo se consume aqui.
- `crates/tc2/src/auto/mod.rs:257-266` — el `if excede` de `dictamen` sigue en `paso` (IMP-2).
- `crates/tc2/src/transcripcion.rs:188-243` — `sin-transcripcion` y `sin-uso` siguen siendo los motivos que `medir` devuelve.
- `crates/tc2/src/lib.rs:825-828` — `catalogo` sigue llegando a `ciclo::desde_anotacion`.

## Notas

El comentario de modulo de `operacion.rs` (lineas 21-31) sigue describiendo la anotacion de la pausa sin el campo de bytes. La documentacion de `desde_anotacion` (linea 460) si lo incluye. No cambia el parseo. No abre ronda.
