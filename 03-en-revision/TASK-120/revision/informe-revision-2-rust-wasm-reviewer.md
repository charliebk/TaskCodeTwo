# Informe de revision — TASK-120 (ronda 2)

- Commit revisado: 6720957298f3cf6bc5499fa6be6ff280e5ffa0d2
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lib.rs:682 y crates/tc2/src/importar/mod.rs:402 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/importar/mod.rs:231 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/importar/mod.rs:185 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/importar/mod.rs:185 | implementacion |

**IMP-2 — el plegado de titulos que introduce la correccion no tiene ningun test.** Donde: `crates/tc2/src/importar/mod.rs:185`
(`parecido(&e.titulo, &t.titulo) == Some(Parecido::Duplicado)`, que usa `plegar`). Que pasa: la ronda 2 cambia la
segunda via de «titulo identico» a «titulo plegado igual» (sin mayusculas, tildes ni signos), y la documentacion
(`importar/mod.rs` y `docs/adr/F1-9…`) lo dice; el codigo lo hace. Pero todos los tests de la segunda via
(`renombrar_sin_cabecera_no_duplica`, `la_segunda_via_exige_titulo_y_solo_sin_cabecera`, y el E2E de
`tests/importar.rs`) usan el mismo titulo a ambos lados, asi que ninguno distingue plegado de identico.
Reproduccion: en el clon, sustituir la condicion de la linea 185 por `e.titulo == t.titulo` y ejecutar
`cargo test --locked -p tc2 --lib -- importar alta::` → 27 ok; `cargo test --locked -p tc2 --test importar` → 10 ok.
El cambio de comportamiento pasa en verde en ambas suites. Impacto: la regla nueva («Acento, mayusculas o signos
distintos cuentan como la misma tarea») puede revertirse o romperse sin que nada se ponga rojo, y el caso que
motivo la correccion (renombrar un fichero y reimportar un titulo con otra tildes o mayusculas) no queda cubierto.
Sugerencia: anadir un test en `crates/tc2/src/importar/mod.rs` (segunda via) con la tarea existente
`"A1 Exportar informes"` y la entrada `### A1 exportar INFORMES!!` (lote distinto, misma clave, sin cabecera):
debe contar como existente (`(0, vec!["TASK-001"])`). Ese test debe fallar con la condicion mutada a `==`.

## Alcance

- Ficheros del diff de las correcciones (0a9fde1..6720957) que casan con los patrones: `crates/tc2/src/importar/mod.rs`
  (solo comentarios de codigo y tests nuevos), `crates/tc2/src/importar/fichero.rs` (solo documentacion de
  cabecera) y `crates/tc2/tests/importar.rs` (50 lineas nuevas, sin tocar produccion).
- Limite JS-WASM: no aplica. El crate `tc2` es nativo, sin `#[wasm_bindgen]`, sin cambios de firma exportada.
  No se toca `Cargo.toml` ni `Cargo.lock`.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-120-r2-rust` en el commit 6720957, `CARGO_TARGET_DIR` dentro
  del clon. Toolchain fijada 1.100.0 del `rust-toolchain.toml`.
- Puerta: `cargo fmt --check -p tc2` limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings` limpio.
  Build nativo: compilado como parte de la suite. No se compilo para `wasm32` (crate nativo, sin cambios de
  objetivo).
- Suite: `cargo test --locked --workspace` ejecutada una vez de forma completa: 699 tests pasados, 0 fallidos
  (log en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\suite-r2.log`). Una primera ejecucion quedo colgada en el
  test de progreso (`tc2 status --seguir` y `tc2 init` hijos sin salir); no se pudo terminar esos procesos, y la
  ejecucion repetida termino limpia. Lo he anotado como incidencia del entorno, no como hallazgo del diff (el
  diff no toca `progreso`).
- Mutantes (sobre el clon, cada uno revertido con `git checkout`):
  - Plegado revertido a titulo identico (linea 185): NO detectado por `--lib importar alta::` ni por `--test importar`. → IMP-2.
  - `l.ends_with(&fin)` → `l.contains(&fin)` (linea 184): detectado (`la_segunda_via_exige_titulo_y_solo_sin_cabecera` rojo). MEN-2 corregido.
  - Quitar `&& !renombradas.contains(&t.id)` (linea 231): detectado (la misma prueba en rojo). MEN-1 corregido.
  - Quitar `avisos.extend(alta::aviso_descartadas(&p.descartadas))` (`importar/mod.rs:402`): detectado
    (`dependencia_descartada_avisa_en_stderr_en_import_y_new` rojo). IMP-1 corregido. La otra via (`lib.rs:682`) no se
    mutó en esta ronda porque el test E2E cubre `import` y `new` y el mutante de `import` ya lo tumba.
- Lectura de contexto fuera del diff: `crates/tc2/src/tarea/texto.rs` (`plegar` y `parecido`, para verificar que el
  codigo hace lo que la documentacion nueva afirma: lo hace).

## Revisado sin hallazgos

- La documentacion nueva de `fichero.rs`, `importar/mod.rs` y el ADR coincide con el codigo: `parecido` →
  `Duplicado` = plegados iguales.
- La clave casa por el final del lote tras la barra (`ends_with("/<clave>")`), y el test nuevo de `x/A10` frente a
  `A1` lo cubre (mutante `contains` detectado).
- La exclusion de las reconocidas por la segunda via en `parecidas` queda cubierta (mutante detectado).
- Lo que el diff añade a los tests (`importar.rs` +50, `mod.rs`) no introduce `unwrap` ni `panic` en produccion
  (el crate ya tiene `#![allow]` en tests; el lint `unwrap_used` queda en `warn` y clippy esta limpio).

Nota (no es hallazgo): `parecido` trata dos titulos sin ningun caracter alfanumerico como iguales (los dos pliegan a
la cadena vacia). Un titulo solo de signos con la misma clave en otro plan contaria como existente. Es un caso de
borde muy poco probable y no aparece en el diff.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/tarea/texto.rs` — leido para comprobar `plegar` y `parecido`, que son el criterio de la segunda via.
- `crates/tc2/src/importar/mod.rs` — leido completo en el rango de la segunda via (ya estaba en el contexto permitido).

## Estado de los hallazgos (ronda 2)

- IMP-2: corregido. `renombrar_sin_cabecera_no_duplica` (`crates/tc2/src/importar/mod.rs`) anade el caso `A1 Exportar informes` frente a `### A1 exportar INFORMES!!` sin cabecera, que cuenta como existente; el mutante `e.titulo == t.titulo` lo pone rojo.
