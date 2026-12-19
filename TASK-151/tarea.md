---
formato: 2
id: "TASK-151"
titulo: "Regla 4D: Identidad de tarea y arreglo de formato-1"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-151-regla-4d-identidad-de-tarea-y-arreglo-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 17433628
tokens_revision: 8226830
creado: "2026-11-26"
actualizado: "2026-11-26"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

una sola regla de ID de tarea (con troceo) que usen git, tarea, estado y toma, y una sola decisión del arreglo de formato-1; AnotacionConDueno lee el número de hito o deja de prometerlo. (docs/auditoria-4d-2026-11-25.md, ola 1)

## Criterios de aceptacion
- [ ] 4D-01 (Duplicacion IMPORTANTE, crates/tc2/src/git/mod.rs:258) corregido y comprobado contra el informe: Divergente. Qué es un ID de tarea válido se decide con tres reglas: git::es_id (TASK- y 3 o más cifras), tarea::id_valido en crates/tc2/src/tarea/modelo.rs:109-117 (acepta letra final de troceo) y estado::es_tarea_md en...
- [ ] 4D-02 (Duplicacion IMPORTANTE, crates/tc2/src/estado/dueno.rs:98) corregido y comprobado contra el informe: La regla formato-1 da arreglo=tc2 actualizar se decide en tres sitios: con_dueno (dueno.rs:98), con_rechazo en crates/tc2/src/ciclo/mod.rs:297 y rechazo_de_toma en crates/tc2/src/toma/mod.rs:124. Pendiente anotado en TASK-149
- [ ] 4D-03 (Desviacion MENOR, crates/tc2/src/estado/dueno.rs:49) corregido y comprobado contra el informe: AnotacionConDueno documenta que en approve-hito el id es el número del hito (lo escribe plan/aprobar.rs:363-371), pero leer (dueno.rs:77-87) exige git::es_id y devuelve None. MEN-1 de TASK-149

## Resultado

Ola 1 de la auditoria 4D: una sola regla de ID de tarea, una sola decision del arreglo de `formato-1` y `AnotacionConDueno` cumple lo que promete.

| ID | Commit | Que queda |
|---|---|---|
| 4D-01 | da70dd9, e8fe8b7 | La regla es `tarea::id_valido` (`TASK-` y 3 o mas cifras, con minuscula final de troceo). Nueva `tarea::id_de_carpeta` (prefijo sin distinguir mayusculas + `id_valido`), que usan `estado::es_tarea_md` y `alta::numero`; se borra `alta::es_tarea_md` (`de_formato2` filtra con `numero`). En e8fe8b7 se borra tambien el envoltorio `git::es_id` y sus llamadas (ciclo, plan, revision, toma, estimacion, progreso, seleccion, git/rama, git/worktree, estado/dueno y `hallazgos ronda --tarea`) usan `tarea::id_valido`. `hallazgos::es_id` (ID de hallazgo) y `plataforma::credenciales::id_valido` (App de GitHub) son otros conceptos y no se tocan |
| 4D-02 | 5511e4b | `estado::con_arreglo` anade `arreglo=tc2 actualizar` a un rechazo `motivo=formato-1`; la usan `con_dueno`, `ciclo::con_rechazo` y `toma::rechazo_de_toma`, y desaparecen los tres brazos `"formato-1"`. El `pausada` → `tc2 reanudar` de toma se queda |
| 4D-03 | 15db12c | `AnotacionConDueno::leer` acepta en `approve-hito` el numero del hito tal como lo escribe `AprobarHito` (`u32` sin ceros ni signo); en las demas ordenes sigue exigiendo un ID de tarea. Doc del campo actualizado |

Tests nuevos: `tarea::modelo::tests::id_de_carpeta_con_la_regla_del_id`, filas nuevas en `git::tests::ids_ramas_y_bases` y en `git::rama::tests::id_de_las_ramas_de_tarea` (`feature/task-012a-x` no ocupa numero ni tapa uno valido), `tests/toma.rs::start_de_una_tarea_troceada` (punta a punta: `start TASK-001a` sale `ok` con rama `feature/task-001a-primera`, y despues `start TASK-001` tambien: la rama con sufijo no la ocupa para `comprobar_id`), `estado::dueno::tests::el_arreglo_de_formato_1_es_el_mismo_en_todas_las_ordenes`, `ciclo::tests::liberar_una_tarea_de_la_016_dice_el_arreglo` y `estado::dueno::tests::anotacion_de_approve_hito_ida_y_vuelta`.

**Cambio de expectativa.** Las carpetas con menos de tres cifras (`TASK-1/`, `TASK-01/`, `task-7/`) dejan de leerse como tareas en la rama de estado y dejan de contar para el siguiente ID del alta: se anaden `TASK-1/tarea.md` y `TASK-01/tarea.md` a los rechazados de `estado::tareas::tests::rutas_de_tarea_md`, y se quitan las aserciones de `alta::es_tarea_md` (incluida `task-7/tarea.md` como valida) porque la funcion se borra. `lib.rs::start_con_id_mal_formado_es_uso` pierde la fila `TASK-001a` → `id-invalido`: ahora es un ID valido.

**Divergencias del plan.**
- El plan dejaba `git::es_id` como envoltorio y preveia sustituir las llamadas si se consideraba diluvio. Se sustituyen (commit aparte, e8fe8b7) para que el balance de funciones de produccion no suba: −2 (`alta::es_tarea_md`, `git::es_id`), +2 (`tarea::id_de_carpeta`, `estado::con_arreglo`). Con ello `hallazgos ronda --tarea`, que usaba `git::es_id`, acepta tambien IDs troceados.
- 4D-02: el plan pedia 1 test; son 2. `ciclo::con_rechazo` no tenia ningun test del arreglo y es privado, asi que el mutante "quitar la llamada en ciclo" solo se pone en rojo con un test en `ciclo`. El de toma lo cubre el existente `tests/toma.rs::c5_tareas_que_no_se_empiezan`.
- 4D-01 lleva dos commits (da70dd9 y e8fe8b7) en vez de uno.

**Verificacion.** `cargo fmt --all`, `cargo clippy -p tc2 --all-targets -- -D warnings` sin avisos y `cargo test --workspace` (target propio) en verde: 51 binarios, 871 ok, 0 fallidos, 13 ignorados, sin relanzamientos.

## Autorrevision

- 4D ronda 1 — e8fe8b7: usos buscados (`"formato-1"`, `tc2 actualizar`, `es_tarea_md`, `fn numero`, `es_id`, `id_valido`), 7 tests mutados
  - `es_id` vuelto a la regla sin sufijo → rojos `git::tests::ids_ramas_y_bases` y `tests/toma.rs::start_de_una_tarea_troceada` (`start uso motivo=id-invalido`)
  - `id_valido` sin `strip_suffix` (tras borrar `es_id`) → rojos `ids_ramas_y_bases` e `id_de_carpeta_con_la_regla_del_id`
  - `id_de_carpeta` sin `id_valido` (solo `!id.is_empty()`) → rojos `id_de_carpeta_con_la_regla_del_id` y `estado::tareas::tests::rutas_de_tarea_md`
  - `id_de_rama` acepta cualquier cola tras las cifras → rojo `id_de_las_ramas_de_tarea` en la fila `feature/task-012a-x`
  - `con_arreglo` sin efecto → rojos `el_arreglo_de_formato_1_es_el_mismo_en_todas_las_ordenes`, `liberar_una_tarea_de_la_016_dice_el_arreglo` y `rechazo_con_lo_que_sabe_la_operacion`
  - sin la llamada en `con_dueno` → rojo `rechazo_con_lo_que_sabe_la_operacion`; sin la de `ciclo::con_rechazo` → rojo `liberar_una_tarea_de_la_016_dice_el_arreglo`; sin la de `toma::rechazo_de_toma` → rojo `tests/toma.rs::c5_tareas_que_no_se_empiezan`
  - `leer` sin el caso `approve-hito` → rojo `anotacion_de_approve_hito_ida_y_vuelta` (ida y vuelta); `leer` aceptando un numero en cualquier orden → rojo el mismo (`start|4|7|ana`)
- rust-wasm-reviewer — 83866f4
- 4D menores — e29fcf9: usos buscados (numero, de_formato2, id_de_carpeta), 2 tests mutados (filtro de de_formato2 abierto y id_valido con 2 cifras: los dos en rojo)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T00:13:40Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T00:16:48Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T00:16:56Z | start | automatico | persona | 0.19.0 |
| 2026-11-26T01:24:44Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T02:37:41Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T01:24:44Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 36 | 29887 | 4789346 | 6570 | 0 | 4825839 | - | - |
| 2026-11-26T01:24:44Z | implementacion | agente:a6a8534aaf66724c1 | 180 | 365046 | 12198262 | 44301 | 11 | 12607789 | - | - |
| 2026-11-26T02:04:56Z | revision | agente:a303cd5cf67e699c0 | 108 | 182200 | 8019028 | 25494 | 15 | 8226830 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-11-26T02:07:40Z: ronda 1; commit revisado 784e7723743d96b53e86274fb32e86fd3ebe1544; commit verificado e29fcf980e0a0bd5a73d8eedac1e6705fa56be46; ficheros: crates/tc2/src/alta.rs; corregidos: MEN-1; pendientes: MEN-2

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 141 min
- Paso de la hora: 141 min reales frente a 60 estimados
- Cierre (finish): 1789 s, de 2026-11-26T02:07:52Z a 2026-11-26T02:37:41Z
