# Informe de revision — TASK-058b (ronda 2)

- Commit revisado: 449c35c6fa9acc8f3da39fe7b41c0d68f939b211
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/agregado.rs:214-225 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — Paridad no detectaba % «a la primera» sobre `n` en vez de `con_revision`

- Donde (ronda 1): `crates/tc2/tests/metricas.rs:72-177` (paridad); correccion en `crates/tc2/src/metricas/agregado.rs:214-225` (test unitario nuevo) y rustdoc `49-51`.
- Que pasaba: La extension de paridad solo ejercitaba ceros; mutar el divisor del % a `filas.len()` no hacia fallar `paridad_con_taskctl_metricas`.
- Verificacion ronda 2:
  1. Existe `metricas::agregado::tests::pct_a_la_primera_sobre_con_revision_no_n` en el commit revisado (tres filas misma version: 2 con revision, 1 sin; 1 `a_la_primera`; espera 50.0 %, no 33.3).
  2. `cargo test -p tc2 --locked pct_a_la_primera` → **1 passed** (filtro 1137 tests).
  3. Mutacion local (sin commit): en `grupo_desde_filas`, `aprobadas / revisadas.len()` → `aprobadas / filas.len()`.
  4. Mismo comando → **FAILED** — `left: Some(33.3)` `right: Some(50.0)` en `agregado.rs:224`.
  5. Divisor restaurado a `revisadas.len()`; test vuelve a verde; working tree sin cambios en `agregado.rs`.
- Estado: **corregido** — la red de mutacion pedida en ronda 1 cubre el criterio del plan para el % (IMP-1). La ampliacion del fixture de paridad con valores no cero queda fuera del diff de esta ronda y no se re-verifica aqui.

Sin hallazgos nuevos en el alcance acotado (solo IMP-1).

## Regla 4D

- Duplicacion: cumple — un solo test unitario para el % sin copiar la logica de paridad.
- Desviacion: cumple — el test vive junto a `grupo_desde_filas` y usa el mismo helper `f` / `por_version` que el modulo.
- Diluvio: cumple — sin abstracciones nuevas; comentario de mutacion en el propio `#[test]`.
- Disfraz: cumple — el test afirma `50.0` y rechaza explicitamente `redondeo(100/3, 1)`; la mutacion del divisor lo pone en rojo.

## Lecturas fuera del contexto permitido

ninguna

## Alcance

Ficheros del diff incremental `4e40c6fe..449c35c6` revisados en esta ronda: `crates/tc2/src/metricas/agregado.rs` (rustdoc + test en `mod tests`).

Limite JS-WASM: no aplica — `tc2` es CLI nativo; sin cambios `wasm_bindgen` ni objetivo `wasm32`.

## Reproduccion

| Paso | Comando / accion | Resultado |
|---|---|---|
| Checkout | `git checkout 449c35c6` (detached HEAD) | OK |
| Test nuevo | `cargo test -p tc2 --locked pct_a_la_primera` | **1 passed** |
| Mutacion IMP-1 | divisor `filas.len()` en `agregado.rs:100` | test **FAILED** (33.3 vs 50.0) |
| Restauracion | divisor `revisadas.len()` | **1 passed**; sin diff en `agregado.rs` |

Nota: revision acotada a IMP-1; no se repite la suite completa de ronda 1 (26 tests `metricas`) ni la puerta fmt/clippy, acorde a la peticion.

## Revisado sin hallazgos

- Formula de produccion en `grupo_desde_filas` (linea 99-100): sigue usando `revisadas.len()` como denominador; coherente con el test nuevo.
- Rustdoc de `pct_aprobada_primera` (MENOR-1 de ronda 1): alineado con `None` sin revisadas y `Some(0.0)` si ninguna aprobo; fuera de tabla de esta ronda.

## Notas fuera de tabla

- IMP-1 en ronda 1 citaba `tests/metricas.rs`; la correccion añade cobertura en tests integrados del modulo `agregado`, suficiente para la mutacion del plan sin tocar el fixture JSON de paridad.