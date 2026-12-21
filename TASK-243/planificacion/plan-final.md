# Plan — TASK-243: F11-3b Coste por tarea en tc2 panel --json

> Parte b de la TASK-131, troceada por la regla de una hora. Este es el plan unificado de la TASK-131 (roles arquitectura y riesgos, ronda 1); a esta tarea le toca SOLO la «Parte b» (paso 5 del orden) y el test de contrato de la parte b. El calculo de `metricas::coste` (parte a) lo entrega la TASK-242, de la que depende.

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; 2 por complejidad media declarada = heuristica. Los desacuerdos se senalan, no se promedian. [U] = aportado por el unificador.)

## Enfoque propuesto

Duracion estimada: 110 min (solo la parte b; la parte a, 170, es la TASK-242. No se trocea mas: es un solo paso que no se puede probar por separado, cada una con su verificacion de ~50; senales: ~8 ficheros, 3 capas tarea/metricas/config + panel, 3 criterios, 2 adendas)
Decidido por la persona: se trocea (a = calculo en biblioteca, b = `tc2 panel --json`); se calcula al leer, nada en `tarea.md` ni columnas nuevas en `## Coste`; sin dependencias nuevas ni `.github/`.
Orden (arquitectura): 1 `FilaCoste::cifras()` y `tokens_por_revisora` encima; 2 `Fila.desglose`; 3 `metricas/coste.rs` nuevo (enteros µUS$, redondeo una vez por fase, tarea = Σ fases, proyecto = Σ tareas); 4 clave `tarifas` + esquema + adenda F1-11 (`TOPE_CLAVES` 15→16); 5 (parte b) `panel::datos` + adenda F11-1.
Honestidad (persona, gana riesgos): todo importe lleva `equivalente_api: true`, nunca «gasto»; `fuente_tarifa` en cada tarea y en la raiz; cifras publicas copiadas de la pagina oficial de Anthropic el dia de implementar, con URL y fecha en codigo y adenda.

## Reutilizacion (Regla 4D)

- `FilaCoste::anotada`/`numero`/`total` — `tarea/coste.rs:169,191,197` — pasan a `FilaCoste::cifras()` publica; usos que la deben usar todos: `metricas/acierto.rs:137` (`numeros[5]` a mano, duplicacion) y `estimacion/real.rs:141` (`f.total()` + parse propio) [U: este segundo sitio no lo nombro ningun rol].
- `acierto::eleccion` + `Cuerpo::modelo_usado_en` — `metricas/acierto.rs:90`, `tarea/modelos.rs:100` — modelo por fase; `modelo_usado=false` (alias anotado) o `MIXTO` no da tarifa exacta.
- `config::de_base_o_suelo_con_aviso` (`config/mod.rs:680`) para leer `tarifas` en el panel; `config::MODELOS` (`config/claves.rs:37`) solo como referencia, no como clave de tarifa.
- Nuevo: `metricas/coste.rs` (`Tarifa`, `TARIFAS_PUBLICAS`, `FECHA_TARIFAS`, `Tarifas::resolver`, `de_tarea`, `de_proyecto`) — arquitectura: no hay tabla de precios en el repo y `precios.toml` de Topoplanet no desglosa.

## Desacuerdos entre roles, y como se resuelven

- Nombre del importe — arquitectura: `usd_micro` sin calificar (desvia el `usd` del ADR F11-1:99) / riesgos: marcar «equivalente en precio de API» — gana riesgos (decision de la persona): `usd_micro` + `equivalente_api: true` en cada `coste`, con adenda F11-1.
- Clave de tarifa — arquitectura: defectos por alias `haiku`/`sonnet`/`opus`, modelo desde `eleccion` (que cae al alias anotado) / riesgos: alias lleva a tarifa equivocada, sin tarifa exacta → `null` — gana riesgos (persona): defectos por id exacto de modelo; alias, `MIXTO`, `<synthetic>` o id con `[1m]` → `usd_micro: null` + aviso; sin prefijos. Un alias solo valora si la config lo declara a mano, y entonces `exacto: false`.
- Tarifa `combinada` por defecto — arquitectura: sacarla de `precios.toml` de Topoplanet marcada, o `null` / riesgos: no se pronuncia — gana `null` [U]: no sale de la fuente publica (regla 5 de la persona) y depende del reparto de cache; la fase solo-total sale `estimado: true`, `usd_micro: null`; si la config da `combinada`, valor con `estimado: true`, `exacto: false`.
- Formato YAML — arquitectura: decimal (`3.0`) convertido una vez / riesgos: enteros µUS$ por millon (el validador no tiene nodo decimal) — gana riesgos: evita nodo nuevo y `f64`; el coste de legibilidad va a decision humana (contrato publico caro de deshacer).
- Caché 5m/1h — arquitectura: supone siempre 5 min (1,25x) / riesgos: `exacto=false` o declarar el supuesto — regla [U, la persona me delego]: fase con `cache_escritura > 0` se valora a tarifa 5 min y sale `exacto: false`; `## Coste` no separa 5m/1h (`tarea/coste.rs:31`) y 1h cuesta mas, asi que «exacto» no lo sostienen los datos.
- Regla de exacto — arquitectura: 4 celdas y suma = `tokens_<fase>` / riesgos: ademas modelo no alias y diferencia nunca negativa — gana riesgos (suma de condiciones): exacto = 4 celdas en todas las filas + suma = total + modelo usado exacto con tarifa + `cache_escritura == 0`; si suma > total, `exacto: false` y aviso; resto = `total.saturating_sub(suma)`.
- Troceo — arquitectura: a = pasos 1-4 (~110), b = panel (~80) / riesgos: a = config, b = calculo + panel (~140 + 140) — gana arquitectura (decision de la persona); la estimacion de riesgos (280) se acerca mas a la mia.
- Radio de fallo con config invalida — solo riesgos lo trae (falla cerrado en `claves.rs:594`, podria tumbar todo `tc2`) — arquitectura no lo trata; va a decision humana.

## Riesgos aceptados y que los contiene

- Tarifa de hoy recalcula tareas cerradas — riesgos — `fuente_tarifa` (`publica:AAAA-MM-DD` | `config`) por tarea.
- `operaciones_git` (bytes) valorado como tokens — riesgos — excluido explicitamente en `de_tarea`; test lo fija.
- Redondeo: total publicado difiere unos µUS$ de valorar todo junto — arquitectura — aceptado; F11-5 nunca recalcula en JS.
- Doble cuenta filas/frontmatter (`finish`/`manual`, `agente:a,b`) — riesgos — una sola fuente por fase; filas sin modelo → fase no exacta.
- Sin cubrir: criterio 1 «tarifa publica por defecto» con claves de id exacto deja sin dinero las tareas 0.16 solo-alias — se acepta como honesto y se dice en la adenda.
- Suposicion no verificada: tramo de contexto largo (>200k) solo aplica con `[1m]` en el modelo — riesgos (solo la duda) — mirar `message.model` en transcripciones reales.
- Suposicion no verificada: transcripciones con `ephemeral_5m/1h_input_tokens` — riesgos — si existen, otra tarea podria separar la caché.
- Suposicion no verificada: `de_base_o_suelo_con_aviso` vale para repos 0.16 sin config; `Fila` solo se construye en `fila()`/`fila_vacia` — arquitectura — comprobar antes del paso 2.
- Suposicion no verificada: multiplicadores de caché (1,25x/2x/0,1x) y cifras — ambos roles — se copian de la pagina oficial con fecha.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C1: sin config `Tarifas::resolver` da `TARIFAS_PUBLICAS` y `fuente publica:<fecha>`; con `tarifas` de un modelo sustituye solo ese y marca `config` — biblioteca + esquema regenerado — ignorar la config — arquitectura.
- C1: esquema acepta `tarifas` entera, rechaza decimal/negativa; tope de claves 16 — `config.schema.json`, test `claves.rs:689` — subir el tope sin adenda — riesgos.
- C2: fase con 4 celdas que cuadran → desglose y `usd_micro` = Σ tokens×tarifa redondeado una vez, `exacto: true` — `Fila` de fixture — cruzar tarifa entrada/salida — arquitectura.
- C2: solo total (0.16) → `estimado: true`, `usd_micro: null`; con `combinada` en config → valor y `exacto: false` — fixture — marcar exacto o heredar tarifa — riesgos.
- C2: alias/`MIXTO`/sin tarifa → `null` + aviso; `cache_escritura > 0` → `exacto: false`; `operaciones_git` no suma — fixture — heredar por prefijo o sumar bytes — riesgos.
- C3: proyecto = Σ tareas con importes cuyo redondeo conjunto difiere — biblioteca — recalcular el proyecto desde tokens o con `f64` — arquitectura y riesgos.
- Parte b: `tc2 panel --json` trae `tareas[].coste` y `coste` raiz con `equivalente_api: true` y no cambia `tokens`/`version` — contrato v1 — quitar o renombrar un campo existente — riesgos.

## Lo que necesita decision de una persona

- Aprobar el plan entero (`tc2 approve`): sin esa aprobacion no se implementa — el unificador no aprueba.
- Formato de tarifa en YAML: enteros µUS$/MTok (gana riesgos) frente a decimal legible (arquitectura) — es contrato publico de config y caro de deshacer.
- Radio de fallo con `tarifas` invalida: tumbar todo `tc2` (fallo cerrado actual) o solo el coste con aviso — solo lo trajo riesgos y depende de `config/validar.rs`, sin leer.
- Aceptar que las tareas 0.16 solo-alias salgan sin dinero salvo tarifa de alias en config — consecuencia de la regla de honestidad decidida.

## Troceo

### Parte a
Calculo en biblioteca (pasos 1-4): `FilaCoste::cifras()` (y sus dos usos), `Fila.desglose`, `metricas/coste.rs`, clave `tarifas` + esquema + adenda F1-11 con URL y fecha de las cifras; tests C1-C3. ~170 min.

### Parte b
Exposicion en `tc2 panel --json` (`tareas[].coste`, `coste` raiz, `equivalente_api`, `fuente_tarifa`), solo aditivo al contrato v1, adenda ADR F11-1 (nombra `metricas::coste` y `usd_micro` frente a `usd`); test de contrato. ~110 min.

## Decisiones tomadas con lo recomendado (tras el unificador)

- Tarifas en YAML como enteros en µUS$ por millon (el validador no tiene nodo decimal); la legibilidad se revisa a la vuelta de Carlos.
- Config de tarifas invalida: falla cerrado como el resto de la configuracion (sin caso especial).
- Tareas de la 0.16 con solo alias: sin importe salvo tarifa en la config.
- `FilaCoste::cifras()` sustituye tambien la lectura de `estimacion/real.rs:141`.
