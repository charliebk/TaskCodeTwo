---
formato: 2
id: "TASK-212a"
titulo: "catálogo y modelo (120 min) (parte a de TASK-212)"
tipo: "feature"
sprint: 9
etiquetas: ["migracion", "cli"]
complejidad: "alta"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-212-actualizar-conserva-todo-y-demuestra-que"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2568612
tokens_implementacion: 23381686
tokens_revision: 7227295
creado: "2026-12-17"
actualizado: "2026-12-18"
dependencias: ["TASK-211"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

`migrar/legado.rs` con las filas 1-85 y la regla por defecto; `Destino::Legado`; `Tarea.legado` con lectura y escritura; unificar los sitios 4D listados; los textos «en legado» (`config/validar.rs:188`, `config/mod.rs:468`). Se entrega sola: `desde_v1` deja de perder nada. Tests: los dos primeros de C1.

Objetivo de la tarea entera:

> Implementa la tabla de la TASK-211: tc2 actualizar traduce cada dato de la 0.16/0.2x a su equivalente de la 2.0 y lo que la 2.0 no usa lo guarda legible (bloque legado en el frontmatter de formato 2 y carpeta legado/ en la rama de estado taskcodetwo/tareas), y un informe demuestra campo a campo que no se pierde nada. Reutiliza migrar/formato2.rs, migrar/adopcion.rs y migrar/criterio.rs. Para un proyecto ya migrado (Topoplanet en la TASK-069a) recupera lo descartado desde el commit anterior a la migracion.

## Criterios de aceptacion

- [x] `migrar/legado.rs` es la unica tabla de destinos (filas 1-85 de la adenda TASK-211 de F1-12 y regla por defecto `legado motivo=no-inventariado`); `RETIRADAS` de `migrar.rs` y `Destino::Retirar` desaparecen, con test que recorre `CLAVES_V1` y `CLAVES_016` enteras
- [x] Una tarea 0.16 con las 22 claves fuera de su valor por defecto y una clave desconocida sale en formato 2 con `revision_codex`, `ultimo_commit_revisado` y la desconocida bajo `legado:` con su valor crudo, y tc2 la vuelve a leer y reescribir sin avisos ni cambios (test; mutacion: reponer `RETIRADAS` lo pone en rojo)
- [x] Toda clave de config de la 0.16 que no se renombra va a legado (`decision=legado` en el plan), nunca a la config de formato 2, con test

## Resultado

Implementado en 26737940 (filas 83-85 de la adenda TASK-211 de F1-12: METRICAS, registro-puertas y doctor-deploy; recuento 85 filas: 35 traducido, 43 legado, 3 regenerado, 4 del-proyecto) y 26711b8b (codigo). `cargo fmt`, `cargo clippy --workspace --all-targets -D warnings` y `cargo xtask verificar --perfil rapida` en verde.

- C1: `crates/tc2/src/migrar/legado.rs`, sin E/S: `FILAS` (1-85), `fila_tarea`/`fila_config`, regla por defecto `NO_INVENTARIADO`, `Destino { Renombrar, Conservar, Legado { inventariada } }`, `destino(clave)` y `de_v1(v1, estado)` como unico sitio que decide que claves del frontmatter van a legado (filas 25, 26, 33 y `estado` que no casa con la carpeta, fila 18). Desaparecen `RETIRADAS`, `RENOMBRADAS`, `Destino::Retirar` y `formato2::destino`. Tests `es_la_tabla_del_adr` (lee la tabla del ADR con `include_str!` y compara numero, patron y tipo de las 85 filas) y `recorre_claves_v1_y_claves_016_enteras`.
- C2: `Tarea` con campo privado `legado` y accesor; se escribe tras `base` como mapa en bloque (2 espacios) con el valor crudo; `legado` en `OPCIONALES` del lector de formato 2; `yaml::desanidar` rechaza otras formas con el error en la clave `legado`. Las desconocidas de la 0.16 van a `legado:`. `TareaV1.desconocidas` pasa a metodo sobre `entradas`. Test `tarea_016_sin_perder_nada` (22 claves fuera de su defecto via `adopcion::Uso`, desconocida multilinea con comentarios; relectura y reescritura byte a byte; parser YAML estandar) y `legado_se_lee_y_se_reescribe_igual` (ida y vuelta y 7 formas mal escritas rechazadas).
- C3: toda clave de config 0.16 no traducida sale con `decision=legado` (y `motivo=no-inventariado` si no tiene fila) y nunca entra en la config 2. Textos i18n `CLAVE_NO_ADMITIDA_016` y `ARREGLO_CLAVES_016` dicen «la traduce o la guarda en legado» (es y en). Test `config_016_que_no_se_traduce_va_a_legado`.
- Mutaciones (5, cada una en rojo y restaurada): reponer `RETIRADAS`; fila 26 como traducida; regla por defecto a `Conservar`; las de legado entran en la config 2; `legado` fuera de `OPCIONALES`.

Desviaciones: la fila 18 (`estado` que no casa con la carpeta va a `legado.estado`) se aplica ya en esta parte; cambian los hashes de las tareas convertidas y los recuentos del plan (`tests/actualizar_proyecto.rs`: 14 a 20). Contrato de salida: `claves-retiradas` pasa a `claves-legado` (linea por tarea y final); sin referencias en `docs/`.

Pendiente: los ficheros `legado/` en la rama de estado son de TASK-212b; hasta entonces los valores de config que van a legado solo se dejan fuera de la config 2. Un `legado:` escrito a mano con otra forma hace ilegible la tarea (error en la clave `legado`).

Revision ronda 1: rust-wasm-reviewer y code-quality-reviewer, ambas aprobada-con-correcciones, sin CRITICOS ni IMPORTANTES. Corregidos en 0f28d195: Rust MEN-1 (caso `legado:\n  x:y: 1\n` en `legado_se_lee_y_se_reescribe_igual`; desactivar la guarda separador/parser lo pone en rojo), calidad MEN-1 (celdas del ADR que citaban `migrar.rs:64`, `formato2.rs:19` y `modelo.rs:723`) y MEN-4 (citas `metricas.ts:129` y `fs/registro-puertas.ts:23`). Aceptados: Rust MEN-2 (`TareaV1::desconocidas()` solo lo usa `tests/tarea.rs`), calidad MEN-2 (los textos i18n prometen «en legado» antes de la 212b: 212a no sale sola, las cuatro partes se integran juntas) y MEN-3 (`es_la_tabla_del_adr` no compara ruta ni recuento; la ruta la cubre `config_016_que_no_se_traduce_va_a_legado`).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T22:44:19Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T22:53:54Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T22:53:55Z | start | automatico | persona | 0.22.0 |
| 2026-12-17T23:58:22Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T00:47:10Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T22:51:17Z | diseno | agente:aaae6bcde5e9136a7,a469e0be8ef5b3028,aee9f98f1c47b9c22,a6874907b7541de41 | 100 | 256384 | 2275029 | 37099 | 63 | 2568612 | - | - |
| 2026-12-17T23:58:22Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 16 | 89045 | 979973 | 5589 | 4 | 1074623 | - | - |
| 2026-12-17T23:58:22Z | implementacion | agente:afc5c9d11d3f052af | 206 | 275526 | 21952532 | 78799 | 38 | 22307063 | - | - |
| 2026-12-18T00:08:23Z | revision | agente:aa88ee8be7b9918a4 | 76 | 137760 | 4234261 | 19460 | 10 | 4391557 | 1 | rust-wasm-reviewer |
| 2026-12-18T00:08:23Z | revision | agente:ac11c52c58016e81a | 48 | 145523 | 2671711 | 18456 | 2 | 2835738 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 26711b8b
- code-quality-reviewer — 26711b8b
- 4D — 26711b8b: helper buscado (formato2::Destino, RETIRADAS, RENOMBRADAS, adopcion.rs valores por defecto, yaml::anidar), usos buscados (Destino::Retirar en migrar.rs y formato2.rs, desde_v1, desconocidas en tests/tarea.rs, CLAVES_016 en config/validar.rs:188 y config/mod.rs:468), criterios citados, 5 tests mutados
- 4D menores — 0f28d195: usos buscados (fn legado de modelo.rs, array malo del test, filas 25, 26, 33, 37, 83 y 84 del ADR), 1 test mutado

## Verificacion ligera

- 2026-12-18T00:10:03Z: ronda 1; commit revisado cb5b7fdf6e664d5bf375b09f8b26ffdf9b8cb93b; commit verificado 0f28d195fb6e68f448c1ea8dc60a830750610c79; ficheros: crates/tc2/src/tarea/modelo.rs, docs/adr/F1-12-actualizacion-entre-versiones.md; corregidos: MEN-1, MEN-4, MEN-1; pendientes: ninguno

## Duracion

- Estimada: 120 min
- Real (de la rama abierta al cierre con merge, sin pausas): 113 min
- Paso de la hora: 113 min reales frente a 120 estimados
- Cierre (finish): 2223 s, de 2026-12-18T00:10:07Z a 2026-12-18T00:47:10Z
