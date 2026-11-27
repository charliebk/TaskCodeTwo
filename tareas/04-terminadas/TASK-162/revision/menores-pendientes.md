# MENORES pendientes — TASK-162

MENORES abiertos de la ronda 1 que no se corrigieron en la verificacion ligera (`taskctl verificar-menores`). Son backlog de la tarea: no abren otra ronda ni impiden `finish`.

| ID | Fichero | Motivo |
|---|---|---|
| MEN-1 | crates/tc2/src/tablero.rs:239 | MEN-1 aceptado: las tres lineas (tablero.rs:239, seleccion/tabla.rs:265, plan/operacion.rs:228) ya no tenian test antes del diff; sus tests se anotan para la ola 16 (tests que no prueban, TASK-166). |
