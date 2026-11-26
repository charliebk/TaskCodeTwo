# MENORES pendientes — TASK-151

MENORES abiertos de la ronda 1 que no se corrigieron en la verificacion ligera (`taskctl verificar-menores`). Son backlog de la tarea: no abren otra ronda ni impiden `finish`.

| ID | Fichero | Motivo |
|---|---|---|
| MEN-2 | crates/tc2/src/estado/dueno.rs:83 | MEN-2 aceptado: el ciclo estado <-> plan es entre modulos del mismo crate y no tiene efecto; mover NOMBRE_HITO a estado toca plan/aprobar.rs, fuera del fichero citado. El lector cumple lo que promete el tipo (4D-03); su consumidor llegara cuando alguien lea approve-hito. |
