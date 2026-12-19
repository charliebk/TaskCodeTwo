# Informe de revisión — TASK-187b (ronda 2)

- Commit revisado: af3100ee2f79e1f30872d79192156fc1b2174f67
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar.rs:402 | implementacion |

Sin hallazgos nuevos. Ningún CRÍTICO nuevo y ninguna rotura introducida por el diff de esta ronda.

Origen, uno por hallazgo: `implementacion` si el código no hace lo que el plan pedía; `plan` si el
plan era ambiguo o equivocado y el código lo siguió; `especificacion` si el fallo está en el
enunciado o en los criterios de aceptación de la tarea.

## Verificación de la ronda 1

Entorno: clon propio en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-187b-r2-calidad`, rama
`feature/task-187-transaccion-vuelta-atras-y-reanudacion-d` en `af9ac302` (HEAD = `af3100ee` más el
commit de la petición, que solo toca `tareas/`; el código de `crates/` es el de `af3100ee`).

Puerta de esta ronda, ejecutada por mí sobre el clon:

- `cargo test -p tc2 --test actualizar_proyecto`: 14 tests, 14 ok, 0 fallos.
- `cargo test -p tc2 --lib -- migrar`: 20 tests, 20 ok, 0 fallos.

Verificación por hallazgo, con mutación en el clon (cada mutante, restaurado tras probarlo):

- IMP-1 (pathspec `"--", "tareas"` en `sueltos_en_tareas`): corregido. Quitar el pathspec ahora
  pone en rojo `plan_distinto_y_plan_valido_sin_escribir`. El caso nuevo (`.gitignore` con `*.log`,
  `fuera.log` y `target/x.log` ignorados fuera de `tareas/`, `--plan` con el hash recién simulado)
  sale `sin-aplicar` (3), como pide el informe de la ronda 1.
- MEN-1 (rama `ya_migrado` sin test y hash en mayúsculas): corregido. El unitario
  `plan_ya_migrado_no_mira_el_hash` mata la mutación que cambia la rama a `rechazada`. Quitar el
  `to_ascii_lowercase` de `--plan` pone en rojo `plan_distinto_y_plan_valido_sin_escribir`.
- MEN-2 (`--untracked-files=all` sin test): corregido. Con `--untracked-files=normal`, la
  precondición `carpeta-nueva` de `precondiciones_bloquean_y_se_nombran` falla.
- MEN-3 (`--plan` fuera de repo con `error git=rev-parse`): corregido. Sin el chequeo de
  `localizar_principal` en `orden`, `plan_distinto_y_plan_valido_sin_escribir` falla. Con el
  chequeo, `--plan` y `--simular` fuera de repo dan `rechazada motivo=no-es-repo` (3).

Búsqueda de lo que la corrección podría abrir (diff de `505cdc01..HEAD` en `crates`):

- El `localizar_principal` añadido a `orden` corre antes de `planificar`, que vuelve a llamarlo.
  Es una llamada extra a `git worktree list` por cada `--plan`. No cambia el resultado ni rompe
  nada; se anota solo como nota.
- El `map_err` con `renombrado(NOMBRE)` deja el mismo texto de error que `--simular`, porque ambos
  pasan por el mismo `localizar_principal`.
- El caso de hash en mayúsculas y el de `carpeta-nueva` no alteran la salida de los casos previos.
- No se encuentra ningún caso que el diff de la ronda 2 haga fallar.

## Notas fuera de la tabla (no abren ronda)

- La llamada a `localizar_principal` se repite (una en `orden`, otra en `planificar`). Es coste
  de un proceso git por `--plan`; podría evitarse pasando el principal ya calculado.
- El test `forma_del_hash` lleva el comentario `MEN-2 de la ronda 1`, pero en el informe del
  revisor de code-quality el MEN-2 es el de `--untracked-files`. La etiqueta corresponde al MEN-2
  del informe de rust-wasm (`es_hash`). No afecta al código; conviene aclarar el comentario.

## Regla 4D

- Duplicacion: cumple (la comprobación de repo en `orden` reutiliza `localizar_principal`; no hay bloque copiado)
- Desviacion: cumple (el diff se queda en las correcciones de la ronda 1)
- Diluvio: cumple (un chequeo y tests; sin capas nuevas)
- Disfraz: cumple (las aserciones nuevas comparan la salida exacta o el código de salida; la de `es_hash` prueba longitud y hexadecimal)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/rama.rs` y `crates/tc2/src/git/estado.rs`: para ver qué devuelve `localizar_principal` y `es_worktree_enlazado` ante un fallo (la petición cita `migrar.rs` y el test, pero el chequeo nuevo depende de estas dos funciones).
- `tareas/03-en-revision/TASK-187b/revision/informe-revision-1-rust-wasm-reviewer.md`: para comprobar la etiqueta MEN-2 del comentario de `forma_del_hash`.
