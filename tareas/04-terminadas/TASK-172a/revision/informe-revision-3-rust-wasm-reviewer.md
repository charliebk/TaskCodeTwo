# Informe de revision — TASK-172a (ronda 3)

- Commit revisado: e61decf6120a06cd97e5bb411ed8518fc877e170
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-4 | IMPORTANTE | corregido | crates/tc2/src/git/guardar.rs:117 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**IMP-4 — corregido (verificado).** `secrets` sale de `DIRECTORIOS_SECRETO` y pasa a
`DIRECTORIOS_SECRETO_RAIZ`, que solo casa con el primer componente de la ruta (la raiz del repo).
Reproduccion: `src/secrets/mod.rs` ya no es secreto (la asercion de `patrones_de_secreto` en
`guardar.rs:463` pasa), y `secrets/db.txt` en la raiz sigue siendo secreto. Mutante M1 (volver a
poner `secrets` en `DIRECTORIOS_SECRETO`, en cualquier nivel) pone `patrones_de_secreto` en rojo en
`guardar.rs:463`: el falso positivo vuelve. Mutante M2 (anular la rama de raiz en `es_secreto`)
pone `patrones_de_secreto` en rojo: `secrets/` en la raiz deja de bloquear.

## Regla 4D

- Duplicacion: cumple (`casa` sigue siendo la unica logica de patrones de secreto).
- Desviacion: cumple (`DIRECTORIOS_SECRETO_RAIZ` solo se reexporta desde `git/mod.rs`).
- Diluvio: cumple.
- Disfraz: cumple (M1 y M2 dejan `patrones_de_secreto` en rojo; no es un test que descarte resultados).

## Lecturas fuera del contexto permitido

ninguna

## Alcance

Ficheros del diff de la ronda (`49b987ac..HEAD`, codigo en `crates/`): `crates/tc2/src/git/guardar.rs` y
`crates/tc2/src/git/mod.rs`. Sin `#[wasm_bindgen]`, sin `unsafe`, sin cambios en `Cargo.toml` ni
`Cargo.lock`: no hay limite JS-WASM que revisar.

Llamador de `es_secreto`: unico, `guardar_todo_paso` (`guardar.rs:168`). Recibe las rutas de
`git status --porcelain -z` ejecutado desde `--show-toplevel`, es decir, relativas a la raiz del
repo. Por eso comprobar solo el primer componente es correcto.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-172a-r3`, rama
  `feature/task-172-f3-14-parar-una-tarea-guardando-todos-su`, con `CARGO_TARGET_DIR` dentro del clon.
  El HEAD de la rama es `fc74c4a8` (solo añade la peticion de revision); el codigo en `crates/` es el
  de `e61decf6` y `32bf36c7`.
- `cargo test --locked -p tc2 --lib -- git::guardar`: 3 passed, 0 failed
  (`el_origen_cuenta_solo_en_los_renombrados`, `rutas_relativas_a_la_raiz`, `patrones_de_secreto`).
- Mutante M1 (`secrets` de vuelta en `DIRECTORIOS_SECRETO`): `patrones_de_secreto` rojo en `guardar.rs:463`.
- Mutante M2 (sin la rama `DIRECTORIOS_SECRETO_RAIZ` en `es_secreto`): `patrones_de_secreto` rojo.
- Ambos mutantes revertidos con `git checkout`; el clon quedo limpio antes de borrarlo.
- No ejecutado (fuera del alcance acotado de esta ronda): `cargo fmt --check`, `cargo clippy`, suite completa.
- Clon borrado al terminar.

## Revisado sin hallazgos

- Regla de raiz: `partes` excluye el nombre del fichero, asi que un `secrets` suelto en la raiz no
  casa como carpeta (correcto); las mayusculas se normalizan con `to_lowercase`.
- Renombrados: el origen tambien pasa por `es_secreto`, con ruta relativa a la raiz.
- No aparece ningun fallo nuevo que la correccion abra.

## Notas fuera de la tabla (no abren ronda)

- IMP-5 (aceptado por el orquestador en el informe de la ronda 2): esta fuera del diff de esta ronda y
  no se ha verificado en el codigo. Observacion: el informe de la ronda 2 dice a la vez que «el trabajo
  no esta publicado» y que el `tarea.md` publicado ya contiene el SHA de la pausa. Conviene que la
  aceptacion lo diga de forma coherente. El contrato (`contrato.rs`, `Rechazada` = la operacion no
  procede) no encaja del todo con una pausa que si escribio fila: es una decision del orquestador, no un
  defecto de este diff.
- `denegada` sigue sin test propio (ya anotado en la ronda 2).
