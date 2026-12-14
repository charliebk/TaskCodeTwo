# Informe de revision — TASK-192 (ronda 2)

- Commit revisado: c153e78cd7e1a34cbc6da1912d5d26d5ab204c58
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/puerto.rs:858-883 (test `los_hooks_se_buscan_bajo_un_fichero`) | implementacion |

Ningun hallazgo nuevo en esta ronda. MEN-1 y MEN-2 de la ronda 1 tambien quedan
corregidos (los comprueba quien coordina; se verifican aqui en lo que tocan
crates/docs). Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Reproduccion de IMP-1 (corregido):

- Con el codigo de la rama (`ruta_sin_hooks` devuelve `/dev/null` solo fuera de Windows) y
  `cargo test -p tc2 --locked --lib git::puerto` en Windows: `9 passed`, incluido
  `los_hooks_se_buscan_bajo_un_fichero`.
- Fuera de Windows (analisis, no ejecutado aqui): `/dev/null` es un dispositivo de caracteres.
  `Path::exists()` (stat) da `true` y `Path::is_dir()` da `false`, asi que
  `padre.exists() && !padre.is_dir()` pasa. La igualdad final con `ruta_sin_hooks()`
  (`/dev/null`) tambien se cumple. El `is_file()` de la ronda 1 fallaba porque exige
  fichero regular; la nueva condicion no lo exige. Se confirma en CI, no aqui.
- Mutacion en el clon (Windows): `if !cfg!(windows)` -> `if true` en `ruta_sin_hooks`, es
  decir, Windows vuelve a `/dev/null`. Resultado: el test queda en rojo con
  `/dev/null/pre-commit: el padre no existe o es una carpeta` (`8 passed; 1 failed`).
  Revertida; el clon quedo limpio.

Notas (no son hallazgos; no abren ronda):

- La asercion nueva, con `/dev/null` en Windows, solo queda en rojo porque
  `C:\dev\null` no existe o es una carpeta. Si alguien creara `C:\dev\null` como
  fichero regular, la prueba pasaria en verde con el valor antiguo. Git no buscaria
  hooks bajo un fichero, asi que no hay riesgo de ejecucion; es solo una debilidad del
  test como detector, en un escenario que no se da por defecto.
- La doc de `sin_hooks` y el parrafo de la adenda F1-8 llaman "fichero" a `/dev/null`
  fuera de Windows (`que allí es un fichero`). Es impreciso (no es fichero regular), pero
  viene de antes de esta ronda y no cambia el comportamiento; el criterio real es
  "existe y no es carpeta".

## Alcance

- Ficheros del diff `6998ef1b..HEAD` en `crates` y `docs`: `crates/tc2/src/git/puerto.rs`
  (doc de `sin_hooks` y test `los_hooks_se_buscan_bajo_un_fichero`),
  `crates/tc2/tests/git_binario.rs` (solo comentarios, verificado con `git diff` filtrado por
  lineas que no son `///`), `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` (adenda).
- Limite JS-WASM: no aplica. No hay cambios en firmas `#[wasm_bindgen]` ni en tipos que
  crucen el limite; por tanto no hubo que leer el llamador TypeScript ni el `.d.ts`.
- Nota: el HEAD de la rama (`f1e59e90`) es posterior a `c153e78c` solo en `tareas/`; en
  `crates` y `docs` ambos son identicos.

## Reproduccion

- Clon propio: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-192-r2-rust`, con
  `CARGO_TARGET_DIR` en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-192-r2-target`.
  Ambas carpetas se borran al terminar. El repo original no se toco (sin escrituras; el
  unico fichero nuevo es este informe).
- `cargo test -p tc2 --locked --lib git::puerto`: `9 passed` (Windows). El diff de la ronda solo
  cambia comentarios, la adenda y la aserción del test.
- Mutacion descrita arriba: `8 passed; 1 failed` (Windows).
- No ejecutado, por restriccion de la peticion: `cargo fmt --check`, `cargo clippy`,
  suite completa del workspace, build `wasm32`, y el test en Linux o macOS. Ninguna
  afirmacion de esta ronda depende de ellos.

## Revisado sin hallazgos

- El nuevo predicado `exists() && !is_dir()` acepta el valor nuevo (ruta del ejecutable,
  un fichero) y rechaza `/dev/null` en Windows, sin falsos positivos en el caso normal.
- `ruta_sin_hooks()` y `sin_hooks()` no cambian de comportamiento en esta ronda; solo
  cambian comentarios.
- `git_binario.rs` no tiene cambios de codigo; el test `un_hook_en_la_raiz_de_la_unidad_no_corre_con_guardar`
  queda documentado como control de no regresion (MEN-2 corregido).

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (MEN-2 de la ronda 1 corregido: la doc del test de integracion y la adenda lo declaran control, no prueba del arreglo)

## Lecturas fuera del contexto permitido

ninguna
