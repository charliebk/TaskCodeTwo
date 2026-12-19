## Enfoque
Un solo hilo conductor: las 10 fricciones restantes se corrigen en el punto unico donde ya se decide cada cosa, sin modulos nuevos. Tres costuras: (a) `Salida` en `crates/tc2/src/lib.rs:108` y `contrato.rs:210/253` (el diagnostico solo va a stderr si falla; los avisos con codigo 0 salen de `con_aviso`, `lib.rs:309`); (b) el bloque `hallazgos/` mas `revision/guardar.rs`, que calcula la ronda; (c) `tarea/coste.rs` (`Coste::aplicar_a`), que ya escribe `tokens_<fase>`.

## Piezas y limites
- Salida y stderr (5, 8; criterio 1) — se extiende `Salida`, `contrato.rs` y los `.stderr` de `desinstalar/mod.rs:323-342` y `terminar/mod.rs`. stderr solo para fallos; el aviso con codigo 0 va a stdout con prefijo, o se omite. `finish` imprime su linea ok (stdout o tty: ver desacuerdos).
- `auto` sobre tarea terminada (9) y autorrevision que falta (14) — `crates/tc2/src/auto/mod.rs`: caso "terminada" antes del dictamen; la 14 es una precondicion ante el PR.
- Autorrevision 4D (13) — `ciclo/autorrevision.rs` (error `linea-4d-invalida`, l. 73 y 213): acepta detalle opcional entre parentesis y el error nombra el formato esperado, con una constante de formato en el catalogo i18n, no una segunda regex.
- Rondas locales y abiertos sin CI (15) — `hallazgos/ronda.rs` y `revision/guardar.rs`; `informes_de_ultima_ronda` ya filtra por `origen` (TASK-209c). Ronda local = maximo en origen local + 1. Los abiertos salen de `abiertos.json` y se pasan al prompt en `hallazgos/prompt.rs`. Sin formato nuevo.
- Tokens por fase (16; criterio 5) — `tarea/coste.rs` y `ciclo/operacion.rs`; flag de `finish` que los recibe y resumen F8-7 que los lee. `alta.rs:843` ya conoce los tres campos: el esquema no cambia.
- `new --tipo chore` (6), devolver al plan (2), avisos falsos de review (7) — `carril.rs:684` (lista cerrada de tipos); la orden de devolver sobre las transiciones de `ciclo/` (`liberar.rs` es el precedente); los avisos, en la heuristica de `review`.

## Orden de construccion (troceo propuesto)
1. Parte A (~45 min): stderr y ok de `finish` (5, 8), `auto` terminada (9), precondicion de autorrevision (14).
2. Parte B (~55 min): rondas locales y abiertos (15) y autorrevision 4D con su mensaje (13).
3. Parte C (~50 min): tokens por fase (16) y `chore` (6).
4. Parte D (~55 min): devolver al plan (2), rama heredada de las partes troceadas con la 0.23 (1) y falsos positivos de review (7).
5. Resultado: cada fila corregida o con motivo; las de doctor quedan en TASK-210.

## Alternativa descartada
- Un modulo `salida`/`consola` nuevo: diluvio; `Salida` y `con_aviso` ya son la costura.
- Formato nuevo para abiertos locales: duplica `abiertos.json`.

## Desacuerdos previstos
- Donde imprime `finish` su ok: stdout normal con codigo 0 (PowerShell solo pinta como error el stderr); se prueba por captura. Imprimir en la tty es fragil y dificil de probar.
- `chore`: lo que baste en `carril.rs:684`, sin politica nueva.

## Suposiciones no verificadas
- Que `terminar/mod.rs` y `desinstalar/mod.rs` son los unicos origenes de stderr con codigo 0 (mirar todos los usos de `con_aviso`, `alta.rs:607`, `confianza/mod.rs:405`).
- Que `finish` ya acepta tokens por fase (`ciclo/operacion.rs`).
- Que `abiertos.json` ya se escribe en modo local (`hallazgos/ronda.rs`).
- Que la 1 no la resuelve ya otra tarea (`tc2 start`, `git/rama.rs`).
- Solo se han leido firmas y las lineas citadas: los tiempos son estimaciones.
