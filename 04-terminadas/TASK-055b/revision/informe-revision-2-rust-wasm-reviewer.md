# Informe de revision — TASK-055b (ronda 2)

- Commit revisado: fc868e37744ab3f76821be501e1371206c35a4e8
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/inyeccion.rs:193 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/hallazgos/mod.rs:2428 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Reproduccion (clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-055b-r2`, HEAD e9a11f42; entre fc868e37 y HEAD no hay cambios en `crates/`, solo en `tareas/`):

- Verificacion base: `cargo test -p tc2 --lib -- hallazgos::` 31 pasan; `cargo test -p tc2 --test inyeccion` 4 pasan.
- IMP-1 (quitar `plano` de la linea de id en `## Regla 4D`, `mod.rs:2013`): la suite `hallazgos::` sigue en verde (31), pero `--test inyeccion` falla en INY-14 (`inyeccion.rs:193`, esperaba `- Disfraz: I1\|x`). Comprobado: el fallo original ya se detecta. Corregido.
- MEN-1 (cambiar `ids.join(", ")` por `ids.join(",")`, `mod.rs:2018`): `hallazgos::tests::el_informe_escribe_la_regla_4d` falla (`mod.rs:2428`, 30 pasan y 1 falla); `--test inyeccion` sigue en verde, como es esperable. Corregido.
- Ambas mutaciones se hicieron con `sed` sobre el clon y se restauraron con `git checkout`; el clon se ha borrado al terminar.
- Busqueda del fallo que abre la correccion: los cambios de produccion entre dbb64dad y HEAD son nulos (solo tocan bloques `#[cfg(test)]` de `mod.rs` y el test de `inyeccion.rs`). Los nuevos asserts (`regla_4d` fuera de `required`, `D3` en `el_informe_escribe_la_regla_4d`, `- Disfraz:` unico y escapado) pasan y no introducen ningun fallo en produccion. Sin hallazgos nuevos CRITICOS ni introducidos por la correccion.

Nota (fuera de la tabla, no abre ronda): el id hostil de INY-14 es `I1|x` (`crates/tc2/tests/fixtures/inyeccion/casos.json:161`), no el id con salto de linea, `@` y `<` que propuso la ronda 1. La aserción nueva cubre el escape del `|` y la mutacion de `plano` queda detectada; si se quiere red tambien para `@`, `<` y saltos de linea, el caso del catalogo deberia llevar esos caracteres. Se deja como MENOR a criterio de quien coordina.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

Candidatos 4D del diff de la ronda: ninguno. El test nuevo `D3` usa la misma funcion `abierto` que el resto de casos; no es una definicion nueva.

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/fixtures/inyeccion/casos.json` (linea 161): para saber el valor del id hostil de INY-14, que el test fija en `I1|x`.
- `crates/tc2/src/dato.rs` (funcion `plano`, linea 54): para interpretar el escape que fija la aserción de INY-14 y comprobar que la mutacion se detecta.
- `tareas/03-en-revision/TASK-055b/revision/informe-revision-1-rust-wasm-reviewer.md`: para recuperar los IDs y las mutaciones pedidas en la ronda 1 (ya estaban en la peticion, se consulto el informe completo).

## Veredicto

Veredicto propuesto: aprobada
