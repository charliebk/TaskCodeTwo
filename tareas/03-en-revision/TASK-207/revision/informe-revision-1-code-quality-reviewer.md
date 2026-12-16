# Informe de revision — TASK-207 (ronda 1)

- Commit revisado: 89230d36a11699cd265df1b176dfa4c6dcb0a67a
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | IMPORTANTE | corregido | crates/tc2/tests/lote.rs | implementacion |
| H2 | MENOR | aceptado | crates/tc2/src/lote/mod.rs | especificacion |
| H3 | MENOR | aceptado | docs/adr/F1-16-lotes-desatendidos.md | especificacion |
| H4 | MENOR | aceptado | crates/tc2/src/lote/mod.rs | implementacion |
| H5 | MENOR | aceptado | crates/tc2/src/lote/mod.rs | plan |

- H1: los brazos `verificacion-sin-origen` y `verificacion-sin-leer` de `Lote::integrar` no tenian test (mutacion `None => "ok"` sobrevivia). Corregido en 5b8c1749: `sin_origen_o_sin_leer_la_verificacion_para_sin_integrar` (config GitLab y doble en `Sinred`): para sin integrar ni apartar. Mutado: `None => "ok"` y `_ => {}` en rojo.
- H2: «o ausente» del criterio C1 se resolvio en D1 como esperar, sin tope si el check no se publica nunca. Aceptado: decision del plan; el E2E de TASK-091b mostro que `verificacion` si se publica en PR contra `lote/*`.
- H3: el ADR F1-16 no lista `verificacion-sin-origen`, `verificacion-sin-leer` ni la espera `verificacion-pendiente`. Aceptado: el ADR es un registro de decision; los motivos estan en el catalogo y la skill `auto`.
- H4: con GitHub y sin `revisor_id`, el mensaje habla de origen ausente aunque Actions no dependa del revisor. Aceptado: falla cerrado y `auto` para antes con `sin-revisor`.
- H5: en GitLab todo lote para en `verificacion-sin-origen`. Aceptado: decision D2; el mensaje nombra `plataforma.proveedor`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: H1 (brazos sin test), corregido

## Reproduccion

Clon propio: `--test lote verificacion` 2 passed; `--lib estado_de_check` 1 passed; mutacion `None => "ok"` sobrevive (H1).

## Lecturas fuera del contexto permitido

- `lote/mod.rs`, `paso.rs`, `revision/mod.rs`, `puertas.rs`, `gitlab.rs`, `i18n/catalogo/lote.rs`, el ADR F1-16 y `tarea.md`.
