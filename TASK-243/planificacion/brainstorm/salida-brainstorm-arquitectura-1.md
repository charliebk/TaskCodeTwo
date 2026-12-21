# Salida del brainstorm: arquitectura (ronda 1)

> Reutilizada de la TASK-131 (ronda 1), de la que la TASK-243 es la parte b por troceo. A esta tarea le toca solo la exposicion en `tc2 panel --json`; el calculo es de la TASK-242.

## Enfoque propuesto
- Tarifas y cálculo en un módulo puro nuevo `crates/tc2/src/metricas/coste.rs` (ADR F11-1 §Precios, línea 146: «dentro de `metricas`, no en `panel`»). `panel::datos` solo reúne.
- Hechos (tokens) y configuración (tarifas) separados: `Fila` gana el desglose por fase leído de `## Coste`, no dinero. El dinero: `coste::de_tarea(&Fila, &Tarifas) -> CosteTarea`; el modelo de cada fase sale de `Fila.acierto.eleccion` (`metricas/acierto.rs:90`).
- **Dinero en enteros:** tarifa `u64` en µUS$ por millón de tokens; coste de fase `Σ tokens_i × tarifa_i` en `u128`, redondeado una sola vez en la fase a µUS$ (`u64`); tarea = suma de fases; proyecto = suma de tareas. Sin `f64` acumulado: «proyecto = Σ tareas» por construcción.
- **Exacto:** una fase es exacta si sus filas válidas de `## Coste` tienen las 4 celdas y su suma es igual a `tokens_<fase>`; si no, el resto se valora con una tarifa `combinada` por modelo y la fase lleva `exacto: false`. Tarea exacta solo si lo son todas sus fases con dato. `operaciones_git` (bytes) nunca se valora; `verificacion` sin modelo → `usd_micro: null`.
- **Tarifas por defecto:** constante `TARIFAS_PUBLICAS` en `metricas/coste.rs` con claves `haiku`/`sonnet`/`opus` (las de `config::MODELOS`); cifras copiadas de la página oficial de precios de Anthropic el día de la implementación, con URL y `FECHA_TARIFAS` en el comentario y en la adenda del ADR. Salida `fuente_tarifa: "publica:AAAA-MM-DD" | "config"`.
- **Exposición:** `tc2 panel --json`: `tareas[].coste` (por fase: `modelo`, 4 tokens, `usd_micro`, `exacto`) y `coste` raíz (`total_usd_micro`, `medio_por_terminada_usd_micro`, `exacto`, `fuente_tarifa`). `tc2 metricas` no se toca (sería diluvio).

## Qué se extiende y qué se crea
- `tarea/coste.rs`: `FilaCoste::anotada()` y `numero()` privados pasan a API pública `FilaCoste::cifras() -> Option<(Option<[u64;4]>, u64)>`.
- `metricas/acierto.rs:137` (`tokens_por_revisora`): hoy parsea `numeros[5]` por su cuenta (duplicación); pasa a usar `cifras()`.
- `metricas/fila.rs`: `desglose: [Option<[u64;4]>; 5]` calculado en `fila()` desde `cuerpo.costes()`.
- `metricas/coste.rs` (nuevo): `Tarifa {entrada, salida, cache_escritura, cache_lectura, combinada}` en µUS$/MTok, `Tarifas::resolver(Option<&BTreeMap<..>>)`, `de_tarea`, `de_proyecto`. No existe tabla de precios en el repo; el `precios.toml` de Topoplanet es una cifra por modelo sin desglose.
- `config/mod.rs` + `config/claves.rs`: clave opcional `tarifas` (`Option<BTreeMap<String, TarifaConfig>>`); la config no conoce las cifras públicas (`config` no depende de `metricas`).
- `panel/mod.rs` + `panel/datos.rs`: `panel_de` lee la config con `config::de_base_o_suelo_con_aviso`; `Entrada` gana `tarifas`; `componer` llama a `coste::de_tarea`.

## Límites que cruza
- Esquema de configuración: `TOPE_CLAVES` 15 → 16 (`config/claves.rs:16`); regenerar `crates/tc2/esquemas/config.schema.json`; adenda a F1-11.
- Contrato v1 del panel: campos nuevos opcionales, sin subir `version`; adenda en F11-1 que nombre `metricas::coste`.
- Desviación del ADR a nombrar: el ADR dice `usd` (línea 99); se propone `usd_micro` entero.
- API de `tarea::coste`: solo se expone lectura.

## La decisión que más preocupa
- Redondeo en la fase: total del proyecto = suma exacta de lo publicado (puede diferir unos µUS$ de valorar todo de golpe). El panel (F11-5) nunca debe recalcular en JS.

## Orden y estimación
1. `FilaCoste::cifras()` + `tokens_por_revisora` (refactor). 2. `Fila.desglose`. 3. `metricas/coste.rs`. 4. Clave `tarifas` + esquema + adenda F1-11. 5. `panel::datos`/`panel_de` + adenda F11-1.
- ~190 min; trocear: 131a (pasos 1-4) ~110 min; 131b (paso 5) ~80 min.

## Alternativas descartadas
- `.taskcode/precios.toml` aparte: el criterio exige `config.yml` y se perdería la validación del esquema.
- Valores por defecto con `con_defecto(json!)` en `claves.rs`: mete las cifras en `config` e invierte la dependencia o duplica la constante.

## Desacuerdos previstos
- Tarifa `combinada` por defecto: no puede salir de la página pública (es una mezcla); partir de `precios.toml` de Topoplanet marcado en `fuente_tarifa`, o `null` (estimación sin dinero).
- Tarifa en YAML como decimal (`3.0`), convertida una vez a µUS$ con máximo 6 decimales.

## Suposiciones no verificadas
- Que `haiku`/`sonnet`/`opus` basten aunque el precio dependa de la versión.
- Que `cache_escritura` sea siempre de 5 min (1,25×); `## Coste` no lo distingue (`tarea/coste.rs:31`).
- Que `de_base_o_suelo_con_aviso` valga para la 0.16 sin config.
- Que `serde_saphyr` admita decimales con `config/validar.rs`.
- Que `Fila` no se construya fuera de `fila()`/`fila_vacia`.
