# Informe de revision — TASK-189 (ronda 3)

- Commit revisado: 21337df63a9e673ac601070704af838dfbf8f312
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:294 | implementacion |
| R3-1 | CRITICO | corregido | crates/tc2/src/git/puerto.rs:715 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — corregido (verificado)

El caso de la ronda 2 (pre-push que imprime `fatal:` y sale con error) da ahora
`denegada motivo=hook-local intentos=1`. Verificado con
`tests/git_push.rs::guardar_y_push_corren_los_hooks_del_proyecto` (pasa en el clon) y
con la mutacion de abajo: sin la deteccion por traza, ese test da `push sinred ... intentos=3`.
La correccion funciona para el caso pedido, pero su mecanismo abre R3-1.

### R3-1 — la traza trace2 se lee sin filtrar por proceso: un resultado falso en cualquiera de los dos sentidos

`pre_push_fallido` toma el **primer** `child_exit` cuyo `child_id` coincide con el id del
hook `pre-push`, sin mirar el `sid`. Git escribe en el mismo fichero de traza los eventos
de los procesos git que el hook lanza (el entorno `GIT_TRACE2_EVENT` se hereda), y sus
`child_id` empiezan en 0 en cada proceso. Si un proceso anidado tiene un hijo con el mismo
id (el 1 del hook del proyecto) y ese hijo termina antes que el hook, el parser toma su codigo.

Reproducido con git 2.56 (CLI, mismos eventos y mismo criterio que `pre_push_fallido`):

- Caso A (el push se publica, el parser da fallo): el pre-push del proyecto sale `0` y dentro
  ejecuta `git commit` con un `prepare-commit-msg` que sale `1`. En la traza, el primer
  `child_exit` con `child_id":1` es el anidado (`code":1`, sid con `/`); el del hook llega
  despues (`code":0`). El push termina bien: `HEAD:refs/heads/master d44080b..2dd2828`
  (bandera ` `). Con el codigo actual, `intento_push` evalua primero
  `_ if hook.is_some()` y devuelve `Fallo(..., hook-local)`: el comando dice `denegada`
  de un push que ya llego al remoto. Es el caso "el comando hace lo contrario de lo que dice".
- Caso B (el hook falla, el parser no lo ve): al reves, si el anidado con `child_id 1` termina
  con `0` antes que el hook que sale `1`, `pre_push_fallido` devuelve `None`, cae en la
  clasificacion vieja y reintenta: el hook corre 3 veces (el sintoma de IMP-1 de la ronda 2).

Lo que hace falta para el caso A es que un proceso git lanzado por el hook tenga, durante
su ejecucion, un hijo con id 1 que falle (algo que hacen los hooks que llaman a git, como
el pre-push de Git LFS). No lo he reproducido con LFS real; lo he hecho con un script propio.

Correccion sugerida: filtrar el `child_exit` por el mismo `sid` del `child_start` del hook
(el proceso de primer nivel tiene el `sid` sin `/`), no solo por `child_id`. Y poner la rama
de publicacion (`' '`/`'*'` con `s.exito()`) antes de la rama `hook.is_some()`, para que un
push publicado nunca se reporte como fallo.

Caso de test que la ronda 4 deberia anadir: un pre-push que sale `0` y lanza un `git` anidado
con un hijo que falla; el push debe dar `publicado` o `al dia`, no `hook-local`.

## Alcance

Ficheros del diff de la ronda (21337df6 contra f03968b3, lo que casa con los patrones):
`crates/tc2/src/git/puerto.rs`, `crates/tc2/src/git/remoto.rs`, `crates/tc2/tests/git_push.rs`
y el ADR `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` (solo texto, no codigo).
La rama tiene un commit mas (f4971c22) que solo toca `tareas/` (peticion y tarea), fuera del revisado.

Limite JS-WASM: sin cambios de `#[wasm_bindgen]`, ni de tipos exportados, ni de `Cargo.lock`
en el diff. El llamador TypeScript y el `.d.ts` no aplican a esta ronda y no se han leido.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-189-r3-rust` (rama de la tarea,
  `CARGO_TARGET_DIR` dentro del clon). Se borra al terminar.
- `cargo test -p tc2 --locked --test git_push --test git_casos_limite`: `git_push` 4 ok
  (incluye `guardar_y_push_corren_los_hooks_del_proyecto`), `git_casos_limite` 7 ok. EXIT 0.
- `cargo test -p tc2 --locked --lib git::puerto`: 10 ok. EXIT 0.
- Mutacion (en el clon, revertida con `git checkout`): `pre_push_fallido` devuelve siempre
  `None`. Resultado: `guardar_y_push_corren_los_hooks_del_proyecto` FALLA en
  `tests/git_push.rs:258` con `push sinred rama=feature/task-008-lfs intentos=3`. El test
  detecta la ausencia de la traza. No detecta R3-1: el test no tiene un hook que llame a git.
- Experimentos de trace2 con git CLI 2.56 (en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\trace-exp`, se borra):
  - Hook que escribe `fatal:` y sale 1: `child_start` con `hook_name":"pre-push"`, `child_exit` `code":1`.
    Clasificado como hook-local (el caso de IMP-1).
  - Hook OK y push sin hook: ningun `child_exit` de pre-push con codigo distinto de 0.
  - URL inaccesible (`http://127.0.0.1:9/x.git`) y remoto que cierra antes de correr el hook
    (`remote.origin.receivepack=false`): el hook no llega a correr, no hay `child_start` de
    pre-push, `pre_push_fallido` da `None`. No es hook-local: correcto.
  - Hook que falla por una descarga de red suya (un `git ls-remote` que falla dentro del hook):
    `child_exit` del hook `code":1`, hook-local. Es el diseno del ADR (cualquier pre-push
    fallido es hook-local), pero el diagnostico dice "hook" aunque la causa sea la red. Nota N-1.
  - `GIT_TRACE2_EVENT` del entorno y `trace2.eventTarget` de la config: con la variable en
    el entorno, el destino de la config no se escribe (la variable gana). El push con
    `GIT_TRACE2_EVENT` de la persona la reemplaza para ese push.
- Caso A de R3-1 (sid anidado, push publicado): reproducido, ver arriba.
- No ejecutado (fuera del encargo): `cargo fmt --check`, `cargo clippy`, suite completa del
  workspace y build `wasm32` (el diff no toca codigo de wasm).

## Notas (no abren ronda, no van en la tabla)

- N-1: un fallo de red dentro del pre-push (por ejemplo, la subida de LFS) da `hook-local`, por
  diseno del ADR. El mensaje sugiere un problema del hook local cuando la causa es la red.
  Conviene decirlo en el texto de `QUE_HACER` o en el ADR.
- N-2: `GIT_TRACE2_EVENT` del entorno de la persona queda sustituido durante ese push: su
  traza no se escribe para ese comando. No es perdida de datos.
- N-3: `create_dir` falla si la carpeta ya existe, y entonces no hay traza y se cae a la
  clasificacion anterior sin aviso. En un `/tmp` compartido, otro usuario podria forzarlo
  (degradacion, no escalado). Y en Unix la carpeta y `traza.json` se crean con el umask por
  defecto (traza con argumentos y rutas legibles por otros usuarios). Escritorio de un solo usuario: menor.
- N-4: no he vuelto a revisar MEN-1 de la ronda 2 ni el resto de la rama, segun el encargo.

## Revisado sin hallazgos

- `create_dir` y `remove_dir_all`: no siguen enlaces del nombre de la carpeta (`create_dir`
  falla si la ruta existe, incluido un enlace; `remove_dir_all` no sigue enlaces internos).
- Carpeta de traza borrada en todas las salidas: `remove_dir_all` va antes de `s?`.
- Hook desactivado (`de_agente` o sin guardia): no se crea carpeta ni se anade `GIT_TRACE2_EVENT`.
- `pre_push_fallido` ignora lineas que no son JSON valido (`filter_map`), sin `unwrap`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (la mutacion de la deteccion por traza hace fallar el test de hook-local)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/mod.rs` (solo la funcion `lanzado`, lineas 83-89): para confirmar que
  `lanzado` no cambia el error del `push_con_traza`. Motivo: `intento_push` depende de su resultado.
- `git show` de `puerto.rs` y `remoto.rs` del branch, leidos con `sed`/`grep` por las lineas
  citadas (dentro de los ficheros permitidos; no son lecturas nuevas).
- No se han leido `tareas/03-en-revision/TASK-189/tarea.md` ni `planificacion/` (estan en el contexto permitido y no hizo falta para estos hallazgos).
