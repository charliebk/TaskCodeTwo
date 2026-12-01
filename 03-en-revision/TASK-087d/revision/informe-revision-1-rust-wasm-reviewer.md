# Informe de revision — TASK-087d (ronda 1)

- Commit revisado: c03ea1dcd8772ad1de9596e410a3fa9f0b2598b4
- Revisor: rust-wasm-reviewer (general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/mod.rs:512 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — Ningun test cubre llamar sin flags con el presupuesto ya en el diario

El limite de la puerta sale de `ampliar(d.presupuesto(), self.p.presupuesto)` (mod.rs:512), es decir, del
diario cuando la llamada no repite las cifras. Es el uso normal tras el `lanzado` (repetir `tc2 lote` sin
flags), y el test de integracion `presupuesto_para_y_reanuda_ampliado` pasa SIEMPRE el pedido con la
cifra (`p.presupuesto.tokens = Some(1500)` en todas las llamadas, luego 3000). Los unitarios cubren
`ampliar` suelta (`ampliar(vigente, p(None, None)) == (vigente, None)`), no que `paso` use ese limite.

Reproduccion (mutacion en el clon): sustituir la rama `Some(d)` por
`(self.p.presupuesto, ampliar(d.presupuesto(), self.p.presupuesto).1)` (el limite sale solo del pedido y el
diario se ignora). Resultado: `cargo test -p tc2 --lib -- lote` 29/29 VERDE y
`cargo test -p tc2 --test lote presupuesto_para` 1/1 VERDE. Con ese cambio, una llamada sin flags a un lote
con presupuesto lo deja sin tope y reserva la tarea que debia parar. Falta un caso: segunda llamada con
`pedido` sin `presupuesto` (o una llamada sin flags tras el `lanzado` con tope) que siga dando
`presupuesto-de-lote`.

## Alcance

Ficheros del diff que casan con los patrones: `crates/tc2/src/i18n/catalogo/lote.rs`,
`crates/tc2/src/lote/{diario,mod,paso}.rs`, `crates/tc2/tests/lote.rs`. Sin `#[wasm_bindgen]` ni limite
JS-WASM (es el CLI nativo); sin `unsafe`; sin cambios en `Cargo.toml`/`Cargo.lock`.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-087d-r1`, rama de la tarea, `CARGO_TARGET_DIR` propio.
- `cargo test -p tc2 --lib -- lote progreso metricas`: 67 passed, 0 failed.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio.
- `cargo test -p tc2 --test lote`: 8 passed (328 s).
- Mutaciones sobre `cargo test -p tc2 --lib -- lote` (rojo = detectada):
  - `>` a `>=` en `sobre_presupuesto`, quitar la tipica de la suma: rojo (`paso::tests::sobre_presupuesto`).
  - `clave()` sin `tokens`/`minutos`: rojo (`anotar_presupuesto_ampliado`).
  - `presupuesto()` con el primer evento en vez del ultimo: rojo (2 tests de diario).
  - Quitar `skip_serializing_if` de `tokens`: rojo (`presupuesto_en_lanzado_y_compat`).
  - Solo una fase de tokens, minutos sin descontar `lanzado`, mediana por maximo: rojo (`gasto_del_lote`).
  - `ampliar` priorizando el vigente: rojo (`ampliar_presupuesto`).
  - Aceptar 0, cruzar tokens y tiempo en `pedido_de`: rojo (`pedido_y_guarda_de_persona`).
  - Suma sin saturar (`wrapping_add`): no compila por tipo ambiguo, sin veredicto; `sobre_presupuesto` si prueba `u64::MAX` y satura.
  - Limite solo del pedido (IMP-1): VERDE en unitarios y en el de integracion. Superviviente.
  - Renombrar el motivo `presupuesto-sin-reanudar`: verde en unitarios, pero lo cubre el de integracion (asercion del motivo); no es hallazgo.
- Cifras extremas: ida y vuelta del diario con `tokens` y `minutos` = `u64::MAX`: igual; `tokens: "x"` en un diario: ilegible (falla cerrado), como espera el plan.

## Revisado sin hallazgos

- Compatibilidad del diario: `tokens`/`minutos` con `default` y `skip_serializing_if`, un diario sin presupuesto no los escribe y uno anterior se lee; `deny_unknown_fields` se mantiene con dos campos planos.
- Deduplicacion con `clave()`: `Anotar` compara con el ultimo evento de su clase, asi que 3000, 2000, 3000 son tres eventos y repetir el ultimo converge.
- Puerta solo en `Paso::Reservar`, antes de anotar `empezada`: no aparta ni anota `parada`; el test de integracion lo comprueba (diario sin `apartada`/`parada`, sin `empezada` de TASK-002, sin `base:`).
- Ampliacion con `--reanudar` (con y sin parada pendiente, en la misma transaccion que `reanudado`) y rechazo sin `--reanudar` con otras cifras, sin escribir nada.
- Aritmetica: `saturating_add` en las sumas, `saturating_sub` si `lanzado` es futuro, minutos de calendario truncados, mediana (`total_cmp`, sin NaN posible), `round() as u64` satura y un tiempo negativo da 0 sin panico; `segundos_de` limita el año a 4 digitos, sin desbordar el `i64` de la resta.
- Sin `unwrap`/`expect`/indexado nuevo sobre datos externos.

## Regla 4D

- Duplicacion: cumple (`paso::sobre_presupuesto` es la decision pura y el metodo de `Lote` solo la usa; `mediana`, `fila` y `segundos_de` se reutilizan)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (IMP-1 es de cobertura; que `--presupuesto-tokens` solo pare con tokens que alguien anote esta dicho en la doc del modulo)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estimacion/estimar.rs` (`mediana`), `crates/tc2/src/fecha.rs` (`segundos_de`) y `crates/tc2/src/metricas/fila.rs` (`fila`): para comprobar NaN, rango del año y que `tokens` son las 3 fases sin informes. Sin hallazgos.
