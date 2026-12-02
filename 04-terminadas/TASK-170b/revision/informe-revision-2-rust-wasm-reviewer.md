# Informe de revision — TASK-170b (ronda 2)

- Commit revisado: 420551e4c976c03f5a75033212d5a9b2047699bf
- Revisor: rust-wasm-reviewer (agente independiente, verificacion acotada; clon propio en %LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-170b-r2rust, borrado al terminar)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/tarea/cuerpo.rs:439 | plan |
| MEN-3 | MENOR | aceptado | crates/tc2/src/tarea/cuerpo.rs:476 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**IMP-1 (corregido, verificado).** Antes, `TESTS_MUTADOS` solo admitia el plural y `1 test mutado` daba `Err`. Ahora `TESTS_MUTADOS = [" tests mutados", " test mutado"]`. Quitando el singular del array, el test `autorrevision_4d_lee_las_formas_reales` falla (cuerpo.rs:891). Las 9 lineas singulares reales del repo se leen bien (ver Reproduccion).

**MEN-3 (abierto, MENOR, introducido por la correccion).** `let fin = TESTS_MUTADOS.iter().filter_map(|t| detalle.find(t)).min()?` toma la primera ocurrencia de cualquiera de las dos formas, no la del conteo. Si el texto libre de la linea 4D contiene `test mutado` antes del conteo, el lector corta ahi y rechaza la linea. Casos construidos en el clon:
- `- 4D — e3a242bb: usos (un test mutado en doc), 2 tests mutados` -> `Err`. La version anterior (f3cb0d2c, `detalle.find(" tests mutados")`) lo lee como `Ok(2)`, por lectura del codigo.
- `- 4D — abc1234: usos buscados, sin test mutado, 0 tests mutados` -> `Err`. La version anterior da `Ok(0)`.
- Sin la mezcla, el lector va bien: `2 tests mutados; 1 test mutado en rojo` -> `Ok(2)`; `usos buscados, 1 test mutado` -> `Ok(1)`.
En las 215 lineas 4D distintas del repo no aparece el caso (ninguna tiene `test mutado` antes del conteo), por eso es MENOR y no bloquea. Correccion trivial: buscar primero `" tests mutados"` y, si no hay, `" test mutado"`, con un test que fije `usos (un test mutado en doc), 2 tests mutados` -> `Ok(2)`.

MEN-1 y MEN-2 (ronda 1) no se han vuelto a revisar como hallazgos. MEN-1 se comprueba de paso con el mutante B (ver Reproduccion): la cabecera `menores` ya se acepta.

## Alcance

- Diff de la ronda (f3cb0d2c..420551e4): `crates/tc2/src/tarea/cuerpo.rs` (lector de la linea 4D, constantes y test nuevo) y la adenda `docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md`. El resto son ficheros de tareas.
- Limite JS-WASM: no aplica. El diff no cambia ninguna firma `#[wasm_bindgen]` ni tipo exportado; `cuerpo.rs` es logica de texto de `tc2`.

## Reproduccion

Clon: `pruebas-claude\taskcodetwo\task-170b-r2rust`, rama `feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl`, con `CARGO_TARGET_DIR` propio. El HEAD de la peticion (1a289d49) solo anade la peticion y una linea de `tarea.md`: `crates/` es identico a 420551e4.

- Linea base previa a las mutaciones: `cargo test -p tc2 --lib -- tarea::` 28 ok.
- Formato: `cargo fmt --all -- --check` exit 0.
- Lints: `cargo clippy -p tc2 --all-targets --locked -- -D warnings` exit 0.
- Suite de `tc2` completa (`cargo test -p tc2`): lib 603 ok, 2 ignorados; integracion 12 ok; integracion 13 ok; 0 fallos. No se ejecuto `cargo test --workspace` porque el diff solo toca `tc2`.
- Compilacion `wasm32-unknown-unknown`: no ejecutada. El diff no toca codigo exportado a WASM.
- Mutante A (quitar el singular de `TESTS_MUTADOS`): `autorrevision_4d_lee_las_formas_reales` FAILED. Muerto.
- Mutante B (quitar la aceptacion de la cabecera `menores`): `autorrevision_4d_lee_las_formas_reales` FAILED. Muerto.
- Sondas sobre todos los `tarea.md` del repo (leer la ultima linea 4D de `## Autorrevision`): 54 ok, 105 sin seccion, 15 `Err`. Las 15 estan en `04-terminadas` (TASK-114, 139 a 145, 156, 160, 164, 165, 167, 168, 169) y no tienen la forma `N tests mutados` (usan `mutantes vistos en rojo`, `0 tests nuevos` o `tests mutados` sin N). Las dos `menores` (TASK-167, 169) fallan por la redaccion del cuerpo, no por la cabecera. No son tareas en review, asi que el gate no las lee. Las que tienen `tests mutados` sin N se rechazan tambien con la version anterior, por lectura del codigo.
- Lineas singulares reales: 9 (`grep -c ' test mutado[^s]'` sobre las lineas 4D del repo), todas leidas bien.
- Formas reales de la adenda con N precedido de espacio en todas las lineas 4D del repo (ningun `-`, `.`, `(` ni letra antes de N).
- Nota de comportamiento, no hallazgo: la regla nueva exige N suelto tras espacio. Rechaza `(5 tests mutados)`, que la version anterior aceptaba. Es lo que pide la adenda; ninguna linea real del repo lo usa.

## Revisado sin hallazgos

- Las cuatro correcciones del diff: singular, cabecera `menores`, N sin signo y N con letra/punto/guion (`-3`, `1.5`, `x5` rechazados).
- Ida y vuelta del lector: la forma `1 test mutado` y la cabecera `menores` tienen test propio con su caso.
- Severidad minima, la puerta sobre tareas de taskctl, `hex_minuscula` publico: sin cambios en esta ronda.

## Regla 4D

- Duplicacion: cumple
- Desviacion: MEN-3 (el lector rechaza lineas que la version anterior aceptaba, por la regla de la primera ocurrencia)
- Diluvio: cumple
- Disfraz: cumple (el test nuevo falla con los dos mutantes)

## Lecturas fuera del contexto permitido

ninguna. Ademas de lo permitido, se leyeron la peticion de la ronda 2, el informe de la ronda 1 y la skill `rust-wasm-reviewer`, que el encargo senala.

Veredicto propuesto: aprobada-con-correcciones (IMP-1 corregido; queda MEN-3, MENOR y trivial de corregir: buscar primero " tests mutados" y luego " test mutado", con un test que lo fije; si el ciclo corto lo acepta como MENOR, aprobada)

## Decisiones (orquestador)

- MENOR nuevos aceptados (ciclo corto): una linea con «test mutado» en la prosa antes de la N falla cerrado (ninguna de las 215 lineas reales); buscar primero el plural queda como mejora aparte.
