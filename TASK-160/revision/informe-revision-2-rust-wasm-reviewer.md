# Informe de revision — TASK-160 (ronda 2)

- Commit revisado: ccafeb2c06a806286035c7ca0f62a8f73580ee56
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/tablero.rs:37 | implementacion |

Sin hallazgos nuevos. Ni CRITICO ni IMPORTANTE abiertos. Recomendacion: veredicto `aprobada` (los MENOR MEN-1 y MEN-2 siguen `aceptados` desde la ronda 1, con su motivo en ese informe).

### IMP-1 — verificado corregido

- Donde: crates/tc2/tests/tablero.rs:37 (y doctor.rs:140, remoto.rs:79 en la ronda 1)
- Resolucion: `comun::con_pares` (crates/tc2/tests/comun/lanzador.rs:63) es el unico sitio que convierte `&[(&str, &str)]` en entorno, y `comun::correr` (lanzador.rs:53) es el unico envoltorio sobre `partes(&lanzar(..))`. Los llamadores de tablero.rs, doctor.rs, remoto.rs y siguiente.rs mantienen el mismo orden del entorno que tenian antes (base, idioma o variables locales, pares de la prueba), comprobado contra el diff de ccafeb2.
- Reproduccion (grep sobre el clon, HEAD c908e56):
  - `git grep -n '(\*k).into(), (\*v).into()'` -> solo `crates/tc2/tests/comun/lanzador.rs:67`, dentro de `con_pares`.
  - `git grep -n 'partes(&lanzar('` -> solo `crates/tc2/tests/comun/lanzador.rs:58`, dentro de `correr`. Tambien cero resultados para `partes(&comun::lanzar(`.
  - Los llamadores de `correr` y `con_pares` (siguiente.rs:22, tablero.rs:36-37, doctor.rs:140, remoto.rs:78, soporte.rs:159) no reconstruyen ni la conversion ni el envoltorio.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-160-r2\clon` (ruta expandida: `C:\Users\nullcad2025\AppData\Local\pruebas-claude\TaskCodeTwo\task-160-r2\clon`), fuera del repo. HEAD del clon: c908e56 (solo anade la peticion sobre ccafeb2); `git diff ccafeb2c06a806286035c7ca0f62a8f73580ee56 HEAD -- crates` vacio, asi que el codigo revisado es ccafeb2. `CARGO_TARGET_DIR` en `...\task-160-r2\target`.
- Suite: `cargo test --workspace --no-fail-fast`, una sola ejecucion, EXIT=0, **0 fallos**. Recuento: 943 `passed`, 13 `ignored` (suma de las lineas `N passed` del log; 54 bloques de resultado, incluidos los de doctests y binarios sin tests). Nota de recuento: la ronda 1 anoto 906 en verde con 13 ignorados; ccafeb2 solo anade 2 tests, y la diferencia de 37 no la he conciliado. No afecta al veredicto (la suite esta en verde), pero el recuento de la ronda 1 y el de esta no son comparables tal cual.
- `cargo fmt --check` y `cargo clippy` no se ejecutaron en esta ronda (la peticion pedia la suite). El diff de ccafeb2 solo toca ficheros de `crates/tc2/tests/`.
- Mutantes (cada uno con su fichero de test, clon restaurado y `git status` limpio tras cada uno):
  - M1: `con_pares` pone los pares delante del entorno en vez de detras -> ROJO en `con_pares_anade_los_pares_detras` (crates/tc2/tests/soporte.rs:180).
  - M2: `correr` ignora el entorno que recibe (`Vec::new()`) -> ROJO en `correr_lanza_con_el_entorno_dado` (crates/tc2/tests/soporte.rs:160).
- Build para wasm32: no aplica (el crate `tc2` es nativo y el diff solo toca tests).

## Revisado sin hallazgos

- El fallo que abre la correccion se busco en `con_pares` y `correr` (orden de pares, entorno movido o perdido, stdout y stderr cruzados): los dos mutantes quedan en rojo, asi que los tests nuevos sujetan el ayudante.
- `correr` y `partes` devuelven el mismo `(codigo, stdout, stderr)` que el envoltorio local que sustituyen.
- Cambios en `siguiente.rs`, `remoto.rs`, `doctor.rs` y `tablero.rs`: la semantica del entorno no cambia.
- Limite JS-WASM: sin cambios (ccafeb2 solo toca tests).
- Regla 4D: ver abajo; no se abre hallazgo nuevo.

## Regla 4D

- Duplicacion: cumple (IMP-1 corregido; usos buscados con `git grep` en el clon)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (los dos tests nuevos de soporte.rs quedan en rojo con sus mutantes)

## Alcance

Verificacion acotada: solo el diff de ccafeb2 (7 ficheros de `crates/tc2/tests/`: comun/lanzador.rs, comun/mod.rs, comun/remoto.rs, doctor.rs, siguiente.rs, soporte.rs, tablero.rs). Limite JS-WASM: sin cambios.

## Lecturas fuera del contexto permitido

- `C:\Users\nullcad2025\.claude\plugins\cache\taskcode-marketplace\taskcode-plugin\0.19.0\skills\task-workflow\revision.md`: reglas de la revision por pares, rondas y plantilla del informe (la skill lo exige).
- `tareas/03-en-revision/TASK-160/revision/informe-revision-1-rust-wasm-reviewer.md`: solo la seccion de hallazgos y «Respuesta a la ronda 1», para comprobar IMP-1 (lo pide la peticion).
