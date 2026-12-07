# Informe de revision — TASK-172b (ronda 1)

- Commit revisado: 8927cef00837af665c65f4d8aa8a392d0d2d18f1
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/transcripcion.rs:74 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/tarea/coste.rs:136 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. Propuesta: aprobada (los dos MENOR se pueden aceptar).

**MEN-1 (4D, Duplicacion).** `normalizar` y `Filtro::dentro` son otra copia de «esta ruta esta dentro de esta otra, comparando canonicas»: ya existen `git::misma_ruta`, `desinstalar/proyecto.rs::dentro` y `ciclo/mod.rs::dentro_de`. La semantica no es identica (aqui, ruta inexistente en minusculas y prefijo con `/`, como `path.relative` de la 0.16), por eso no es IMPORTANTE. No bloquea.

**MEN-2.** `Cuerpo::costes()` acepta una fila con cualquier numero de celdas y no salta los bloques de codigo; `leerCostes` de la 0.16 solo lee filas de 9 u 11 celdas fuera de bloques. Solo afecta a filas editadas a mano: tc2 las contaria para restar y la 0.16 no. No es alcanzable con lo que escribe tc2.

## Alcance

Ficheros del diff que casaron con los patrones: `ciclo/mod.rs`, `ciclo/operacion.rs`, `estimacion/real.rs`, `i18n/catalogo/ciclo.rs`, `lib.rs`, `lote/mod.rs`, `tarea/coste.rs` (nuevo), `tarea/cuerpo.rs`, `tarea/mod.rs`, `transcripcion.rs` (nuevo), `tests/ciclo.rs`. Sin `Cargo.toml` ni `Cargo.lock`. No hay `#[wasm_bindgen]` ni cambio de firma exportada al limite JS-WASM (crate nativo `tc2`). La firma publica `ciclo::orden_pausa` y `pausa_en` cambia, pero su unico llamador es `lib.rs`, ya actualizado.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-172b-r1`, rama `feature/task-172-f3-14-parar-una-tarea-guardando-todos-su`, `CARGO_TARGET_DIR` dentro. Borrado al terminar.
- `cargo test -p tc2 --lib -- ciclo tarea estimacion transcripcion metricas lote`: 134 pasan, 1 ignorado.
- `cargo test -p tc2 --test ciclo --test estimacion --test metricas`: 44 pasan.
- `cargo clippy -p tc2 --all-targets -- -D warnings`: sin avisos.
- Mutacion (14, todas en el clon, cada una restaurada despues), todas MATADAS:
  - C1: fila sin sumar `tokens_implementacion`; sumar sin fila; quitar el filtro de ventana, de rama o de `cwd`; `message.id` gana la primera aparicion en vez de la ultima; el test de integracion `c22` tambien muere sin el filtro de ventana.
  - C2: no restar lo anotado (campos y total, unitario e integracion `c22`); quitar el prefijo `dif:`; `coste_de` siempre `None`; ya en pausa ignorar la diferencia del coste; no aplicar el coste en la primera pausa.
- Sonda (test temporal en el clon, no commiteado): `pausa --sesion` sin red con la transcripcion terminada en una linea truncada da `coste-sumado=3250 pendiente=si`; `reanudar` con red publica y dice `coste=3250`; hay una sola fila y `tokens_implementacion: 3250`; una segunda `pausa --sesion` con la misma transcripcion da `coste-sumado=0` sin fila nueva. Se uso solo una transcripcion sintetica, ninguna de `~/.claude`.
- Paridad con la 0.16 (leidas `coste-transcripcion.ts`, `coste-automatico.ts`, `coste-registro.ts`): ultima aparicion por `message.id`, ventanas start→review, filtro de `timestamp`, `gitBranch` y `cwd`, filas validas de la sesion, `otra-fase`, `sin-reparto`, campo que encoge, 2^53 y prefijo `dif:`. Un `usage` con numero decimal o exponencial cuenta 0 aqui (`as_u64`) y su valor en la 0.16; los reales son enteros.

## Revisado sin hallazgos

- Doble conteo: resta contra el estado fresco dentro de `aplicar`, tambien en reintento y en la pendiente; fila y `tokens_<fase>` en el mismo `Cambio`, y todo o nada.
- Pendiente sin cifra o con cifra ilegible: se aplica como pausa sin coste y no vuelve a medir (`coste_de`, probado en `pendiente_con_coste_no_duplica`).
- Casts y desbordamientos: `try_from` con `saturating_mul`, sumas saturadas, tope 2^53 en `tokens_<fase>`, `ms_de_iso` limitado a anio de 4 digitos. Sin `unwrap`, `expect` ni indexado sobre entrada externa fuera de tests.
- Parseo JSONL: linea truncada, no JSON y de usuario se ignoran; `from_utf8_lossy` no falla.
- La pausa nunca se bloquea por el coste: todo fallo de medida o de registro es `coste-no-medido` o `coste-no-registrado` y la pausa sigue.
- Migracion de `estimacion/real.rs` a `Cuerpo::costes()`: mismas celdas `fecha` y `total` y mismo criterio; el test de integracion `estimacion` (tabla de 4 columnas) sigue verde.
- `reanudar` toma `coste=` de `metricas::fila(...).tokens_total()`, la cifra del lote.

## Regla 4D

- Duplicacion: MEN-1
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `coste-transcripcion.ts`, `coste-automatico.ts` y `coste-registro.ts` del plugin 0.20.0 (pedido en el encargo): para comprobar la paridad de la medida y de la resta.
- `crates/tc2/src/tabla_md.rs` y `crates/tc2/src/fecha.rs`: para el lector de tablas y el parseo de fechas que usan `Cuerpo::costes` y el filtro.
- `crates/tc2/src/git/mod.rs` y `crates/tc2/src/desinstalar/proyecto.rs`: para MEN-1 (otras copias de la comparacion de rutas).
