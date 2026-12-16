# Informe de revision — TASK-187d (ronda 1)

- Commit revisado: 0d47a97858f5bac0942f928ed1919d62e4e7a44f
- Revisor: rust-wasm-reviewer (agente independiente, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/git/worktree.rs (`quitar_en`) y crates/tc2/src/git/rama.rs:226-230 (`ruta_texto`) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:72-74 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-187d-r1-rust`, checkout de 0d47a978, `CARGO_TARGET_DIR` propio; borrado al terminar, repo original sin tocar.
- `cargo test -p tc2 --lib migrar`: 29/29 (con los 4 tests nuevos); `--test actualizar_proyecto`: 21/21 (con `plan_valido_ensaya_y_deja_limpio` y `fallo_tras_el_montaje_vuelve_atras`); `--lib i18n`: 7/7 (guarda de EXTERNOS).
- `cargo fmt --check` limpio; `cargo clippy -p tc2 --all-targets --locked -- -D warnings` sin avisos. wasm32 no aplica (CLI nativo, sin `#[wasm_bindgen]`).
- Mutantes en `migrar/aplicar.rs`, todos muertos: M1 sin chequeo de HEAD (rojo `head_movido_aborta_sin_switch`); M2 sin quitar el worktree (rojos `worktree_bloqueado_para_sin_forzar`, `switch_y_montaje_con_el_cerrojo_tomado`); M3 sin volver a la rama previa (rojos `montaje_que_no_es_exito_es_fallo`, `switch_y_montaje_con_el_cerrojo_tomado`); M4 montaje sin exito como Ok (rojo `montaje_que_no_es_exito_es_fallo`).
- Casos razonados: HEAD suelto se rechaza antes del switch (l.91 de `ejecutar`); worktree bloqueado no se fuerza; `tareas/` ocupada da `tareas-ocupada` y la vuelta atras deja todo igual; si `switch` falla por cambios locales, HEAD no esta en formato-2 y no se intenta volver.

### MEN-1 (MENOR)

`quitar_en` y `ruta_texto` (privada de `git::rama`) hacen la misma conversion `Path` a `&str` con el mismo error (`RUTA_WORKTREE_NO_UTF8`, `Resultado::Error`). `quitar_en` podria usar `ruta_texto`. Duplicacion de 3 lineas sin efecto en el comportamiento. El `quitar_en` de progreso/mod.rs:311 es un homonimo sin relacion.

### MEN-2 (MENOR)

El doc-comment de `ejecutar` tiene una linea de 131 columnas (parrafo mal reflujado); `rustfmt` no toca comentarios. Lo mismo, en menor medida, en el doc de `orden_plan` en migrar.rs.

### Revisado sin hallazgos

- `bajo_cerrojo` y `Montaje::{Hecho, Crear}`: `montar`/`montar_con` conservan su semantica (incluido soltar el cerrojo antes de la transaccion); `montar_bajo` da `RAMA_SIGUE_SIN_EXISTIR` en vez de crear.
- `_cerrojo` de `montar_bajo` solo prueba que hay cerrojo; documentado y el unico llamador pasa el correcto.
- La vuelta atras deduce worktree y rama del repo; el worktree solo se busca con `m.estado` fijado; `quitar_en` sin `--force`.
- La extraccion de `quitar_en` conserva el comportamiento (error no UTF-8 ahora localizado) y baja el conteo de `externo`.
- Sin `unwrap`/`expect`/indexado en produccion; errores con `?` e `Informe`.
- `HEAD_MOVIDO` y `DESHACER_A_MANO` en es y en; el texto cubre los pasos nuevos.

## Regla 4D

- Duplicacion: MEN-1
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/rama.rs`, `git/mod.rs` (`rama_actual`) y `progreso/mod.rs`: para comprobar los candidatos 4D (`ruta_texto`, el `quitar_en` homonimo) y que un HEAD suelto se rechaza antes del switch.
