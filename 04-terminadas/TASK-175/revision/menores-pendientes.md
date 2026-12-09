# MENORES pendientes — TASK-175

MENORES abiertos de la ronda 1 que no se corrigieron en la verificacion ligera (`taskctl verificar-menores`). Son backlog de la tarea: no abren otra ronda ni impiden `finish`.

| ID | Fichero | Motivo |
|---|---|---|
| MEN-2 | crates/tc2/tests/terminar.rs:962 | no se corrigio en la verificacion ligera |

Nota de quien orquesta: MEN-2 (rust) esta corregido en fb98ff9f, pero en `crates/tc2/src/lib.rs` (fila MEN-2b del informe), no en `tests/terminar.rs`: los tests que pasan por `ejecutar` viven en `lib.rs`. `verificar-menores` solo mira el fichero de la fila, por eso lo deja aqui.
