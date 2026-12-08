# Informe de revision — TASK-062b (ronda 3)

- Commit revisado: 6455120a0f07b1b8d773acfcba940d17b7a55c36
- Revisor: code-quality-reviewer (agente general-purpose, haiku, independiente)
- Veredicto: cambios-solicitados

Valoracion del revisor: cambios solicitados (IMP-3 resuelto; la correccion abre IMP-4).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-3 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 5, `## Resultado`) | implementacion |
| IMP-4 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 5, `git -C tareas ...`) | implementacion |

### IMP-3 (verificado)
En un repo de prueba con `tc2 init`, `git worktree list` muestra `tareas` en `[taskcodetwo/tareas]` (`montaje.rs`, 259-268). Tras `tc2 new "Prueba"`, editar `## Resultado` y ejecutar desde la raiz `git -C tareas commit -am Resultado; git -C tareas push origin HEAD`: `origin/taskcodetwo/tareas` pasa de `e5edb91` a `af8d37d` y `tc2 status` dice `sincronizado`; `finish` lee `refs/remotes/origin/<rama>`. La frase «Salvo el `## Resultado` del paso 5...» es cierta. TASK-184 recoge la orden que falta.

### IMP-4
El paso 4 manda entrar en `.taskcodetwo/worktrees/TASK-001` y el paso 5 da `git -C tareas ...` sin cambiar de carpeta: desde ahi `tareas/` no existe (`fatal: cannot change to 'tareas'`, exit 128; simulado con `git worktree add`, porque `tc2 start` exige origin https/ssh).

### Verificacion
`cargo test -p tc2 --test referencia` sobre 6455120a: 6/6 (ninguno detecta IMP-4: el test no valida ordenes `git`).

Notas: `commit -am` confirma todo cambio versionado de `tareas/`, no solo `tarea.md`; un commit manual salta el cerrojo de estado de tc2 (un push concurrente se rechaza sin perder nada). Ambas desaparecen con `tc2 resultado` (TASK-184).

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

(El diff de la ronda es prosa de las guias: sin codigo ni tests nuevos.)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estado/lectura.rs`, `estado/montaje.rs`, `git/estado.rs`, `estado/transaccion.rs`, y `TASK-184/tarea.md` en develop: para contrastar la guia (pedido en la peticion).

Corregido en 395a98a1: el paso 5 dice volver a la raiz del proyecto (no a la carpeta de la tarea) antes de `git -C tareas ...`. Las dos notas se aceptan: las resuelve TASK-184.
