# Informe de revision — TASK-058b (ronda 1)

- Commit revisado: 4e40c6fe53bd4e5e9982a54a6d7436ec685c3558
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/metricas.rs:72-177 | plan |
| MENOR-1 | MENOR | corregido | crates/tc2/src/metricas/agregado.rs:49-50 | implementacion |

Debajo, la reproduccion de cada hallazgo.

### IMPORTANTE-1 — Paridad de «a la primera» no cubre % distinto de cero

- Donde: `crates/tc2/tests/metricas.rs:72-177`, `crates/tc2/tests/fixtures/metricas/paridad-taskctl-metricas.json`, `crates/tc2/src/metricas/agregado.rs:97-99`
- Que pasa: Las aserciones nuevas de `paridad_con_taskctl_metricas` sobre `aprobadasPrimera`, `pctAprobadaPrimera` y `hallazgosPorSeveridad` solo ejercitan valores nulos o cero en el fixture. En `filas_del_fixture` todos los informes reciben el mismo texto placeholder sin tabla de hallazgos y sin linea `- Veredicto:` reconocible, de modo que agregados y fixture coinciden en cero por construccion, no por parseo real del corpus.
- Reproduccion:
  1. Clon limpio: `%TEMP%\task058b-review-199826386`, checkout `4e40c6fe`.
  2. Mutacion en `agregado.rs`: sustituir `aprobadas as f64 / revisadas.len() as f64` por `aprobadas as f64 / filas.len() as f64` (la del plan: % sobre `n` en vez de `conRevision`).
  3. `cargo test -p tc2 --locked paridad_con_taskctl_metricas` → **OK** (sigue en verde).
  4. Contrastes que si fallan en mutaciones distintas: quitar `sin_tabla_en > 0` en `resumir_con_claves` → paridad falla en `con_hallazgos`; forzar `true` en `aprobada_a_la_primera_016` → falla `a_la_primera_solo_ronda_1_aprobada`.
- Impacto: Una regresion en la formula del % «a la primera» (base `conRevision` vs `n`, redondeo incorrecto) puede colarse sin que la paridad con taskctl se ponga roja; el criterio 1 del plan pedia fixture/corpus ampliado y mutacion sobre ese %.
- Sugerencia: Regenerar o ampliar `paridad-taskctl-metricas.json` con al menos un grupo donde `aprobadasPrimera > 0` y/o hallazgos no nulos, y alimentar `filas_del_fixture` con textos de informe representativos (tabla bajo `## Hallazgos`, `- Veredicto:`). Re-ejecutar la mutacion del divisor; el test debe fallar.

### MENOR-1 — Doc incoherente en `pct_aprobada_primera`

- Donde: `crates/tc2/src/metricas/agregado.rs:49-50` frente a `97-99`
- Que pasa: El comentario dice `` `None` si es 0 ``; la implementacion devuelve `Some(0.0)` cuando hay revisadas pero ninguna aprobo en ronda 1. El JSON y la salida tabla (`0% (0)`) coinciden con taskctl; solo el rustdoc diverge.
- Reproduccion: Lectura del diff; paridad y `orden_metricas_uso_y_json` muestran `0% (0)` con fixture en cero.
- Impacto: Confusion para mantenedores; sin efecto en runtime.
- Sugerencia: Ajustar el comentario a `` `None` si no hay revisadas `` (o documentar la convencion real).

## Regla 4D

- Duplicacion: cumple — `aprobada_a_la_primera_016` / `_20` son adaptadores minimo 0.16/2.0; `metricas::hallazgos::veredicto_ronda` no duplica `hallazgos::veredicto_ronda` (contratos distintos). `es_revision_ia` no es `revision::revision_ia` (estado de plataforma).
- Desviacion: cumple — alcance acotado a metricas; sin origen de hallazgos ni lote (como el plan).
- Diluvio: cumple — `hallazgos.rs` concentra parsers que en el plan sustituyen logica de taskctl; no hay abstraccion gratuita.
- Disfraz: IMP-1 — la extension de paridad prometida en el plan no red para el % ni conteos distintos de cero.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/hallazgos/mod.rs:1643` — comparar candidato 4D `veredicto_ronda` (revisor) con el homonimo de metricas; distinto proposito y firma.

## Alcance

Ficheros del diff revisados: `i18n/catalogo/metricas.rs`, `lote/informe.rs` (solo helper de test), `metricas/{mod,agregado,fila,fuente,hallazgos}.rs`, `tests/metricas.rs`.

Limite JS-WASM: no aplica — `tc2` es binario CLI nativo; el diff no toca `wasm_bindgen` ni objetivo `wasm32-unknown-unknown`.

## Reproduccion

| Paso | Comando / accion | Resultado |
|---|---|---|
| Clon | `git clone` → `%TEMP%\task058b-review-199826386`, checkout `4e40c6fe` | OK |
| Formato | `cargo fmt --check` (raiz del workspace) | OK |
| Clippy | `cargo clippy -p tc2 --all-targets --locked -- -D warnings` | OK |
| Tests | `cargo test -p tc2 --locked metricas` | 26 passed |
| Tests modulo | `cargo test -p tc2 --locked hallazgos::` | 39 passed |
| wasm32 | No configurado para `tc2` | No ejecutado (N/A) |
| Criterio 2 | `target\debug\tc2.exe metricas --por-version --hasta 2026-11-13 --repo ToolsaWeb --repo OpenDockTrading` | 0.16.0: **0% (0)** en ambos; 0.14.0: **4,8% (1)** ToolsaWeb, **3,8% (1)** OpenDockTrading; tabla hallazgos con C/I/M agregados |
| Mutacion a_la_primera | `aprobada_a_la_primera_016` → siempre `true` | `a_la_primera_solo_ronda_1_aprobada` **FAILED** |
| Mutacion sin_tabla | quitar `sin_tabla_en > 0` en `resumir_con_claves` | `paridad_con_taskctl_metricas` **FAILED** (`con hallazgos`) |
| Mutacion % (plan) | divisor `filas.len()` en lugar de `revisadas.len()` | `paridad_con_taskctl_metricas` **OK** (hueco IMP-1) |

## Revisado sin hallazgos

- Ownership y propagacion de errores en `fuente::filas` (`leer_varios` → `Result`).
- Politica fail-closed de veredictos 0.16 (`pendiente` / `cambios-solicitados` / `aprobada` con prefijo) y ruta 2.0 (`resumir_20`, `fila_20_desde_revision_ia`).
- Parser 0.16: bloques de codigo (`dentro_de_bloque`), deduplicacion `(revisor, id)`, severidad de ultima ronda.
- Agregacion por version: `con_hallazgos` / `sin_tabla_hallazgos` / suma por severidad solo con tabla completa.
- Salida i18n/JSON/tablas (`a_la_primera`, columnas C/I/M, segunda tabla de hallazgos por version).
- Numerica: redondeo de % a un decimal al estilo taskctl sobre datos reales (criterio 2).
- `unsafe` y rendimiento en bucles calientes: no aplicable al diff.