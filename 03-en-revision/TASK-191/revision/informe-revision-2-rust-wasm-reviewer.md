# Informe de revision — TASK-191 (ronda 2)

- Commit revisado: ee77ebc5776563e452bd4d48d819e88f5c3226cc
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-2 | MENOR | corregido | crates/tc2/src/identidad.rs:558 | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/doctor/mod.rs:160 | implementacion |
| MEN-4 | MENOR | corregido | crates/tc2/src/identidad.rs:579 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

MEN-1 (aceptado en la ronda 1) no se reverifica en esta ronda, como indica la peticion.

### MEN-2 — `conectar_produccion` traga el motivo del rechazo: CORREGIDO

Verificado. Con la API en otro host y sin `TC2_API_HOSTS`, `board --json` devuelve
`plataforma=api-otro-host`, el aviso nombra `TC2_API_HOSTS` y el token no sale hacia el otro host
(`crates/tc2/tests/tablero.rs:459-478`, pasa). Mutacion: `consulta_de_deteccion` forzada a
devolver siempre `NoConfigurada` pone en rojo `board_con_la_plataforma_de_produccion`
(`tests/tablero.rs:473`), asi que el test si cubre la correccion. Restaurado.

### MEN-3 — la documentacion de `Resumen.plataforma` no lista el valor nuevo

`crates/tc2/src/doctor/mod.rs:160` dice que `plataforma=` vale `ok`, `no-configurada`,
`sin-credenciales`, `sin-red` o `error`. La correccion añade `api-otro-host`, y `doctor` lo emite
de verdad: `doctor/plataforma.rs` (`comprobar`, rama `Err(consulta)`) usa `consulta.nombre()` de
lo que devuelve `conectar_produccion`, y `sin_plataforma(n)` deja `motivo=api-otro-host` en las
lineas `no-comprobado`. No es un fallo funcional (antes salia `no-configurada` para el mismo caso
y tampoco daba la pista de `TC2_API_HOSTS`), pero el comentario queda desactualizado. Los tests de
`doctor` no se ejecutaron (fuera del comando acotado), asi que la salida de `doctor` no esta
verificada empiricamente; solo leida.

### MEN-4 — `consulta_de_deteccion` compara la clave del diagnostico por sufijo

`crates/tc2/src/identidad.rs:579`: `m.clave().ends_with("API_OTRO_HOST")`. Hoy no produce un error:
`detectar` solo emite diagnosticos del catalogo de `plataforma`, y ahi `API_OTRO_HOST` es la unica
clave que termina asi. Pero el catalogo de `tablero` tiene `AVISO_PLATAFORMA_API_OTRO_HOST`
(`crates/tc2/src/i18n/catalogo/tablero.rs:52`), que tambien termina en `API_OTRO_HOST`: si algun
dia un rechazo de `detectar` llevara ese mensaje, se clasificaria como `ApiOtroHost` sin serlo.
No reproducido (no es alcanzable hoy). Recomendacion: comparar contra la clave exacta del
catalogo en vez de por sufijo.

## Nota (fuera de la tabla, no abre ronda)

- `crates/tc2/src/espejo.rs:83`: `ApiOtroHost` cae en el mismo diagnostico que `NoConfigurada`
  (`ESPEJO_SIN_PLATAFORMA`), sin nombrar `TC2_API_HOSTS`. Es el comportamiento de antes (el caso ya
  salia como `NoConfigurada`), no es una regresion; solo queda sin la pista que tiene `board`.
  Verificado por lectura; no hay test de `espejo` en la suite acotada.

## Regla 4D

- Duplicacion: cumple (la rama `ApiOtroHost` de `espejo` agrupa con `NoConfigurada`; no hay copia de logica).
- Desviacion: cumple (no cambia firma `#[wasm_bindgen]` ni tipo que cruce el limite; crate nativo).
- Diluvio: cumple (una variante nueva y una funcion pequena de clasificacion).
- Disfraz: cumple (el test de `board` se pone en rojo con la mutacion de `consulta_de_deteccion`).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/doctor/plataforma.rs` (lineas 240-310): para trazar el uso de `conectar` en `doctor` (MEN-3).
- `crates/tc2/src/doctor/mod.rs` (lineas 155-165 y 355-385): valor documentado de `plataforma=` (MEN-3).
- `crates/tc2/src/plataforma/deteccion.rs` (lineas 40-130): de donde sale el diagnostico `API_OTRO_HOST` (MEN-4).
- `crates/tc2/src/i18n/mod.rs` (lineas 130-150): `Mensaje::clave()` (MEN-4).
- `crates/tc2/src/contrato.rs` (`renombrado`): confirma que el diagnostico se conserva al renombrar.
- Solo con grep, sin leer: `crates/tc2/tests/doctor.rs` y `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md`.

## Alcance

- Ficheros del diff de esta ronda que casan con los patrones: `crates/tc2/src/espejo.rs`,
  `crates/tc2/src/identidad.rs`, `crates/tc2/src/tablero.rs`, `crates/tc2/src/i18n/catalogo/tablero.rs`
  y `crates/tc2/tests/tablero.rs`. No hay cambios en `Cargo.toml` ni `Cargo.lock`.
- Limite JS-WASM: no aplica. No hay `#[wasm_bindgen]` en el diff y el crate es nativo. Ninguna firma exportada cambia.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-191-r2-rust\repo`, rama
  `fix/task-191-plataforma-api-solo-hacia-el-host-de-ori`, `CARGO_TARGET_DIR` propio en la misma carpeta
  de pruebas. El HEAD del clon es `d3a46b16`, pero los commits posteriores a `ee77ebc5` solo tocan
  `tareas/`; `git diff d794be4..HEAD -- crates` da los mismos 5 ficheros.
- `cargo test -p tc2 --locked --test tablero --test identidad`: 19 pasados (identidad 8, tablero 11), en verde.
- Mutacion sobre `identidad.rs` (`consulta_de_deteccion` → `is_some_and(|_m| false)`): `board_con_la_plataforma_de_produccion`
  en rojo (`tests/tablero.rs:473`). Restaurado con `git checkout`.
- Sin ejecutar (fuera del comando acordado): `cargo fmt --check`, `cargo clippy`, build `wasm32`,
  los tests de `doctor`, `espejo` y `estimacion`, y la suite entera.
- Comprobacion estatica: no hay `match` exhaustivo sobre `Consulta` fuera de sus usos con comodin
  (`espejo.rs`, `board_de`, `doctor` con `matches!`), asi que la variante nueva no deja ramas sin cubrir.

## Revisado sin hallazgos

- Cobertura de `Consulta` tras añadir `ApiOtroHost`: sin ramas incompletas.
- Orden en `conectar_produccion` (destino antes que credenciales) y mapeo del resto de rechazos (`NoConfigurada`): sin cambio.
- Propagacion del diagnostico al renombrar (`destino_de_url` → `renombrado`): se conserva; lo confirma el test de `board`.
- Token no enviado a otro host cuando la API no esta declarada: cubierto por `tests/tablero.rs`.
