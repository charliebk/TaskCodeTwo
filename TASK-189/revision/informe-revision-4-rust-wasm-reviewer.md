# Informe de revision — TASK-189 (ronda 4)

- Commit revisado: 4e0dc5eff3c2f47160b6451327ba5768735372d6
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:289 | implementacion |
| R3-1 | CRITICO | corregido | crates/tc2/src/git/puerto.rs:718 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — corregido (verificado, no reabierto)

`tests/git_push.rs::guardar_y_push_corren_los_hooks_del_proyecto` pasa en el clon con la correccion.
Con la mutacion M1 de abajo (filtro por `sid` quitado) vuelve a fallar: `push sinred rama=feature/task-008-lfs intentos=3` (`tests/git_push.rs:259`). Es decir, el filtro por `sid` tambien es necesario para el caso de IMP-1.

### R3-1 — corregido (verificado)

Reproduccion con git del clon (git 2.56 del entorno, `GIT_TRACE2_EVENT` real del push):

- **Caso A** (pre-push sale 0 y hace `git commit` cuyo prepare-commit-msg sale 1). Test propio `r4_caso_a_git_anidado_falla_push_publicado`: con la correccion da `Ok` (push publicado). Con M1 tambien da `Ok`, porque ahora la rama `' '`/`'*'` con `s.exito()` va antes que `_ if hook.is_some()`: el reordenamiento por si solo salva el caso A. El filtro por `sid` no es lo que lo protege aqui.
- **Caso B** (el git anidado termina con 0 antes que el pre-push, que sale 1). Test propio `r4_caso_b_git_anidado_ok_pre_push_falla_hook_local`: con la correccion da `denegada motivo=hook-local intentos=1`. Con M1 da `sinred intentos=3` (`tests/git_push.rs:311`): es el caso que el filtro por `sid` si protege.

Traza real del caso A (volcado temporal en el clon, revertido): el `version` del git del push tiene `sid` sin `/`; todos sus hijos llevan el `sid` del padre mas `/`. En el hijo del pre-push, `pre-commit` es `child_id 0` (code 0) y `prepare-commit-msg` es `child_id 1` (code 1), ambos antes del `child_exit` del pre-push del push (`child_id 1`, code 0). Por eso M1 ve el `1` del nested primero.

**Respuesta a la pregunta: el primer evento es del git del push?** En la practica si, y es estructural, no un contrato:

- El fichero es nuevo por llamada (`create_dir`), y solo el proceso del push tiene `GIT_TRACE2_EVENT` antes de lanzar hijos (lo pone `cmd.env` en ese proceso; los hijos lo heredan despues).
- El git del push escribe su `version`/`start` antes de lanzar cualquier hijo: nadie mas escribe antes, asi que su linea es la primera del fichero. Verificado en la traza real.
- Lo que no esta garantizado por contrato: (a) que `binario` sea un git y no un contenedor que ejecute otro git antes del push (en ese caso el primer `sid` seria del contenedor y el filtro daria un falso `hook-local` si el contenedor tuviera un hijo `1` fallido); (b) que las escrituras concurrentes (hijos y el propio push escriben a la vez, p. ej. `pack-objects`) no partan lineas. Una linea partida se descarta (`filter_map`) y el resultado degrada a `None` (reintento, el sintoma de IMP-1), no a una falsa clasificacion; no he medido la atomicidad de `O_APPEND` entre procesos en Windows. Lo dejo como nota N-1, no como hallazgo, porque el caso (a) no se da con el `binario` que usa el proyecto y no existe un caso real que lo rompa.

## Alcance

- Ficheros del diff de la ronda (21337df6.. 4e0dc5ef, solo codigo y tests): `crates/tc2/src/git/puerto.rs` (`pre_push_fallido` y su test unitario), `crates/tc2/src/git/remoto.rs` (`intento_push`), `crates/tc2/tests/git_push.rs` (2 lineas). El ADR F1-8 solo tiene texto.
- Limite JS-WASM: no aplica. El diff no cambia firmas `#[wasm_bindgen]`, tipos exportados ni `Cargo.lock`. No se leyeron llamadores TypeScript.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-189-r4-rust`, en el commit `4e0dc5ef` (desacoplado), con `CARGO_TARGET_DIR` dentro del clon. Se borra al terminar.
- Los dos casos `r4_*` se anaden al `git_push.rs` del clon (no se commitean ni tocan el repo original).
- `cargo test -p tc2 --locked --test git_push`: 6 passed (los 4 de la rama mas los 2 casos R4). EXIT 0.
- `cargo test -p tc2 --locked --lib git::puerto`: 11 passed. EXIT 0.
- Mutacion M1 (en el clon, filtro por `sid` sustituido por `filter(|_| true)`, revertida con `git checkout`): `git_push` 4 passed, 2 failed: `guardar_y_push_corren_los_hooks_del_proyecto` (intentos=3) y `r4_caso_b` (intentos=3). `r4_caso_a` pasa (ver arriba).
- El test unitario `el_pre_push_fallido_se_lee_solo_del_git_del_push` (`puerto.rs:1000`) no se mutó por separado. Por lectura, con `traza(0, 1)` bajo M1 devolveria `None` en vez de `Some(1)`: discrimina el filtro.
- No ejecutado (fuera del encargo de esta ronda): suite completa del workspace, `cargo fmt --check`, `cargo clippy`, build `wasm32` (el diff no toca codigo de wasm).

## Revisado sin hallazgos

- `pre_push_fallido`: solo mira los eventos del `sid` raiz; `todos.first()?` y `as_str()?` devuelven `None` sin `unwrap` si la traza esta vacia o no trae `sid`.
- Reordenamiento de `intento_push`: el brazo de publicacion solo entra con `s.exito()`, y un push con codigo 0 no puede venir de un pre-push fallido. Un push publicado nunca sale como `hook-local`.
- El nuevo orden de los brazos `=` / `' '` / `'*'` no cambia ningun caso no publicado: los brazos siguientes siguen igual.

## Notas (no abren ronda, no van en la tabla)

- N-1 (MENOR): el filtro depende de que la primera linea valida de la traza sea la del git del push. Es lo que hace git en la practica, pero no es un contrato. Sugerencia: documentarlo en el comentario de `pre_push_fallido` y en el ADR (que ya dice "filtrado por su sid"), o exigir que el `sid` raiz no contenga `/`.
- N-2 (MENOR): el brazo de publicacion nuevo solo cambia el resultado si el parser devuelve `Some` en un push publicado, y eso solo pasa sin el filtro. Es defensa en profundidad correcta; no tiene mutacion propia en esta ronda.
- N-3: las notas N-1 a N-4 de la ronda 3 (red dentro del pre-push LFS, `GIT_TRACE2_EVENT` sustituido, `create_dir` y permisos) no cambian con esta correccion y no se reabren.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el caso B y el test de `guardar_y_push` discriminan M1; el caso A no discrimina el filtro, sino el reordenamiento, y se dice asi)

## Lecturas fuera del contexto permitido

- `tareas/task-workflow/revision.md` de la skill (`taskcode-plugin` 0.23.0): reglas de revision y plantilla del informe.
- `crates/tc2/src/git/` solo con `grep` (para localizar `binario` y `Command::new`): `estado.rs` y `prueba.rs` no se leyeron.
