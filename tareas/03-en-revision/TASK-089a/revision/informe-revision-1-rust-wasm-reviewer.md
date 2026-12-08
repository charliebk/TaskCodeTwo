# Informe de revision — TASK-089a (ronda 1)

- Commit revisado: 90e203543eadf440dea4e4008106765ab2627391
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, independiente)
- Veredicto: cambios-solicitados

Valoracion del revisor: aprobada (sin CRITICO ni IMPORTANTE; 3 MENOR, huecos de test, no defectos del codigo).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/metricas/fila.rs (`con_hallazgos`, rama 0.16 y condicion `Formato2` de escapados) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/metricas/hallazgos.rs (`unicos_20`: `min` de `primera_ronda`) | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/metricas/acierto.rs (`Eleccion::de_rol`, `eleccion` formato 1) | implementacion |

- MEN-1: ningun test pasaba una tarea 0.16 por `con_hallazgos`; sobrevivian M1 (escapados tambien en la 0.16) y M2 (sin `desglose_016` en la fila).
- MEN-2: ningun test pasaba la ronda 2 antes que la 1; sobrevivian M9 (sin `min`) y M3 (`>=` por `>`, mismo comportamiento que el `resumir_20` previo: el ultimo gana).
- MEN-3: sobreviven M4 (dedup del agente singular de revision), M5 (filtro de `modelo_sugerido` vacio), M6 (`h.clase.or(u.clase)` pisado por la ultima ronda) y el filtro de `agente_revisor` vacio.

### Reproduccion
Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-089a-r1`, HEAD df445055, `CARGO_TARGET_DIR` propio. fmt y clippy limpios; `cargo test -p tc2 --lib --locked -- metricas:: tarea::coste`: 44/44; lib completa 652 + 2 ignorados. Mutantes propios M1-M6, M8, M9 en verde (M8, sin `fase == "revision"`, es equivalente con datos reales). Confirmado que `seleccion/mod.rs:590` pone el `M0x` primero en `reglas` y que `seleccion/mod.rs:420` forma el literal `dominio-sin-revisora:puertas-seguridad`. Carpeta borrada.

Revisado sin hallazgos: dedup compartida (`unicos_*`) sin cambio de comportamiento; columna `Clase`; sin `unwrap` ni indexado peligroso fuera de tests; `escapados` segun el plan y la decision 12 (IMPORTANTE o CRITICO, solo puertas: decidido en el plan); `Cuerpo::costes()` sobre la cabecera de 11 columnas.

## Regla 4D

- Duplicacion: cumple (los 12 candidatos son falsos positivos: homonimos como `Eleccion` frente a `hallazgos::ronda::Eleccion`, helpers de test, y structs de campos publicos sin relacion semantica como `HallazgoUnico` frente a `Objetivo`; la dedup de `resumir_*` se extrajo a `unicos_*`)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (con las lagunas de MEN-1 a MEN-3)

## Lecturas fuera del contexto permitido

- `seleccion/mod.rs` (lineas 420 y 590), para contrastar el estrato y el literal del aviso.

Corregido en 9f366e4d: MEN-1, test de una tarea 0.16 por `con_hallazgos` (desglose presente, escapados `None`); MEN-2, el desglose 2.0 da lo mismo con los informes al reves. M1, M2 y M9 pasan a rojo. MEN-3 aceptado: filtros defensivos de valores vacios y una dedup del agente que no cambian ninguna cifra de los datos reales (155 tareas con `modelo_sugerido` y `agente_revisor` rellenos, ninguna 2.0 con `roles`); se cubren cuando 089b los use.
