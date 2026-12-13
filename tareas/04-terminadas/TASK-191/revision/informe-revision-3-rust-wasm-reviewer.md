# Informe de revision — TASK-191 (ronda 3)

- Commit revisado: 040ed26a039cd7a88bf8b4b4aba4e6b005b64ebb
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-3 | MENOR | corregido | crates/tc2/src/doctor/mod.rs:160 | implementacion |
| MEN-4 | MENOR | corregido | crates/tc2/src/identidad.rs:579 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**MEN-3 — comentario de `Resumen.plataforma` sin `api-otro-host`: CORREGIDO.** El comentario de
`crates/tc2/src/doctor/mod.rs:160-161` ahora lista `api-otro-host` entre los valores de
`plataforma=`, que es lo que `doctor` emite. Verificado por lectura del diff y del uso de la clave;
es solo documentacion, no cambia comportamiento. No se mutó ni se ejecutaron los tests de `doctor`
(fuera del comando acotado).

**MEN-4 — `consulta_de_deteccion` comparaba la clave por sufijo: CORREGIDO.**
`crates/tc2/src/identidad.rs:575-585` compara ahora `m.clave() == ...plataforma::API_OTRO_HOST.clave`
(igualdad exacta). El catalogo de `tablero` tiene `AVISO_PLATAFORMA_API_OTRO_HOST`, que el sufijo
habria clasificado mal; con la comparacion exacta ya no. Verificado por lectura (la clave del
diagnostico de `detectar` sale de `plataforma.rs` via `Mensaje::nuevo(&t::API_OTRO_HOST)`,
`crates/tc2/src/plataforma/deteccion.rs:108`). La mutacion de la ronda 2 (`consulta_de_deteccion`
forzada a `false`) no se repitio: requiere recompilar fuera del comando acotado.

**Sin hallazgos nuevos.** La correccion no abre ningun fallo: la variante `ApiOtroHost` se maneja
en `espejo.rs` con un brazo propio, y el resto de `match` sobre `Consulta` usan comodin o
`matches!`. El cambio de `espejo.rs` (diagnostico `ESPEJO_API_OTRO_HOST` y `causa=api-otro-host`)
queda cubierto por el test `espejo-api-otro-host` de `crates/tc2/tests/tablero.rs:789-804`, que
pasa en la ejecucion de esta ronda.

## Alcance

- Ficheros del diff de la ronda que casan con los patrones de Rust: `crates/tc2/src/doctor/mod.rs`,
  `crates/tc2/src/espejo.rs`, `crates/tc2/src/identidad.rs`, `crates/tc2/src/i18n/catalogo/tablero.rs`
  y `crates/tc2/tests/tablero.rs`. No hay cambios en `Cargo.toml`, `Cargo.lock` ni `build.rs`.
- Limite JS-WASM: no aplica. Ningun fichero del diff contiene `#[wasm_bindgen]`, el crate `tc2` es
  nativo y no cambia ninguna firma exportada ni tipo que cruce el limite. No se leyo llamador
  TypeScript ni `.d.ts`.
- Lint de la crate: `unsafe_code = "forbid"`, `unwrap_used`, `expect_used` y `panic` en `warn`
  (`Cargo.toml` raiz). El diff no añade `unwrap`, `expect` ni `panic!` en codigo de produccion.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-191-r3-rust\repo`, checkout de `040ed26a`
  (la peticion cita este commit; la punta de la rama es `3147ec4a`, y `git diff 040ed26a HEAD -- crates`
  esta vacio, asi que el codigo revisado es el mismo). `CARGO_TARGET_DIR` propio en la misma carpeta de pruebas.
- `cargo test -p tc2 --locked --test tablero --test identidad`: **20 pasados** en 2 suites (70,49 s), en verde.
- Toolchain fijada en `rust-toolchain.toml`: `1.100.0`.
- No ejecutados (fuera del comando acotado): `cargo fmt --check`, `cargo clippy`, build `wasm32`,
  la suite completa del workspace y los tests de `doctor`, `espejo` (fuera de tablero) e `i18n`.
- Clon borrado al terminar la revision.

## Revisado sin hallazgos

- `espejo.rs`: el brazo `ApiOtroHost` no cambia el flujo de error (`Rechazada`, `motivo=plataforma`),
  solo el diagnostico y el campo `causa`. El campo `causa` no colisiona con otro dato de la salida
  de `espejo`.
- `identidad.rs`: `Consulta::nombre()` devuelve `api-otro-host` para la variante nueva, consistente con
  el valor que documenta `doctor`.
- Catalogos `i18n`: los textos nuevos tienen `es` y `en`; el tablero los consume en
  `tablero.rs:850` (`api-otro-host`).
- Tests: el test de `board` (`tests/tablero.rs:459-478`) y el de `espejo` (`tests/tablero.rs:789-804`)
  distinguen el comportamiento correcto de un defecto plausible (token no enviado a otro host,
  mensaje que nombra `TC2_API_HOSTS`).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/plataforma/deteccion.rs:108` (solo grep): origen de la clave `API_OTRO_HOST` del
  diagnostico, para comprobar MEN-4.
- `crates/tc2/src/i18n/catalogo/plataforma.rs:279` (solo grep): definicion de `API_OTRO_HOST`.
- `crates/tc2/src/tablero.rs:846-853` (solo grep): consumo de `plataforma=api-otro-host` en el aviso.
- `crates/tc2/tests/doctor.rs`, `crates/tc2/tests/frescura.rs`, `crates/tc2/tests/auto.rs` (solo grep):
  confirmar que no hay test de `doctor`/`espejo` que asuma el valor antiguo de `plataforma=`.
- `crates/tc2/tests/fixtures/inyeccion/casos.json:313` (solo grep): invariante N2 de la auditoria externa,
  para confirmar que el caso que cubre la tarea es el que prueba `tests/tablero.rs`.
- `Cargo.toml` raiz (lineas 1-30) y `rust-toolchain.toml`: lints del workspace y toolchain fijada.

## Regla 4D

- Duplicacion: cumple (los textos `ESPEJO_API_OTRO_HOST` y `AVISO_PLATAFORMA_API_OTRO_HOST` son
  mensajes distintos por consumidor, no logica copiada).
- Desviacion: cumple (sin `#[wasm_bindgen]`, sin cambio de firma publica ni de tipo que cruce el limite).
- Diluvio: cumple (un brazo nuevo en `espejo` y una comparacion de clave; sin abstracciones nuevas).
- Disfraz: cumple por lectura (el test `espejo-api-otro-host` comprueba `causa=api-otro-host` y
  `TC2_API_HOSTS` en la salida). No mutado en esta ronda.
