# Informe de revision — TASK-054b (ronda 2)

- Commit revisado: 2f16bb9dbcfeffa5d43d4af00c9f6a2ea3ddefad
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/terminar.rs:295 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos nuevos. La correccion solo anade un test (34 lineas en `crates/tc2/tests/terminar.rs`) y no toca codigo de produccion, asi que no abre ningun fallo nuevo. MEN-1..3 de la ronda 1 quedan aceptados tal y como dice su informe; MEN-1 ahora tambien lo cubre el test nuevo (ver Reproduccion).

## Alcance

- Diff de la ronda (`55e47d61..HEAD`): solo `crates/tc2/tests/terminar.rs`, mas la carpeta de tareas. Desde `2f16bb9d` la rama solo cambia `tareas/` (peticion e informe de ronda 2).
- Ningun fichero `.rs` de produccion cambia en esta ronda. No hay `#[wasm_bindgen]` ni cambios de firma exportada: el limite JS-WASM no aplica.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-054b-r2` en la rama de la tarea (HEAD 4404fcfb, que solo anade docs de tarea sobre 2f16bb9d), `CARGO_TARGET_DIR` propio.
- `cargo fmt --check`: sin diferencias.
- `cargo test --locked -p tc2 --test terminar`: 6 de 6 en verde (incluido `finish_sin_pr_ni_merge_o_sin_origen_rechaza_sin_escribir`).
- Comprobado que el `replace` del test sobre `CONFIG_REVISOR` acierta (la cadena `  revisor_id: 99001\n` existe en `tests/comun/mod.rs:40`).
- Mutante IMP-1 (`es_ancestro` siempre verdadero en `crates/tc2/src/terminar/mod.rs:149`): el test nuevo se pone rojo en `terminar.rs:310` (sale `ok` donde se espera `rechazada`). Detectado. Restaurado.
- Mutante MEN-1 (motivo `"puertas-sin-origen"` cambiado a `"puertas-sin-origen-x"` en `crates/tc2/src/terminar/mod.rs:132`): el test nuevo se pone rojo en `terminar.rs:325`. Detectado. Restaurado. Era el mutante vivo de la ronda 1.
- No completada: `cargo test --locked --workspace`. Lanzada en segundo plano, a los ~33 min seguia sin terminar (dos procesos cargo activos y el binario de `terminar` corriendo), asi que se corto a mano. Por eso no hay linea base del workspace en esta ronda. El cambio solo toca `tests/terminar.rs`, pero el resultado completo queda sin verificar.

## Revisado sin hallazgos

- Correccion de IMP-1: el test ejerce el camino que llevaba a `terminada` sin merge (sin PR, rama no integrada) y comprueba `rechazada motivo=sin-pr`, sin merge, sin escritura de estado y con la rama de estado intacta. Las dos mutaciones anteriores lo confirman.
- Test de MEN-1: el caso sin plataforma sale `rechazada motivo=puertas-sin-origen` sin llamar a la plataforma (`Nada` haria `panic!` si se llamara), y el test lo fija.
- Ningun `unwrap`, `expect` ni `panic!` nuevo en codigo que no sea de test.

## Regla 4D

- Duplicacion: cumple. El test repite el patron de `finish(...)` de los tests vecinos, sin copiar logica de produccion.
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: cumple. El test no descarta el resultado: ambos mutantes lo ponen en rojo.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/terminar/mod.rs` (lineas 120-165, para ubicar `es_ancestro`, el corte de `sin-pr` y el de `puertas-sin-origen`): para saber donde mutar y que motivo devuelve cada rama.
- `crates/tc2/tests/comun/mod.rs` (linea 40 `CONFIG_REVISOR`, y `subir_a_develop`): para comprobar que el `replace` del test acierta y que el helper publica en el remoto.
- `git diff` de `tests/terminar.rs` y de `tareas/` entre `55e47d61`, `2f16bb9d` y `HEAD`: para acotar el diff de la ronda.

Veredicto propuesto: aprobada. IMP-1 queda corregido y verificado por mutacion; MEN-1..3 siguen aceptados. Falta la suite completa del workspace, que no llego a terminar: lo verificado es el binario `terminar`, el formateo y las dos mutaciones.
