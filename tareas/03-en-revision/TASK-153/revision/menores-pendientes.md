# MENORES pendientes — TASK-153

MENORES abiertos de la ronda 1 que no se corrigieron en la verificacion ligera (`taskctl verificar-menores`). Son backlog de la tarea: no abren otra ronda ni impiden `finish`.

| ID | Fichero | Motivo |
|---|---|---|
| MEN-2 | crates/tc2/src/plataforma/github.rs:669 | MEN-2 (eq_ignore_ascii_case de merge-pr en github y gitlab) pasa a la ola 7 de plataforma (TASK-157), que toca los dos adaptadores juntos; MEN-4 (SHA de 40 en xtask) pasa a la ola 11 (TASK-161), que lleva utilidades comunes a distribucion para xtask. |
| MEN-4 | xtask/src/workflows.rs:415 | MEN-2 (eq_ignore_ascii_case de merge-pr en github y gitlab) pasa a la ola 7 de plataforma (TASK-157), que toca los dos adaptadores juntos; MEN-4 (SHA de 40 en xtask) pasa a la ola 11 (TASK-161), que lleva utilidades comunes a distribucion para xtask. |
