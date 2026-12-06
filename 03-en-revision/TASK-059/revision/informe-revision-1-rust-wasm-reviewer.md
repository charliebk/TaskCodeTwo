# Informe de revision — TASK-059 (ronda 1)

- Commit revisado: fb55fbb4a5f8f23aa1c55db22134b9ca1f854198
- Revisor: rust-wasm-reviewer (agente independiente)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/presupuesto.rs | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/tarea/coste.rs | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/carril.rs | implementacion |

### IMP-1 — `SIN_FUENTE` muerto y el presupuesto trata la ausencia como 0

- Donde: `crates/tc2/src/metricas/presupuesto.rs` (`unwrap_or(0)` y `SIN_FUENTE`)
- Que pasa: el plan pide `sin-fuente` y que el presupuesto no trate la ausencia como 0. `SIN_FUENTE` no tiene usos productivos; `dictamen(None, Some(tope))` da `Dentro { gasto: 0 }`.
- Reproduccion: `rg SIN_FUENTE crates/tc2` solo halla definicion/reexport; borrar la constante deja los tests de presupuesto en verde.
- Origen: implementacion

### IMP-2 — APIs de presupuesto y operaciones Git sin cableado al producto

- Donde: `anotar_operaciones_git` y `dictamen`
- Que pasa: el desglose a 5 fases y el tope en config existen, pero esas APIs solo se llaman desde tests. No hay rechazo/aviso al exceder el tope en el ciclo, ni escritura de `operaciones_git` desde operaciones reales.
- Reproduccion: `rg "anotar_operaciones_git\(" crates/tc2` y `rg "\bdictamen\(" crates/tc2/src` — solo definicion + tests.
- Origen: implementacion

### MEN-1 — Merge de `presupuesto_tokens` duplicado

- Donde: `carril.rs` endurecer y `union`
- Que pasa: el mismo `match` de tope mas estricto esta copiado.
- Origen: implementacion

## Regla 4D

- Duplicacion: MEN-1
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1, IMP-2

## Lecturas fuera del contexto permitido

- `crates/tc2/src/hallazgos/mod.rs` — homonimo `Dictamen`
- `crates/tc2/src/lote/mod.rs` — uso de `tokens_total`
- `crates/tc2/src/auto/mod.rs` — sin cableado de `dictamen`
