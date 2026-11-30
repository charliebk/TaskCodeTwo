# Informe de revision — TASK-039 (ronda 2)

- Commit revisado: 20ef02c15ac5d742dc7cb37e908e2d0098ed878c
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/auto/mod.rs:214 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Sin hallazgos nuevos (ni CRITICO ni introducido por la correccion). IMP-1 de la ronda 1
(`minimo.unwrap_or(declarado)`, en la ronda 1 en mod.rs:566, ahora en mod.rs:214) queda verificado como
`corregido`. Un MENOR nuevo, anotado y que no abre ronda, va en la nota N-1.

Reproduccion (clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-039-r2-rust`, rama de la tarea, HEAD 598fe5fa):

- IMP-1 (verificado): `cargo test -p tc2 --locked --test auto`: 5 pasados con el codigo real. Con el mutante
  `minimo.unwrap_or(declarado)` -> `declarado` en `crates/tc2/src/auto/mod.rs:214`, falla
  `una_fix_que_toca_github_vuelve_a_plan` (`crates/tc2/tests/auto.rs:350`). Restaurado con `git checkout --`
  y `touch`. Los unitarios `auto::` no lo detectan (la cobertura es solo E2E).
- `cargo test -p tc2 --locked --lib auto::`: 4 pasados (incluye `tabla_tras_review`, que cubre MEN-1 y MEN-2 de la ronda 1; no mutado en esta ronda).
- `cargo fmt --all --check`: limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos.
- No compilado para `wasm32`: el crate es un CLI nativo y el diff no toca `#[wasm_bindgen]` ni dependencias.
- No se ha corrido la suite completa del workspace: el alcance pedido era el de las correcciones.

N-1 (MENOR, nota, no abre ronda): las dos ramas nuevas de `paso()` (`crates/tc2/src/auto/mod.rs:191-192`,
un fallo de `ficheros_de_rama` para con `entorno-no-responde`; y `:208-211`, un error de `carril::minimo`
distinto de `sin-ficheros` para con su motivo, p. ej. `ruta-invalida`) no tienen test E2E. Leidas, son
correctas: `carril::minimo` solo devuelve `sin-ficheros` o `ruta-invalida`, y `fallo()` mapea Error/Sinred/Agotada
a `entorno-no-responde`. Es el mismo hueco que MEN-3 de la ronda 1, ya declarado como sin test propio.

## Regla 4D

- Duplicacion: cumple. `tras_review` centraliza la tabla de `review` y `tope_efectivo` sustituye el calculo de tope duplicado en `auto/mod.rs` y `hallazgos/orden.rs`; no aparece copia nueva.
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: cumple. `tabla_tras_review` y el E2E comparan valores concretos (motivo, accion, ronda), no solo la ejecucion.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/carril.rs:358-423` (`efectivo` y `minimo`): para comprobar que los errores de `minimo` son solo `sin-ficheros` y `ruta-invalida` (IMP-1 y N-1).
- `crates/tc2/src/git/mod.rs:194` (`base_de_rama`) y `crates/tc2/src/git/diff.rs:25` (`ficheros_de_rama`): firmas para MEN-3 de la ronda 1 y N-1.
- `crates/tc2/tests/estado_bordes.rs:175` y `crates/tc2/src/git/estado.rs:322`: busqueda de `ruta-invalida`; son otro camino (estado), no cubren el stop nuevo de `paso()`.
- Limite JS-WASM: no aplica. El diff no cambia ninguna firma `#[wasm_bindgen]`, por lo que no se leyeron llamadores ni `.d.ts`.

## Veredicto propuesto

aprobada. Ningun hallazgo CRITICO ni IMPORTANTE abierto: IMP-1 queda verificado (el mutante pone el E2E en rojo),
la correccion no introduce fallos y la nota N-1 es MENOR. Segun el ciclo corto, MENOR se acepta.

## Estado de los hallazgos (ronda 2)

- IMP-1: corregido en e4dd026f (`una_fix_que_toca_github_vuelve_a_plan`); el mutante `minimo.unwrap_or(declarado)` -> `declarado` cae.
