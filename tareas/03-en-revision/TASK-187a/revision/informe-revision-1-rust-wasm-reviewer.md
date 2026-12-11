# Informe de revision — TASK-187a (ronda 1)

- Commit revisado: 7a1504e8e19a991e509b57c9bfc65553e104b2d2
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/git/puerto.rs:454 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/git/puerto.rs:611 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

### MEN-1 — la guarda de `ejecutar_crudo` no tiene test
`ejecutar_crudo` rechaza todo subcomando que no sea `LsTree` (error `SIN_SALIDA_CRUDA`). Mutante en el clon: cambiar `if sub != Subcomando::LsTree {` por una condicion que nunca se cumple. Resultado: `cargo test -p tc2 --lib -- git::` sigue en verde (39 passed). Ningun test llama a `ejecutar_crudo` con otro subcomando, asi que la proteccion (la capa no da salida en bytes a cualquier git) no tiene red. Falta un caso en `subtree_y_switch_solo_en_su_forma` o similar: `git_sin_binario().ejecutar_crudo(.., Subcomando::Tag, ..)` es `Err(Prohibido)`.

### MEN-2 — `salida` y `salida_cruda` repiten la conversion de `Output`
Candidato 4D comprobado. `salida` (puerto.rs:586) y `salida_cruda` (puerto.rs:611) hacen el mismo `map_err(Lanzar)` y el mismo `status.code().unwrap_or(-1)`; solo cambia stdout (texto con perdida o bytes). `salida` podria ser `salida_cruda(r)` mas la conversion de stdout. La autorrevision ya unifico el camino de `commit-tree -S`, asi que queda un residuo de unas 6 lineas, no un duplicado de comportamiento: MENOR. Los demas candidatos no aplican: `SalidaCruda` ya existia y se reutiliza (no se crea otro tipo).

## Regla 4D

- Duplicacion: MEN-2 (residuo menor entre `salida` y `salida_cruda`; sin otro helper equivalente: `exigida` y `Salida` ya eran genericos y se reutilizan para `SalidaCruda`)
- Desviacion: cumple (el diff de codigo se limita a los cinco criterios; la ampliacion de `partir_batch` a `submodule` es el criterio 3)
- Diluvio: cumple (una funcion, un helper y un mensaje de catalogo)
- Disfraz: MEN-1 (guarda sin test); los tests de los cinco criterios mueren con su mutante (ver Reproduccion)

## Lecturas fuera del contexto permitido

ninguna

## Alcance

Ficheros del diff que casan con los patrones: crates/tc2/src/git/estado.rs, git/puerto.rs, i18n/catalogo/git.rs, migrar.rs, migrar/historia.rs. Sin `#[wasm_bindgen]` ni cambios de `Cargo.toml`/`Cargo.lock`: no hay limite JS-WASM que revisar. Sin `unsafe`, sin `unwrap` fuera de tests (los de test llevan `allow(clippy::unwrap_used)`).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-187a-r1`, rama `feature/task-187-transaccion-vuelta-atras-y-reanudacion-d`, commit 3380ee4b (el codigo revisado es el de 7a1504e8; el HEAD solo anade la peticion).
- `cargo test -p tc2 --lib -- git:: migrar`: 56 passed, 0 failed. `cargo test -p tc2 --test actualizar_proyecto`: 10 passed (incluye `simular_lista_el_plan_sin_tocar_nada`, `simular_en_json`, `simular_con_config_declarada`).
- `cargo fmt --check`: limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos. No se compilo `wasm32` (el crate es el CLI nativo).
- Criterio 1 (`--no-guess`): `switch_sin_rama_local_no_la_adivina` (repo real con `origin/actualizar/formato-2`, sin rama local) pasa: el switch falla, no existe `refs/heads/actualizar/formato-2` y se sigue en `develop`. Mutante (la guarda del puerto sin `--no-guess`): rojos `subtree_y_switch_solo_en_su_forma` y `switch_sin_rama_local_no_la_adivina` (este ultimo por el rechazo de la capa, no por git; la proteccion real es la guarda, que si tiene test).
- Criterio 2 (MEN-3): `borrar_formato_2_deja_la_rama_de_estado` pasa y comprueba que `actualizar/formato-2` desaparece y `taskcodetwo/tareas` sigue en `h.formato2`.
- Criterio 3 (submodulo): `base_con_submodulo_planifica` (gitlink 160000 con commit inexistente) pasa y planifica 2 tareas. Mutante (quitar `"submodule"` de `partir_batch`): rojo.
- Criterio 4 (U+FFFD): `entradas_de_arbol_y_ruta_no_utf8` pasa: una ruta con U+FFFD literal da la entrada, y `latin\xE9` da Rechazada con motivo=ruta-no-utf8. Mutante (volver a mirar el texto con perdida buscando U+FFFD): rojo.
- Criterio 5 (hash): `hash_sin_estado_real` pasa; mutante (sin el filtro de `ESTADO_REAL`): rojo. Los tests de `--simular` en verde confirman que el listado no cambia (el hash se calcula aparte de `acciones`).
- Mutante de MEN-1: sobrevive (ver arriba).

## Revisado sin hallazgos

- `partir_batch` con `submodule`: el resto de la cabecera (`<sha> submodule`) no tiene tamano y se descarta antes de parsearlo; el test lo cubre con un blob a continuacion.
- `entradas_de_arbol` en bytes: `split` por NUL con `filter(!is_empty)` equivale al `split('\0')` previo mas el `filter_map`; la ruta del mensaje se recorta tras el primer tabulador y se muestra con perdida solo para el diagnostico. Otros usos de `ls-tree` con texto con perdida (`listar_arbol_hasta`, `config/mod.rs:631`) quedan fuera de esta tarea y de su criterio.
- `Plan::hash`: `ESTADO_REAL[0]`/`[1]` se usan por posicion al construir las acciones; funciona y el test lo vigila a medias, sin riesgo real hoy.
- `comprobar_argumentos` de `Switch`: rechaza `-q develop`, `-q --guess develop`, `-q --no-guess -c` y vacio.
