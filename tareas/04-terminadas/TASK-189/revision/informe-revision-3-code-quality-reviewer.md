# Informe de revision — TASK-189 (ronda 3)

- Commit revisado: 21337df63a9e673ac601070704af838dfbf8f312
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:286 (intento_push) | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/tests/git_push.rs (bloque actualizar_rama) | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/i18n/catalogo/git.rs:113 | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/git/puerto.rs (pre_push_fallido) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Verificacion sobre HEAD f4971c22 (entre 21337df6 y f4971c22 no cambia `crates` ni `docs`). Clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-189-r3-cal`, `CARGO_TARGET_DIR` dentro; borrado al terminar. Solo se ejecuto `cargo test -p tc2 --locked --test git_push`, mas una prueba de git en una carpeta de experimento (tambien borrada). El repo original no se toco.

### IMP-1 — corregido

Con el codigo de la rama: `git_push` 4 de 4 en verde. Mutante: se quita la rama `_ if hook.is_some()` de `intento_push`. Resultado: `guardar_y_push_corren_los_hooks_del_proyecto` en rojo, `push sinred rama=feature/task-008-lfs intentos=3` (esperado `Denegada`). El test detecta la rama.

### IMP-2 — corregido

Mutante: se quita `let _hooks = git.hooks_de_la_persona();` del bloque de `actualizar` (remoto.rs:535). Resultado: en rojo, `actualizar-rama ok base=origin/develop ... publicada=si`, con `left: ""` y `right: "pre-push\n"`. El guardia sigue cubierto.

### MEN-3 — aceptado

Texto `QUE_HACER_HOOK_LOCAL` con "paro" sin tilde; el catalogo entero va sin tildes, como se acordo en la ronda 2.

### IMP-3 — abierto (nuevo, introducido por la correccion)

`pre_push_fallido` toma el primer `child_exit` con el `child_id` del hook `pre-push`, sin filtrar por proceso. `GIT_TRACE2_EVENT` lo heredan los git anidados que lanza el hook, y `child_id` empieza en 0 en cada proceso. Si un git anidado lanza un hijo con el mismo `child_id` y sale con codigo 0 antes que el hook, el fallo del pre-push se pierde.

Reproduccion en git 2.56 (carpeta de experimento): el pre-push hace `git -c alias.zz='!true' zz` y despues `exit 1`. La traza tiene, en este orden: `child_start` del hook con `child_id:1` y `hook_name:"pre-push"`; `child_start`/`child_exit` del alias con `child_id:1`, `code:0`; y despues el `child_exit` del hook con `child_id:1`, `code:1`. `pre_push_fallido` devuelve `None` al encontrar primero el del alias.

En la aplicacion: se cambio el hook de `guardar_y_push_corren_los_hooks_del_proyecto` en el clon para que llame a `git -c alias.zz='!true' zz` antes de `exit 1`. Resultado: en rojo, `push sinred rama=feature/task-008-lfs intentos=3` (esperado `Denegada`). Es el mismo sintoma de la ronda 1: el push se reintenta y el hook corre otra vez.

Caso real: un pre-push que llame a git anidado con hijos (por ejemplo, `git lfs` con un credential helper). La adenda de F1-8 dice "Se sabe por la traza trace2 de git (...el `child_exit` del hook `pre-push`)" sin esta salvedad.

Correccion sugerida: buscar el `child_exit` que cuadre con el `sid` del evento `child_start` del hook (el `sid` del hijo es el del padre con sufijo), o filtrar por el `sid` del proceso de push. Ademas, un caso con git anidado en `tests/git_push.rs`.

Nota fuera de la tabla (no es hallazgo de esta ronda, no reproducido): si la carpeta de `temp_dir` no se puede crear, `push_con_traza` devuelve `None` y el pre-push fallido vuelve a reintentarse. Es el caso que el doc comment ya declara; la adenda de F1-8 no lo menciona.

## Regla 4D

- Duplicacion: cumple. `con_hooks` se elimina; la traza vive en un unico helper (`push_con_traza`).
- Desviacion: cumple. El diff solo toca la correccion de la ronda 2 y su adenda.
- Diluvio: cumple. Un helper de traza y una funcion de lectura de eventos.
- Disfraz: IMP-3. La adenda de F1-8 presenta la deteccion por traza como fiable, y el test no cubre el git anidado.

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-189/revision/informe-revision-2-code-quality-reviewer.md`: para los IDs y estados de la ronda 2 (IMP-1, IMP-2, MEN-3).
- Busquedas `grep` en `docs/` y en `crates/` del clon: para localizar el texto de la adenda y las referencias a `MOTIVO_HOOK_LOCAL` y `QUE_HACER_HOOK_LOCAL`. Solo se leyeron las lineas citadas.
