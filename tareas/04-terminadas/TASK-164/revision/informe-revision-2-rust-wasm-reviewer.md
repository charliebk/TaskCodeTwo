# Informe de revision — TASK-164 (ronda 2)

- Commit revisado: 8b18721db49d972e9237c3e5401399830f2ed3ec
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/seleccion/orden.rs:126 | implementacion |

Nota: la peticion pide el commit HEAD 709986043357b0cf09ab547621a1393c45c16fdf, que no existe en la rama. El HEAD real es 8b18721 (solo anade la peticion de revision ronda 2 sobre 7099860); el codigo revisado es el de 2989e25 y 7099860, sin diferencias de codigo con 8b18721. Se revisa 8b18721.

MEN-1 de la ronda 1 no va en la tabla porque la peticion no lo incluye (lo comprueba quien coordina). Se verifico igualmente y queda resuelto (ver Reproduccion).

Ningun hallazgo nuevo: ni CRITICO ni introducido por la correccion.

### IMP-1 (corregido)

El test nuevo `agente_del_proyecto_cuenta_solo_desde_la_base` en `crates/tc2/tests/revisoras.rs` ahora discrimina los dos mutantes del cableado de `fuentes`:
- Mutante A (descartar los agentes de la base en `orden.rs:126`): ROJO en `agente_del_proyecto_cuenta_solo_desde_la_base`.
- Mutante B (quitar el filtro `origen != Origen::Proyecto`, `orden.rs:137`): ROJO en el mismo test.

Con la ronda 1 los dos estaban en verde en todas las suites.

## Regla 4D

- Duplicacion: cumple. El test nuevo repite el patron de `revisoras(...)` ya existente sin copiar logica de produccion.
- Desviacion: cumple. Los cambios en `mod.rs` son comentarios y dos aserciones; no cambian firmas.
- Diluvio: cumple. No hay abstracciones nuevas.
- Disfraz: cumple. El test nuevo hace el escenario real (base frente a worktree) y afirma el resultado observable; se pone en rojo con los dos mutantes. Las aserciones de MEN-1 (`assert_eq!(cat2, cat)`, `assert_eq!(inv2, inv)`) discriminan: sin la huella y sin `sort()`, `la_muestra_del_adr_se_reproduce` queda en rojo.

## Alcance

Ficheros del diff desde 509a08a que casan con `**/*.rs`: `crates/tc2/src/seleccion/mod.rs` (comentarios y dos aserciones nuevas), `crates/tc2/tests/revisoras.rs` (test nuevo de 61 lineas).

Limite JS-WASM: sin cambios. El proyecto es un CLI nativo (`tc2`); no hay firmas `#[wasm_bindgen]` ni objetivo `wasm32`.

## Reproduccion

- Clon: `git clone --branch fix/task-164-regla-4d-seleccion` en `C:\Users\nullcad2025\AppData\Local\pruebas-claude\TaskCodeTwo\task-164-r2\clon`, `CARGO_TARGET_DIR` en `...\task-164-r2\target`, HEAD 8b18721. El repo original no se toco.
- Tests concretos sobre el commit revisado (sin mutantes):
  - `cargo test -p tc2 --test revisoras --locked`: 10 pasados, 0 fallidos (9 `#[test]` de `revisoras.rs` mas el de `comun::http_mock`). La peticion de la ronda 1 citaba 12; el recuento real del fichero es el de arriba.
  - `cargo test -p tc2 --lib --locked seleccion`: 20 pasados, 0 fallidos.
- Suite completa, una vez: `cargo test --workspace --no-fail-fast --locked`, exit 0: **51 suites, 930 pasados, 0 fallidos, 13 ignorados**. La ronda 1 dio 929; la diferencia es el test nuevo.
- `cargo fmt --check` y `cargo clippy`: no se repitieron en esta ronda; el diff de la correccion son comentarios, dos aserciones y un test, sin codigo de produccion nuevo.
- Mutantes (solo en el clon, revertidos con `git checkout` tras cada uno):
  - A: `let mut entradas` descarta `Tipo::Agente` de `base.entradas` (`orden.rs:126`). `revisoras`: ROJO en `agente_del_proyecto_cuenta_solo_desde_la_base` (9 pasan, 1 falla). `--lib seleccion`: VERDE (20 pasan).
  - B: `.filter(|e| e.origen != Origen::Proyecto || true)` (`orden.rs:137`). `revisoras`: ROJO en el mismo test. `--lib seleccion`: VERDE.
  - C1 (MEN-1): quitar `entradas.sort()` de `Catalogo::nuevo` (`catalogo.rs:71`), con las huellas: ROJO en `seleccion::catalogo::tests::el_catalogo_no_depende_del_orden` y en `seleccion::tests::la_muestra_del_adr_se_reproduce` (18 pasan, 2 fallan).
  - C2 (MEN-1): lo mismo, quitando ademas las dos aserciones de huella: ROJO en los mismos dos tests (18 pasan, 2 fallan). La igualdad estructural `assert_eq!(cat2, cat)` ya discrimina por si sola.

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-164/revision/informe-revision-1-rust-wasm-reviewer.md`: informe de la ronda 1, para saber que IMP-1 y MEN-1 eran y como se reproducian.
- `crates/tc2/src/seleccion/orden.rs` (lineas 1-200): para localizar `fuentes` y el sitio exacto de los mutantes A y B. Fichero fuera del diff de esta ronda.
- `crates/tc2/src/seleccion/catalogo.rs` (`Catalogo::nuevo`, derives): para el mutante C.
- `crates/tc2/src/inventario.rs` (enum `Tipo`, `derive`): para que el mutante A compile.
- `crates/tc2/src/seleccion/mod.rs` (lineas 1120-1138, con grep): para confirmar las aserciones de MEN-1.
- `git show 509a08a:crates/tc2/tests/revisoras.rs` y `git show 8b18721:...`: para contar los tests del fichero en ambas revisiones.
- No se leyeron `tareas/03-en-revision/TASK-164/tarea.md` ni `planificacion/`, que la peticion pone en el contexto permitido.
