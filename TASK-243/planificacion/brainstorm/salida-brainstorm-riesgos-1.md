# Salida del brainstorm: riesgos (ronda 1)

> Reutilizada de la TASK-131 (ronda 1), de la que la TASK-243 es la parte b por troceo. A esta tarea le toca solo la exposicion en `tc2 panel --json`; el calculo es de la TASK-242.

Fuentes leídas: `crates/tc2/src/tarea/coste.rs`, `transcripcion.rs`, `tarea/modelos.rs`, `panel/datos.rs`, `metricas/fila.rs`, `config/claves.rs`, `docs/adr/F11-1-panel-web.md`.

## Modos de fallo, de más grave a menos
- **Presentar como gasto real lo que no lo es.** El ADR F11-1 (línea 99) fija `usd`; la persona paga suscripción («sin gasto extra»). Mitigación: etiqueta obligatoria «equivalente en precio de API» en el JSON y en la vista, nunca «gasto».
- **Alias que lleva a la tarifa equivocada.** `roles.*.modelo` guarda `opus`/`sonnet`; `config/claves.rs:37` `MODELOS` tiene 3 nombres; versiones distintas de un mismo alias pueden tener tarifas muy distintas; nombres con fecha y `<synthetic>`; `modelo_valido` (`tarea/modelos.rs:55`) rechaza `[`. Mitigación: modelo sin tarifa exacta → `usd: null` con aviso; nunca heredar tarifa por prefijo.
- **Precio aplicado con la tarifa de hoy:** cambiar las tarifas recalcula tareas cerradas. Mitigación: `fuente_tarifa` (defecto del binario con fecha, o config) en cada tarea.
- **Caché de escritura 5 min y 1 h mezcladas:** `Uso` tiene un solo `cache_escritura` (`coste.rs:57`, `transcripcion.rs:156`); `## Coste` (11 columnas) no las separa. Mitigación: `exacto=false` con caché de escritura, o declarar a la vista que se asume 5 min.
- **Bytes valorados como tokens:** `FASES_TOKENS` incluye `operaciones_git` (bytes, `coste.rs:255`) y `Fila::tokens_total` los suma (`fila.rs:555`). Mitigación: excluir `operaciones_git` explícitamente.
- **Doble cuenta o hueco entre filas y frontmatter:** filas `finish`/`manual` sin desglose ni modelo (`coste.rs:376`); `agente:a,b` con varios ids; `tokens_<fase>` puede no cuadrar con la suma (0.16 solo total). Mitigación: una sola fuente por fase; el resto estimado solo con la diferencia, nunca negativa.
- **Redondeo:** f64 acumulado o redondeo por tarea rompe «suma exacta». El validador no tiene nodo decimal (`Nodo`: Entero, Texto, Objeto cerrado…); un `3.75` del YAML entra como f64. Mitigación: enteros (micro-US$ por millón); dejar escrita la regla de qué se suma.

## Estados intermedios y fallos parciales
- Calcular al leer no deja nada a medias; persistir en `tarea.md` podría descuadrar.
- Config inválida: `esquema_json` (`claves.rs:594`) falla cerrado; una tarifa mal escrita podría dejar sin arrancar todo `tc2`. Decidir el radio de fallo.
- Tarifas de contexto largo (>200k por petición): no aplicables con cifras agregadas; otro caso de falso «exacto».

## Compatibilidad hacia atrás
- `TOPE_CLAVES = 15` (`claves.rs:16`) lleno: `tarifas` rompe el test de la línea 689 sin adenda F1-11 o sin anidarla en una clave existente.
- Contrato v1 solo aditivo; no tocar `Tokens` ni `tareas[].tokens` (`datos.rs:129`); nombres prometidos en el ADR línea 99: `modelo`, `tokens`, `usd`, `exacto`, `fuente_tarifa`.
- `## Coste` tiene 11 columnas compartidas con `taskctl registrar-coste` de la 0.16: no añadir columnas.

## Vuelta atrás
- Reversible si se calcula al leer; no si se persiste en `tarea.md`.

## El riesgo que más preocupa
- Un `usd` «exacto» con el alias resuelto a la tarifa equivocada, presentado como gasto.

## Puntos sin retorno
- Escribir coste o columnas nuevas en `## Coste`.

## Descartado a propósito
- Concurrencia (cálculo puro). Privacidad (nada nuevo sensible; JSON local en 127.0.0.1).

## Desacuerdos previstos
- Con arquitectura sobre `usd` sin calificar: marcador `equivalente_api: true` o adenda.
- Sobre «exacto»: sin reparto 5m/1h, sin tramo de contexto largo y con modelo de alias → `exacto=false`.
- Troceo: 131a (clave `tarifas`, decimal o enteros, adenda F1-11) y 131b (cálculo en `metricas` y `coste` en el panel); ~280 min, 140 por parte con 2 verificaciones de ~50 min.

## Suposiciones no verificadas
- Las tarifas públicas actuales y los multiplicadores de caché (1,25× y 2×): confirmar en la página oficial y fecharlas.
- Si las transcripciones traen `usage.cache_creation.ephemeral_5m/1h_input_tokens`.
- Si `message.model` lleva alguna vez `[1m]`.
- Si el fallo cerrado de `config/validar.rs` aborta todo `tc2` o solo la orden.
