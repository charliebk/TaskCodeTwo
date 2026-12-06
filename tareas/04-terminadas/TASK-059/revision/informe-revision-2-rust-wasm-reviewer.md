# Informe de revision — TASK-059 (ronda 2)

- Commit revisado: 2f49dff19593ce35e748ecbe9a59e122f1b5ed88
- Revisor: rust-wasm-reviewer (agente independiente)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/ciclo/mod.rs:547 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/ciclo/operacion.rs:429 | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/ciclo/operacion.rs:495 | implementacion |

### IMP-1 — la linea sigue sin decir `sin-fuente` cuando el host no tiene JSONL

- Donde: `crates/tc2/src/metricas/presupuesto.rs:65` (`motivo_sin_fuente`) y `crates/tc2/src/ciclo/mod.rs:547` (`con_coste`)
- Que pasa: el dictamen ya no finge 0. `dictamen(None, Some(tope))` es `SinFuente` y `excede()` es falso (`presupuesto.rs:47-48`, test `sin_gasto_es_sin_fuente`). La constante `SIN_FUENTE` sí se usa, pero solo si `medir` devuelve `sin-config`. Con `USERPROFILE` o `HOME`, `dir_claude()` devuelve `~/.claude` aunque no exista (`instalacion.rs:359-362`, `lib.rs:188`). `medir` entonces no ve `config == None`: un `--sesion` sin fichero sale `sin-transcripcion` (`transcripcion.rs:191-199` y `:237`). `motivo_sin_fuente` deja ese motivo igual, y el test de esta ronda lo fija: `c22` espera `coste-no-medido=sin-transcripcion` (`crates/tc2/tests/ciclo.rs:1276-1279`). El plan (`plan-final.md`, criterio `sin_fuente_no_escribe_cero`) pide informar `sin-fuente` sin fichero de sesion o sin usage del host. Ese caso real no cambia de texto.
- Reproduccion: lectura del diff `fb55fbb4..2f49dff` y de la cadena `pausa` → `dir_claude` → `medir` → `con_coste`. La Verificacion Rapida ya citada (`cargo xtask verificar --perfil rapida`, exit 0; el perfil es `fmt --check`, `clippy -D warnings` y `cargo test --locked`) deja en verde `c22`, que afirma `sin-transcripcion`. No se relanzo la suite.
- Impacto: en un host con perfil de usuario y sin JSONL de Claude (el caso Grok que cita el comentario de `motivo_sin_fuente`), `pausa --sesion` no escribe `tokens_*` —eso está bien— y la linea dice `sin-transcripcion`, no `sin-fuente`.
- Sugerencia: mapear a `SIN_FUENTE` el motivo de host sin usage que `pausa` produce de verdad (`sin-transcripcion` y, si aplica, `sin-uso`), y cambiar la expectativa de `c22` para que falle si la linea vuelve al motivo crudo. Dejar `sin-config` solo no cubre el caso.

Lo que sí queda cerrado de IMP-1: ausencia de gasto frente al tope no es `Dentro { gasto: 0 }`. No hace falta reabrir esa parte.

### IMP-2 — cableado de `dictamen` y de `anotar_operaciones_git`

- Donde: `crates/tc2/src/auto/mod.rs:258-266` y `crates/tc2/src/ciclo/operacion.rs:370-376` y `:429`
- Que pasa: el fallo de la ronda 1 (las dos APIs solo se llamaban desde tests) ya no está. `auto::paso` arma la fila del frontmatter, pide `dictamen` y, si `excede()`, para con `presupuesto-tokens`. `SinFuente` no para. Al entrar en pausa, `Pausar::aplicar` llama a `anotar_operaciones_git` con los bytes de stdout de `guardar` y `push` (`ciclo/mod.rs:225-227` y `:592-594`). Cero bytes no escriben. El test de integracion `c9` exige `tokens_operaciones_git` > 0 tras una pausa con worktree, y que ese campo no caiga en `tokens_implementacion` (`pausa_anota_operaciones_git_por_bytes`).
- Reproduccion: el mismo diff y los tests citados, cubiertos por la Verificacion Rapida en verde. No se relanzo.
- Origen: implementacion

Nota que no abre ronda: `dictamen_presupuesto_tokens_en_politica` no llama a `paso`. Quitar el `if excede` de `auto::paso` dejaría ese test en verde. El `let Ok(p) = politica(...) else { return; }` tampoco falla si `politica` rechazara; el test hermano `presupuesto_tokens_del_carril` sí usa `expect` con la misma llamada. Una pausa que ya estaba en pausa no vuelve a sumar bytes (`operacion.rs:432-449`); la primera entrada sí.

### IMP-3 — la re-ejecucion de la pausa pierde `tokens_operaciones_git`

- Donde: `crates/tc2/src/ciclo/operacion.rs:385-403` (`anotacion`) y `:495` (`desde_anotacion`)
- Que pasa: el coste viaja en la anotacion (`sesion|fase|e|cw|cr|s`) para que el catalogo pueda re-ejecutar la pausa. Los bytes de esta correccion no. `anotacion()` no los escribe. `desde_anotacion` deja `operaciones_git: None`. Sin red, `Pausar` no exige red (`exige_red` es falso) y la transaccion guarda la anotacion (`estado/transaccion.rs:547-586`). Al publicar, las pendientes se reconstruyen con `catalogo` → `ciclo::desde_anotacion` (`lib.rs:824-828`, `transaccion.rs:365-378`) y `aplicar` corre otra vez sin bytes. El `tokens_operaciones_git` del primer `aplicar` no es el que se publica.
- Reproduccion: caso construido sobre esas funciones, sin fixture nueva (la suite ya estaba en verde y no cubre una pausa `sinred` re-ejecutada). `anotacion_de_la_pausa_con_retomada` fija el texto de la anotacion: instante, commit, nota y, si hay, el coste. No hay hueco para los bytes. Con `con_operaciones_git(42)`, la cadena que guarda la pendiente es ese texto; al reconstruir, `aplicar_operaciones_git` sale en el `filter(|b| *b > 0)` porque el `Option` es `None`.
- Impacto: una pausa con worktree que queda pendiente y luego se publica no deja `tokens_operaciones_git`, que es la cifra que IMP-2 acaba de cablear en el camino con red.
- Sugerencia: meter los bytes en la anotacion, leerlos en `desde_anotacion` y cubrir la ida y vuelta (anotar 42, reconstruir, `aplicar`, el frontmatter sigue en 42).

## Alcance

Ficheros Rust del diff `fb55fbb4..2f49dff`: `auto/mod.rs`, `carril.rs`, `ciclo/mod.rs`, `ciclo/operacion.rs`, `contrato.rs`, `metricas/mod.rs`, `metricas/presupuesto.rs`, y el test `tests/ciclo.rs`. `tarea/coste.rs` no cambia en este diff; `anotar_operaciones_git` ya estaba y ahora lo llama la pausa.

Limite JS-WASM: el diff no cambia ninguna firma `#[wasm_bindgen]` ni un tipo que cruce a JavaScript. No hay `.d.ts` que leer por este cambio.

## Reproduccion

No se clono el repo ni se repitio la suite. El arbol Rust de `2f49dff` coincide con HEAD (`1ef16067` solo añade la peticion y el esqueleto de este informe). Verificacion citada, del mismo codigo: `cargo xtask verificar --perfil rapida`, exit 0 (`xtask/src/main.rs`: `cargo fmt --check`, `clippy -D warnings` y `cargo test --locked`).

Mutacion mental, no ejecutada como parche: volver `dictamen(None)` a `Dentro { gasto: 0 }` rompe `sin_gasto_es_sin_fuente`. Quitar `aplicar_operaciones_git` rompe `pausa_anota_operaciones_git_por_bytes` y `c9`. Quitar el `if` de `auto::paso` no rompe `dictamen_presupuesto_tokens_en_politica`.

## Revisado sin hallazgos

En el diff de la correccion: sin `unwrap`/`expect`/`panic!` sobre datos de entrada (`bytes_stdout` usa `try_from` y `unwrap_or(u64::MAX)` mas uno, alineado con `salida(false)`, que añade `\n`). Sin `unsafe`, sin `f64`, sin bloqueo de hilo, sin dependencia nueva. El `clone` de tarea y cuerpo en `auto::paso` esta fuera de un bucle caliente. `tope_tokens_mas_estricto` es el mismo `min` que ya habia; no se reabre el MENOR de la ronda 1.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1 (el test nuevo afirma que `sin-transcripcion` no es `sin-fuente` y `c22` sigue en verde con la linea que el plan no pide)

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-059/revision/informe-revision-1-rust-wasm-reviewer.md` — texto original de IMP-1 e IMP-2; la peticion lo cita y no lo incluye en el contexto.
- `crates/tc2/src/transcripcion.rs` — motivos reales de `medir` (`sin-config` solo si `config` es `None`; sin fichero, `sin-transcripcion`).
- `crates/tc2/src/lib.rs` y `crates/tc2/src/instalacion.rs` — `dir_claude()` es `Some` si hay perfil de usuario; `catalogo` re-ejecuta la pausa.
- `crates/tc2/src/estado/transaccion.rs` y `crates/tc2/src/estado/pendientes.rs` — la pendiente guarda la anotacion y al publicar se vuelve a `aplicar`.
- `crates/tc2/src/tarea/coste.rs` — definicion de `anotar_operaciones_git` (suma al campo; el diff de esta ronda no la toca).
- `crates/tc2/src/metricas/fila.rs` — `tokens_total` suma las fases con dato, `None` si no hay ninguna; es el gasto que usa `auto::paso`.
- `xtask/src/main.rs` — que incluye el perfil rapida citado, para no repetir la suite.
