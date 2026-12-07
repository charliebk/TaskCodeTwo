## Riesgos, de mayor a menor dano

- **Secretos o basura publicados en origin.** Lo dispara meter todo el worktree en el commit de trabajo (`add -A`, untracked o ignorados: `.env`, claves, `target/`). El secreto queda en el historial remoto y no se borra sin reescribir; la capa git prohibe el force (`git/puerto.rs:654`). Mitigacion: commitear solo lo seguido y lo untracked no ignorado, nunca ignorados; fallar cerrado si una ruta casa con patrones de secreto o pasa de un tamano maximo.
- **Trabajo perdido sin que se vea al reanudar en otra maquina.** La fila de pausa llega a la rama de estado mientras el push de la rama de la tarea falla (sin red, rechazado o denegado): dos escrituras no atomicas. La otra persona ve «pausada», reanuda desde origin sin el commit de trabajo y sigue encima. Mitigacion: la fila guarda el SHA del commit de trabajo y `reanudar` falla cerrado si origin/la rama no lo contiene.
- **Commit de un estado roto.** Merge abierto de `actualizar-rama`, rebase o cherry-pick a medias, o HEAD suelto: marcas de conflicto en un commit publicado o un commit sin rama. Mitigacion: fallar cerrado, nunca `stash` ni abortar por cuenta propia. `guardar` ya rechaza marcas (`git/guardar.rs:45-71`) y `rama_de_tarea` el HEAD suelto (`git/remoto.rs:406`).
- **Ramas divergidas sin salida.** B reanuda y empuja mientras el commit de trabajo de A sigue local sin red: el push de A es non-fast-forward (`publicar` → Rechazada, `remoto.rs:359`), sin force, y el trabajo queda varado. Mitigacion: `reanudar` por otra persona exige que no queden pausas pendientes de la anterior; el rechazo se informa como dato perdible, no como aviso.
- **Anotacion de pendientes rota.** Meter nota, fase o coste en `pausa|TASK|id|login|instante` (`ciclo/operacion.rs:217-237`): una nota con `|` o salto de linea, o una anotacion nueva leida por un binario viejo, hace que `desde_anotacion` devuelva `None` y la pendiente no se re-ejecuta. Mitigacion: validar la nota como `motivo_valido`, versionar el formato y que una pendiente ilegible falle ruidosa.
- **Coste contado dos veces.** Repetir la pausa tras un corte o re-ejecutar la pendiente infla el coste y contamina la estimacion (`estimacion/real.rs`). Mitigacion: registro idempotente por sesion o instante; una pausa repetida sobre worktree limpio no vuelve a registrar.
- **Commits de trabajo en develop.** GitLab mergea con `squash: false` (`plataforma/gitlab.rs:604`): commits WIP que no compilan acaban en develop; pausar tras pedir revision deja la revision sobre otro SHA. Mitigacion: mensaje de commit de trabajo reconocible; pausar en revision invalida o avisa del SHA revisado (dominio).

## Puntos sin retorno

- El push a origin del commit de trabajo: sin force lo que contenga se queda en el remoto.
- Re-ejecutar una pendiente de pausa con `decidido_por: agente`: la fila publicada solo se compensa con otra.

## Descartado a proposito

- CRLF/autocrlf entre maquinas (molesto, sin perdida).
- Rutas largas de Windows (fallan igual que cualquier `guardar` hoy).
- Dos `tc2 pausa` a la vez en el mismo worktree (lo frena el index.lock).

## Desacuerdos previstos

- Con arquitectura, sobre «todos los cambios del worktree»: choca con RF-23 / ADR F1-4 D2a (`guardar` nunca hace `add -A`, `git/guardar.rs:1-2`). La pausa no puede saltarse esa regla: enumerar rutas o fallar cerrado.
- Orden: commit → push → fila de pausa con el SHA → progreso. Una fila sin push verificado engana al siguiente, aunque el criterio 3 tolere publicar despues.
- Con testing: las pendientes de estado (`estado/pendientes.rs`) no cubren el push de la rama de la tarea; hace falta un mecanismo propio y comprobado.

## Suposiciones no verificadas

- Que el progreso saque `pausada` del estado publicado (`progreso/calculo.rs:91`, `c.en_pausa()`): sin red la status line no la mostraria pausada.
- Que `reanudar` sin red sobre una pausa pendiente devuelva `sin-cambios`.
- Que los hooks locales (pre-commit, commit-msg de Git-Flow 0.16) se ejecuten y puedan rechazar el commit (no hay `--no-verify` en la capa git).
- Que el freno de fin de turno capture ficheros a medias si cargo escribe en el worktree durante la pausa.
- Que `registrar-coste` sea idempotente.

Rutas revisadas: `crates/tc2/src/git/{guardar,remoto}.rs`, `crates/tc2/src/ciclo/{mod,operacion}.rs`, `crates/tc2/src/progreso/fichero.rs`, `crates/tc2/src/roadmap/mod.rs`, greps en `estado/pendientes.rs` y `plataforma/gitlab.rs`.
