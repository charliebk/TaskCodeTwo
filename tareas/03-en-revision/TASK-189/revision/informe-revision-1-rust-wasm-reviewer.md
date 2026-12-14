# Informe de revision — TASK-189 (ronda 1)

- Commit revisado: a097daa1042717122c6d09909cad0ba302b8a61b
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:294 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/git/puerto.rs:430 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — un pre-push que falla se informa como `sinred` y se reejecuta 3 veces

Con hooks activos en `push`, un pre-push del proyecto que sale con codigo != 0 (lint, tests, LFS) no deja linea porcelana ni coincide con ningun patron de `clasificar_fallo_remoto`; cae en el `else` final (`FalloRemoto::SinRed`), que `publicar` trata como transitorio: reintenta con `ESPERAS_PUSH` (1 s y 2 s) y ejecuta el hook en cada intento, y termina con `resultado=sinred` ("sin red") en vez de un rechazo del hook con su mensaje.

Reproduccion (clon propio, test temporal anadido a `tests/git_push.rs` y revertido): hook `pre-push` con `echo x >> testigo; echo 'lint: fallo de estilo' >&2; exit 1`; `guardar` y luego `git::push(&g, &wt, &[1ms, 1ms])`. Salida medida: `RESULTADO=Sinred hook_corridas=3 linea=push sinred rama=feature/task-008-lfs intentos=3`. Con las esperas de produccion son 3 ejecuciones del hook y 3 s de espera, y el diagnostico dice "sin red". Un pre-commit que falla no tiene el problema (`exigir` corta en el primer intento). Propuesta: clasificar como denegacion no reintentable (p. ej. `motivo=hook-rechaza`) cuando el push falla con hooks activos sin marcas de transporte, o no reintentar si el fallo es del hook.

### MEN-1 — el guardia restaura `antes` pero ningun test lo cubre (anidamiento)

`Drop` restaura el valor previo (`antes`), correcto para guardias anidados y para un panico entre `replace` y `drop` (el `drop` corre en el desenrollado). Pero la mutacion `self.git.hooks.set(false)` en el `Drop` (en lugar de `antes`) deja en verde `cargo test -p tc2 --locked --lib git::puerto` (10 ok) y `--test git_push` (4 ok): ningun test anida dos guardias. Hoy no hay anidamiento en produccion (`guardar`, `guardar_todo` y los dos usos de remoto.rs no se llaman entre si bajo el guardia: comprobado por busqueda), asi que es latente. Propuesta: una asercion de anidamiento en `los_hooks_de_la_persona_solo_en_commit_y_push`.

## Alcance

Ficheros del diff que casan con los patrones: crates/tc2/src/git/guardar.rs, puerto.rs, remoto.rs y crates/tc2/tests/git_push.rs. Sin `#[wasm_bindgen]`, sin Cargo.lock ni cambios de limite JS-WASM.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-189-rev-rust`, rama de la tarea, `CARGO_TARGET_DIR` dentro del clon.
- `cargo test -p tc2 --locked --lib git::puerto`: 10 ok.
- `cargo test -p tc2 --locked --test git_push --test seguridad`: git_push 4 ok (incluye `guardar_y_push_corren_los_hooks_del_proyecto`); seguridad 6 ok.
- Mutacion propia: `Drop` con `set(false)`: sigue verde (MEN-1). Revertida con `git checkout`.
- Caminos con token del agente: `entorno_push` solo se usa en `lote/mod.rs:859` y `revision/mod.rs:152`, ambos con `g.derivado(..)`, que fija `de_agente=true`, de modo que el guardia deja `hooks=false`. `con_entorno` en produccion solo aparece en el propio `derivado` (los demas usos son de tests). `lib.rs` construye siempre `Git::nuevo()` (sin token). `entorno_git` solo lo llama `entorno_push`. No hay camino de produccion con token que llegue a guardar/push con hooks.
- `guardar` lanza solo RevParse, Status, Add y Commit (tambien en el merge abierto: `commit -q -m`, sin merge --continue ni rebase); `commit-tree` es otro `Subcomando` y no se ve afectado. El push de `actualizar_rama` cubre solo `publicar`; el `Merge` previo sigue sin hooks.
- `reference-transaction`, `post-commit`, `prepare-commit-msg`, `commit-msg` y `pre-merge-commit` (merge abierto) se ejecutan en `commit` al quitar `core.hooksPath`: es consecuencia inherente de la decision de la persona (su git haria lo mismo), aceptable; stdin va a nulo (`output()`) y `GIT_TERMINAL_PROMPT=0`, sin bloqueo interactivo.
- Reentrada: `Cell<bool>` con `replace`/restauracion de `antes` es correcta anidada; panico entre set y drop restaura por `Drop`; `Cell` hace a `Git` `!Sync` pero ya lo era por `RefCell`, sin cambio de contrato.

## Regla 4D

- Duplicacion: cumple (el guardia es nuevo; `Git::comando` ya decidia el `-c`, sin equivalente previo)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el test de integracion falla si se quita el guardia, segun la autorrevision, y el unitario cubre commit/push/derivado)

## Revisado sin hallazgos

Los tres usos del guardia (guardar, guardar_todo, push_paso, publicar de actualizar_rama), el filtro `matches!(sub, Commit | Push)` y el test de integracion, que prueba que crear el worktree no ejecuta hooks.

## Lecturas fuera del contexto permitido

- crates/tc2/src/lib.rs, lote/mod.rs, revision/mod.rs, plataforma/entorno_git.rs, ciclo/mod.rs (solo busquedas por simbolo): para comprobar quien construye el `Git` y con que entorno.
