# Informe de revision — TASK-187d (ronda 1)

- Commit revisado: 0d47a97858f5bac0942f928ed1919d62e4e7a44f
- Revisor: code-quality-reviewer (agente independiente, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:73 y crates/tc2/src/migrar.rs (doc de orden_plan) | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/migrar/aplicar.rs:253-270 y ADR F1-12 (nota de 187d) | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### Puerta y reproduccion

- Clon temporal en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-187d-r1-cq` con `CARGO_TARGET_DIR` propio; borrado al terminar, sin nada sin subir.
- `cargo fmt --check -p tc2` limpio. Clippy no ejecutado.
- `cargo test -p tc2 --lib migrar`: 29 ok; `--test actualizar_proyecto`: 21 ok; `--test desinstalar`: 24 ok.
- Mutantes (cada uno por separado, `cargo test -p tc2 --lib migrar::aplicar`), todos muertos:
  - quitar la comparacion de HEAD con `m.sha` (C1): rojo `head_movido_aborta_sin_switch`;
  - montaje sin exito como exito (C2): rojo `montaje_que_no_es_exito_es_fallo`;
  - quitar el paso `worktree` (C3): rojos `worktree_bloqueado_para_sin_forzar` y `switch_y_montaje_con_el_cerrojo_tomado`;
  - quitar el paso `rama-previa` (C3): rojos `montaje_que_no_es_exito_es_fallo` y `switch_y_montaje_con_el_cerrojo_tomado`.
  - No probado: `montar_bajo` tomando su propio cerrojo (lo cubriria `switch_y_montaje_con_el_cerrojo_tomado` con `agotada` tras 60 s).
- Caso borde construido: otra rama con el mismo SHA que la previa, cambiada justo antes de `ejecutar`: termina en `otra`, porque el marcador registra la rama actual dentro de `ejecutar`. No es fallo; test temporal descartado con el clon.

### MEN-1 (MENOR, implementacion)

El `///` de `ejecutar` tiene una linea de 131 caracteres ("La cache de `git subtree` se borra..." pegada a la anterior); lo mismo, mas leve, en el doc de `orden_plan` en `migrar.rs`. `rustfmt` no lo toca; solo legibilidad: reajustar saltos.

### MEN-2 (MENOR, plan)

La vuelta atras busca el worktree de la rama de estado en la lista de worktrees, no solo en `<principal>/tareas`: deliberado y coherente con "se deduce del repo". `m.estado.is_some()` solo prueba que `fijar` creo la rama, no que el worktree sea el del montaje; la suposicion es correcta porque la rama es nueva y el plan lo dice. Falta un test de que, si `fijar` falla antes de montar, el paso `worktree` no hace dano; lo cubre indirectamente `fallo_en_fijar_vuelve_atras` (parte c), en verde. Se anota como decision. El camino `head-movido` solo tiene test unitario (no el codigo 3 por el CLI); `Resultado::codigo` ya lo da: riesgo minimo, no se abre.

Sin CRITICO ni IMPORTANTE.

## Regla 4D

- Duplicacion: cumple (`quitar_en` es otro contrato que `quitar_worktree` y lo comparten desinstalar y aplicar; `bajo_cerrojo` factoriza `paso` y `montar_bajo`).
- Desviacion: cumple (el cambio en `i18n/guarda.rs` sigue a mover `externo` a `git::quitar_en`).
- Diluvio: cumple
- Disfraz: cumple (cada test nuevo se pone rojo con su mutante).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/**` (aplicar.rs, montaje.rs, worktree.rs, migrar.rs, catalogo `actualizar.rs`): el encargo pedia mutantes sobre el codigo de la tarea.
- `crates/tc2/tests/actualizar_proyecto.rs`: para comprobar el test de integracion.
- `crates/tc2/src/git/mod.rs` (`rama_actual`): comportamiento con HEAD desacoplado.
- `revision.md` de la skill: lo remite la skill.
