# Informe de revision — TASK-167 (ronda 2)

- Commit revisado: 3a12d7f9525023def463c176da9e5623d4341190 (HEAD 681418f solo anade la peticion y los informes de la ronda 2; el codigo es el mismo)
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos. El MEN-1 de la ronda 1 queda corregido: `destinos` ya no deja el ` [following]` de GNU wget tras la URL y reconoce la cabecera en mayusculas, y el test `destinos_deja_solo_la_url` lo cubre. No se abre ningun hallazgo nuevo: la correccion no introduce ningun fallo en el diff de esta ronda.

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Propuesta de veredicto: `aprobada` (sin hallazgos abiertos en la parte Rust; el MEN-1 esta corregido y verificado). Queda para quien orquesta escribirlo con `taskctl veredicto TASK-167 aprobada`.

## Reproduccion

- Clon en `%LOCALAPPDATA%/pruebas-claude/TaskCodeTwo/task-167-r2-rust` (rama `fix/task-167-regla-4d-scripts-workflows-y-xtask`, borrado al terminar), `CARGO_TARGET_DIR` propio dentro del clon. Solo nativo: el diff no toca wasm32.
- Suite: `cargo test -p xtask --locked` en verde, 41 tests pasados (linea base de esta ronda). El test `instaladores::destinos_deja_solo_la_url` pasa.
- Lint y formato: `cargo clippy -p xtask --all-targets --locked -- -D warnings` sin avisos ni errores; `cargo fmt --check -p xtask` sin diferencias.
- Mutacion: en el clon se cambio la linea 51 de `instalar/install.sh` (`destinos`) para que no corte tras la URL (`\(.*\)` en lugar de `\([^ ]*\).*`). El test `destinos_deja_solo_la_url` se puso rojo: `left: Ok("...v1.0\n...v1.0 [following]")`, `right: Ok("...v1.0\n...v1.0")`. Se restauro el fichero (`git checkout`) y el arbol quedo limpio.
- No se mutó el ignorar-mayusculas (`[Ll][Oo]...`); el propio test ya lleva `LOCATION:` en mayusculas y una mutacion a solo `[Ll]ocation` lo dejaria fuera, por lo que la cobertura de esa parte se deduce del test y no se ha medido aparte.
- Lectura del diff: `redirecciones_https` sigue usando `destinos` con `grep -qv '^https://'`; con la salida nueva el Location relativo sigue fallando y el vacio no pasa. `tr -d '\r'` sigue tras el corte, asi que una cabecera con `\r` antes de un espacio se trata bien.

## Regla 4D

- Duplicacion: cumple (la correccion no define funciones nuevas; el test nuevo reutiliza `funcion_sh` y `bash()`)
- Desviacion: cumple (sin cambios de firma publica)
- Diluvio: cumple (un test nuevo y una linea corregida; sin capas nuevas)
- Disfraz: cumple (el test nuevo se pone rojo al quitar la proteccion; ver Reproduccion)

## Lecturas fuera del contexto permitido

ninguna (leidos solo `instalar/install.sh` y `xtask/src/instaladores.rs`, que son mi parte del diff; la peticion de la ronda 2)
