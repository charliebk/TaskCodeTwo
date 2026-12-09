# MENORES pendientes — TASK-090c

MENORES abiertos de la ronda 1 que no se corrigieron en la verificacion ligera (`taskctl verificar-menores`). Son backlog de la tarea: no abren otra ronda ni impiden `finish`.

| ID | Fichero | Motivo |
|---|---|---|
| MEN-1 | crates/tc2/src/lote/mod.rs:1004 | no se corrigio en la verificacion ligera |

Nota (2026-12-09): MEN-1 esta corregido en 67708ab4 con un test en `crates/tc2/tests/lote.rs` (merge parcial: `fin` sigue esperando; el mutante M6 muere). La guarda de `lote/mod.rs:1004` no necesitaba cambio, y el comando solo compara el fichero de la columna. No queda backlog.
