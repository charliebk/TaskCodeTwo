# Informe de revision — TASK-169 (ronda 1)

- Commit revisado: 1a65fcc427f7df776d7028248866ff862bd2aef8 (la rama avanza hasta 955ebde, que solo anade la peticion de revision)
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos.

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

## Alcance

Ficheros Rust del diff: `ciclo/mod.rs`, `i18n/catalogo/plataforma.rs`, `i18n/mod.rs`, `roadmap/mod.rs`, `tarea/modelo.rs`, `tests/config.rs`, `tests/estimacion.rs`, `tests/hallazgos.rs`, `tests/revision.rs`, `tests/roadmap.rs`, `tests/seleccion.rs`. Es un crate nativo: no hay `#[wasm_bindgen]` ni cambio de firma exportada al limite JS-WASM, asi que no aplica leer llamador ni `.d.ts`. No hay `unsafe` nuevo ni numerica en coma flotante nueva.

## Reproduccion

- Clon en `%LOCALAPPDATA%/pruebas-claude/TaskCodeTwo/task-169-r1-rust`, rama `fix/task-169-regla-4d-menores-de-documentacion-tests` (HEAD 955ebde), `CARGO_TARGET_DIR` propio dentro del clon. El repo original no se toco.
- `cargo test --workspace --locked --no-fail-fast`: 51 lineas `test result`, 680 tests ok, 0 fallos, 2 ignorados (los ya existentes).
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: limpio. `cargo fmt --check`: ok.
- Aviso del IDE `unused variable: orden` en `crates/tc2/src/config/mod.rs:561`: NO reproducible. `orden` se usa en la linea 567 (`i.renombrado(orden)`); ni `cargo build -p tc2`, ni `cargo check -p tc2 --all-targets`, ni `--no-default-features` emiten ningun aviso (el crate no tiene features), y el traslado del test de 4D-108 no toca `config/mod.rs` (la funcion queda igual). Es un diagnostico obsoleto del IDE; no es hallazgo.
- Mutaciones (cada una sobre copia, restaurada despues con `touch`; el clon quedo limpio); todas en ROJO:

| Mutante | Test que lo mata |
|---|---|
| `plataforma.rs`: volver a `taskctl setup` en `ARREGLO_RAMA_PROTEGIDA_GITLAB` (es, y por separado en) | `catalogo_sin_ordenes_de_taskctl` |
| `roadmap/mod.rs`: `Ok(None) => Err("sin-zona")` pasa a `Ok(String::new())` | `roadmap_sin_zona_se_rechaza_sin_zona` |
| `config/mod.rs`: `de_base_o_suelo` no renombra el rechazo a `orden` | `de_base_o_suelo_a_nombre_de_la_orden` (tests/config.rs) |
| `config/mod.rs`: `de_base_o_suelo` cae al suelo ante cualquier error | `de_base_o_suelo_a_nombre_de_la_orden` |
| `tarea/modelo.rs`: `fn linea` escribe `:` en vez de `: ` | 3 tests (`cambio_de_fase_pone_la_fecha_y_la_fila`, `hito_con_tarea_ilegible_falla_cerrado`, `el_agente_no_quita_tareas`) |
| `tarea/modelo.rs`: `fn linea` no escribe el salto de linea | 4 tests de `tarea::` |
| `roadmap/mod.rs`: `informe_roto` sin `.con("roto", motivo)` | `roadmap_sin_zona_se_rechaza_sin_zona` y `zona_rota_no_bloquea_y_se_avisa` |
| fixture `paridad-poc-f1-17.json`: `"pct": 0.9` | `c2_paridad_exacta_con_la_poc` (nueva asercion `pct == P80`) |
| `estimar.rs`: `P80 = 0.9` | `c2_paridad_exacta_con_la_poc` |

- Fixture `seleccion-taskcodetwo`: los 10 `tarea.md` recortados (046, 052, 053, 077, 078, 095, 118, 125, 128, 137) son prefijos exactos, byte a byte, de sus originales de `origin/develop` (comparados sin CR de fin de linea, por la conversion de `git show`); `tabla.md` sin cambios. En `estimacion/paridad-poc-f1-17.json` solo desaparece la clave `fuente` (no la lee ningun test; el dato pasa al comentario de `tests/estimacion.rs`); `c1`, `corpus`, `n_min`, `pct` y `umbral` son identicos.
- Equivalencia de los refactores: `pendiente()` y `rojo()` de `tests/revision.rs` construyen exactamente los `Informe` que sustituyen; `esquema()` de `tests/hallazgos.rs` es la lectura repetida cinco veces; `fn linea` de `Tarea::escribir` conserva el orden y formato de las claves (los tests de ida y vuelta pasan); el test trasladado de `ciclo` a `tests/config.rs` conserva las dos aserciones (suelo sin config, rechazo a nombre de `plan` con config invalida).

## Revisado sin hallazgos

- `roadmap/mod.rs`: `editado_en` cambia dos brazos que devolvian `Err(roto(..).informe(..).con("roto", ..))` por `informe_roto`; mismos valores (`sin-zona` y `r.motivo()`), probado por la mutacion. `zona_rota` encadena `.con("commit", ..)` tras `informe_roto`: mismo orden de claves que antes.
- `i18n`: el test nuevo recorre todo el catalogo en es y en, no solo la clave cambiada.
- Tests nuevos y movidos: ejercen la promesa observable y mueren con su mutante; ninguno descarta el resultado.

## Regla 4D

- Duplicacion: cumple (se quitan las cinco lecturas del esquema, la clausura `linea` duplicada de `escribir` y los dos brazos repetidos de `editado_en`). El candidato `linea` ~ `linea` de `contrato.rs`, `desinstalar`, `doctor`... no es duplicacion: es una funcion local de tres lineas con firma distinta
- Desviacion: cumple (sin cambio de firmas publicas ni de comportamiento observable; el unico cambio de texto es 4D-107 y esta cubierto por test)
- Diluvio: cumple
- Disfraz: cumple (los tests nuevos fallan con el mutante)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/config/mod.rs` (lineas 540-590) y `crates/tc2/src/estimacion/estimar.rs` (`P80`): para comprobar el aviso `unused variable: orden` y el mutante de `pct`.
- `crates/tc2/tests/revision.rs` (`rojo`, `pendiente`): para comprobar que los helpers son equivalentes a lo que sustituyen.
- `crates/tc2/tests/fixtures/seleccion-taskcodetwo/**` y `fixtures/estimacion/paridad-poc-f1-17.json`, y sus versiones en `origin/develop`: para comprobar prefijos y contenido.
