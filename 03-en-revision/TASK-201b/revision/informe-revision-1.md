# Informe de revision — TASK-201b (ronda 1)

- Commit revisado: 521d452ca08d807c4edfb59b386a88babaec394b
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | tareas/03-en-revision/TASK-201b/tarea.md | implementacion |
| MEN-2 | MENOR | corregido | tareas/03-en-revision/TASK-201b/tarea.md | implementacion |
| MEN-3 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |
| MEN-4 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |

- MEN-1: el Resultado decia que los topes se fijaron antes de lanzar, pero el de `--plan` depende del split medido (se fijo la regla). Corregido en el Resultado.
- MEN-2: el ADR no «solo anade»: 62 + 2 lineas modificadas que conservan el texto original y le anaden la nota. Corregido en el Resultado.
- MEN-3: la cita `deshacer.rs:98-106` se queda una linea corta (`:107`). Aceptado.
- MEN-4: la nota no cita la linea de los `log --follow` (`criterio.rs:306-307`). Aceptado.
- No verificado (por diseno de la revision): tiempos de `--plan`, recuento de la traza y `--deshacer`; el codigo produce 2N+3 y la aritmetica cuadra.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Reproduccion

Clon propio, tc2 release `--locked`; bare `--no-hardlinks` de Topoplanet y copia: `rev-list --count develop` = 906 (punta `52416d24`); `--simular` con `DECLARADA`: 0, `tareas=1193 ... plan=9f3f592f...c74a`, el mismo plan. Topoplanet real (solo lectura, `GIT_OPTIONAL_LOCKS=0`): `develop` en `52416d24`, un worktree, un stash, sin ramas `actualizar/*` ni `taskcodetwo/tareas`, `status` limpio. Cada cita de la nota contrastada con el codigo; sumas de tramos, 2,4x y 2N+3 comprobadas.

## Lecturas fuera del contexto permitido

- `migrar/{aplicar,criterio,deshacer}.rs`, catalogo, `estado/lectura.rs`, `contrato.rs`, `tests/actualizar_proyecto.rs:631` y el Topoplanet real en solo lectura.
