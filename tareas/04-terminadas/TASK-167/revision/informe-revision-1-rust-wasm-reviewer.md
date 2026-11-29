# Informe de revision — TASK-167 (ronda 1)

- Commit revisado: dac4dd3c9cca8b12225baa8732763b4631f32ff0 (el clon quedo en afeb201, que solo anade la peticion encima; el codigo es el mismo)
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos: ningun CRITICO, IMPORTANTE ni MENOR. Cada cambio del diff Rust se ejercito con un caso
que lo demuestra y cada proteccion nueva se puso roja al quitarla (ver Reproduccion).

## Regla 4D

- Duplicacion: cumple (sufijo_valido unico, un solo `bash()` en xtask, un solo bucle de mutaciones, un solo lector del TSV de ToolsaWeb, un solo lector de Location en install.sh; `grep ruta_bash()` solo queda en `bash()`)
- Desviacion: cumple (sin cambios de firma publica; `sufijo_valido` es privada y `bash` es `pub(crate)` de xtask)
- Diluvio: cumple (funciones y un modulo de tests; sin traits ni capas nuevas)
- Disfraz: cumple (los tests nuevos fallan al quitar la proteccion; ver mutantes)

## Lecturas fuera del contexto permitido

- `instalar/install.sh` (lineas 49-111): lo ejercita `xtask/src/instaladores.rs`; lei las funciones `destinos`, `redirecciones_https`, `descargar` y `ultima_version` para juzgar el test y mutarlas.
- `plantillas/gitlab/verificacion.gitlab-ci.yml` (linea 107 y variables por perfil): lo ejercita `la_clave_de_gitlab_lleva_las_ordenes`; lo lei para mutar la clave.
- `crates/tc2/tests/fixtures/plataforma/github/*.json`: para mutar el `origen` del test 4D-94.
- Sin cambios de firma `#[wasm_bindgen]` ni llamadores JS: no aplica la regla del limite JS-WASM.

## Alcance

Ficheros del diff que casan con los patrones Rust: `crates/distribucion/src/lib.rs`, `crates/tc2/src/grafo.rs`, `crates/tc2/tests/comun/mod.rs`, `crates/tc2/tests/comun/toolsaweb.rs`, `crates/tc2/tests/plataforma_gitlab.rs`, `crates/tc2/tests/roadmap.rs`, `xtask/src/instaladores.rs`, `xtask/src/workflows.rs`. Limite JS-WASM: sin cambios de firma exportada (el repo no tiene `#[wasm_bindgen]` en el diff).

## Reproduccion

Clon en `%LOCALAPPDATA%/pruebas-claude/TaskCodeTwo/task-167-r1-rust`, rama `fix/task-167-regla-4d-scripts-workflows-y-xtask`, `CARGO_TARGET_DIR` propio dentro del clon (borrado al terminar). Solo nativo (el diff no toca wasm32).

- `cargo test --workspace --locked` (incluye xtask): 28 binarios de test, todos `ok`, 0 fallos; xtask 40 passed, distribucion 13 passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: sin avisos.
- Suite final sobre codigo limpio tras los mutantes (`git checkout -- .` + `touch`): xtask+distribucion 53 passed; `tc2 --lib grafo` 15 passed, 1 ignored.

Mutantes (todos restaurados), cada uno puesto en rojo por el test nuevo esperado:

| Mutante | Test que se pone rojo |
|---|---|
| 4D-92: la rama del sufijo de `clase_de_tag` con otro mensaje | `los_dos_caminos_de_error_del_tag_dan_el_mismo_mensaje` |
| 4D-92: `sufijo_valido` acepta vacio | `tag_y_version_tienen_que_casar`, `alias_sistema_y_version_de_fichero` |
| 4D-89: el bucle de `mutaciones_dan_su_error` siempre acepta | `una_mutacion_sin_su_error_da_rojo` |
| 4D-90: `bash()` devuelve siempre `Ok` | `la_cola_de_merge_elige_los_perfiles_del_evento`, `el_runner_propio_solo_en_la_release_de_un_privado`, `redirecciones_https_solo_acepta_https` |
| 4D-91: `leer` con `unwrap_or(u32::MAX)` en vez de `panic!` | `grafo::tests::tsv_con_sprint_no_numerico_es_fixture_roto` |
| 4D-93: la clave de la plantilla GitLab sin `TC2_COMANDO` | `la_clave_de_gitlab_lleva_las_ordenes` |
| 4D-86: `redirecciones_https` siempre verdadero | `redirecciones_https_solo_acepta_https` |
| 4D-86: la rama wget de `descargar` sin la comprobacion | `las_dos_ramas_de_wget_miran_las_redirecciones` |
| 4D-94: `origen` de los fixtures GitHub con ruta inexistente | `los_fixtures_de_plataforma_son_casos_y_su_origen_existe` |

## Revisado sin hallazgos

- `#[path = "../../../tests/comun/toolsaweb.rs"]` dentro de `mod tests` de `grafo.rs`: resuelve bien (relativo a `src/grafo/tests/`), compila y pasa en clippy; `#[allow(dead_code, clippy::panic)]` acotado al modulo.
- `bash()`: mismo entorno heredado y misma semantica de exito/error que los dos bloques que sustituye; `perfiles_del_evento` sigue leyendo `GITHUB_OUTPUT` aparte.
- `mutaciones_dan_su_error`: equivalente a los bucles previos (`any contains` sobre un unico error es lo mismo que `is_err_and(contains)`); los dos tests de contrato cubren el caso que no casa y el error ausente.
- `redirecciones_https` (install.sh): sin Location acepta, relativa o http rechaza, CRLF y `[following]` tratados; casos de busybox y GNU cubiertos.
- Los workflows (YAML) no se tocan en el diff de este dominio; no se ve nada que rompa su sintaxis. CI de GitHub no evaluada (fuera de alcance segun la peticion).
