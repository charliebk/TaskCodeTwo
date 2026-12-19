---
formato: 2
id: "TASK-156"
titulo: "Regla 4D: Alta, importar y regeneracion del ROADMAP"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-156-regla-4d-alta-importar-y-regeneracion-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 24998431
tokens_revision: 23107256
creado: "2026-11-26"
actualizado: "2026-11-26"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

un ayudante de alta que comparten lib e importar, una función de transacción con ROADMAP en estado o roadmap, una política de config de base con aviso y los restos de seleccion/orden. (docs/auditoria-4d-2026-11-25.md, ola 6)

## Criterios de aceptacion
- [ ] 4D-18 (Duplicacion IMPORTANTE, crates/tc2/src/lib.rs:719) corregido y comprobado contra el informe: La secuencia del alta (ids_con_rama, renombrar y pendiente=no sin red, con_ocupados, con_commits, transacción, referencia_a_uso; unas 17-20 líneas) se repite en crates/tc2/src/importar/mod.rs:318-341. Pendiente anotado en TASK-149
- [ ] 4D-19 (Duplicacion IMPORTANTE, crates/tc2/src/importar/mod.rs:336) corregido y comprobado contra el informe: Que la transacción regenera el ROADMAP (personas, generador, Contexto con generador) se decide en cinco sitios: aquí, toma::Entorno::escribir (crates/tc2/src/toma/mod.rs:71-76), lib.rs:736-739, revision/mod.rs:267-269 y roadmap/mod.rs:526-528. Absorbe...
- [ ] 4D-20 (Duplicacion IMPORTANTE, crates/tc2/src/hallazgos/orden.rs:441) corregido y comprobado contra el informe: La política config de la base o el suelo con aviso config-de-base-no-leida está copiada en crates/tc2/src/revision/mod.rs:462-465 y seleccion/orden.rs:435-438 y :597-600, sin función propia junto a config::de_base y de_base_o_suelo
- [ ] 4D-21 (Diluvio MENOR, crates/tc2/src/seleccion/orden.rs:485) corregido y comprobado contra el informe: Caso A5-10, abierto. tabla_ilegible reescrito en línea (frente a :237-240), los dos cierres de error iguales (:411-417 y :563-569) y las tres lecturas con tope

## Resultado

Ola 6 de la auditoria 4D: alta, importar y regeneracion del ROADMAP. Un commit por ID.

| ID | Commit | Que queda |
|---|---|---|
| 4D-19 | 60fcddb | `roadmap::transaccion_con_roadmap(g, dir, catalogo, op) -> Informe` en `roadmap/mod.rs` (personas, `generador`, `Contexto::nuevo(.., Some(..))` y `estado::transaccion`). Sustituye a las cinco copias: `toma::Entorno::escribir` (borrada: se mueve a `roadmap`; sus 10 llamadas en `toma`, `plan` y `ciclo` llaman a la funcion nueva), `lib.rs` (alta), `importar/mod.rs`, `revision/mod.rs` y `roadmap::escribir_en`. En `revision` las tres transacciones (`Revisar` y las dos de `guardar_informe`) pasan por un cierre `escribir` que la llama; `guardar_informe` recibe ese cierre en vez del `Contexto`. Parte de A8-09: los tres `asignado=` a mano de `revision/mod.rs` (sondeo, transaccion de `Revisar` y `guardar_informe`) pasan por `estado::con_dueno` |
| 4D-18 | a5da3b3 | `alta::ocupados_de(g, dir, orden) -> Result<BTreeSet<u32>, Informe>` en `alta.rs` (`ids_con_rama`, renombrado a `orden` y `pendiente=no` sin red). Sustituye a los dos bloques de `lib.rs` (`orden_new`) e `importar/mod.rs` (`importar_en`); el resto comun queda en una llamada a cada funcion (`ocupados_de` y `transaccion_con_roadmap`) mas `renombrado` y `referencia_a_uso`; el simulado de importar, el `id=` del alta y el plan de importar siguen en cada orden |
| 4D-20 | af5c088 | `config::de_base_o_suelo_con_aviso(git, dir, avisos) -> Config` en `config/mod.rs`, junto a `de_base_o_suelo` (que se queda: rechaza salvo sin base o sin config, otra politica). Sustituye a las cuatro copias: `hallazgos/orden.rs` (`origen_y_config`), `revision/mod.rs` (`seleccion_de`) y `seleccion/orden.rs` (`paso` de `revisoras` y `paso_seleccion`). El aviso se anade en el mismo punto: el orden de `avisos` no cambia |
| 4D-21 | f7e1017 | `seleccion/orden.rs`: `tabla_ilegible` tambien en el error de `seleccionar` de `revisoras` (antes reescrito en linea); los cierres `fallo_lectura` y `error` pasan a `no_se_lee(comando, ruta, error)`; las tres lecturas con tope (`--rutas` de `revisoras`, `--tarea-fichero` y `--rutas` de `seleccion`) a `leer_con_tope(comando, ruta)`. Las tres eran la misma operacion (mismo tope, `lossy` y mismos mensajes) |

Tests nuevos: `tests/roadmap.rs::la_transaccion_con_roadmap_lo_publica_en_el_mismo_commit` (4D-19), `tests/alta.rs::ocupados_de_sin_red_da_pendiente_no_con_la_orden` (4D-18) y `tests/config.rs::de_base_o_suelo_con_aviso_sin_base_da_el_suelo_y_el_aviso` (4D-20). 4D-21 sin test nuevo (las salidas no cambian; lo cubren los de `seleccion` y `revisoras`, comprobado con un mutante).

Balance de funciones de produccion: +5 (`transaccion_con_roadmap`, `ocupados_de`, `de_base_o_suelo_con_aviso`, `no_se_lee`, `leer_con_tope`), −1 (`toma::Entorno::escribir`): +4. Recuento de `fn` en `crates/tc2/src` con `git grep`: 2398 en 5fc860a, 2402 en f7e1017. Las cinco son las que pide el plan y cada una sustituye a 2-5 copias (las de 4D-21 sustituyen dos cierres locales, que no contaban como `fn`); ninguna es un envoltorio de una sola llamada. Tests: +3.

Comprobacion final con `git grep` en `crates/`:
- `roadmap::personas(` + `generador(` + `Contexto::nuevo(.., Some(..))`: solo en `transaccion_con_roadmap`; queda `tests/estado_concurrencia.rs:54-56`, que envuelve el generador real en uno instrumentado para contar llamadas (otro concepto: prueba de concurrencia).
- `ids_con_rama(` + `pendiente=no`: solo en `ocupados_de` (y el test de `tests/alta.rs:238`). `estado::como_orden` (`estado/transaccion.rs:222`) tambien pone `pendiente=no` a un `sinred`, pero sobre el informe de la transaccion de las ordenes con `id=` y solo si no lo lleva: otro concepto.
- `config-de-base-no-leida` con `Config::suelo()`: solo en `de_base_o_suelo_con_aviso`. Los otros `config::de_base(` (`doctor/entorno.rs:92`, `doctor/recursos.rs:122`, `identidad.rs:402`, `revision/mod.rs:259` para `revisor_id`, `seleccion/orden.rs:157` para las revisoras de config) no caen al suelo con aviso: otras politicas.
- `seleccion/orden.rs`: `TABLA_ILEGIBLE` solo en `tabla_ilegible`, `texto_con_tope_lossy(Path::new` solo en `leer_con_tope`, ningun cierre `fallo_lectura` ni `error`.

**Divergencias del plan.**
- 4D-19: el plan dice que `toma::Entorno::escribir` «pasa a llamarla» y, en Reutilizacion, que «se mueve a roadmap». Se movio (borrada en `toma`), porque dejarla seria un envoltorio de una sola llamada (Regla 4D, Diluvio); sus 10 llamadas pasan `e.git, e.dir, e.catalogo` a `roadmap::transaccion_con_roadmap`.
- 4D-19: la firma del plan (`g, dir, catalogo, op`) calcula las personas dentro. Por eso `roadmap::escribir_en` lee la lista de personas dos veces (una para el aviso `personas-ilegibles`, otra dentro de la transaccion) y `review` la lee en cada una de sus hasta tres transacciones, en vez de una vez por orden. Coste: una lectura de `origin/develop` mas por transaccion; la salida no cambia.
- 4D-19 (A8-09): `estado::con_dueno` pone `asignado=` solo en un rechazo `de-otra-persona`; en `revision` el login de `dueno` solo existe en ese caso (lo guarda `tarea_propia`), asi que `asignado=` no cambia. Ademas `con_dueno` anade `arreglo=tc2 actualizar` a un rechazo `formato-1` de `review`, como en las demas ordenes con dueno: es un cambio de salida pequeno y buscado (antes `review` no lo decia).
- 4D-21: `lectura::no_se_lee` (`lectura.rs:32`) es parecida a la `no_se_lee` local, pero anade la clave `ruta=` a la linea y usa el texto comun, no el de `seleccion`; usarla cambiaria la salida de `revisoras` y `seleccion`. Se deja la local y se anota como candidata a unificar en otra ola.

**Verificacion.** `cargo fmt --all`, `cargo clippy -p tc2 --all-targets -- -D warnings` sin avisos y `cargo test --workspace --no-fail-fast` (target propio en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-156\target`) en verde sobre f7e1017: 51 binarios, 889 ok, 0 fallidos, 13 ignorados, sin relanzamientos por intermitencia. Antes de cada commit pasaron los tests afectados (4D-19: `--lib`, `toma`, `revision`, `roadmap`, `importar`, `alta`, `plan`, `ciclo`, `aprobar`, `liberar`; 4D-18: `alta`, `importar`; 4D-20: `--lib`, `config`, `hallazgos`, `seleccion`, `revisoras`, `revision`; 4D-21: `--lib`, `seleccion`, `revisoras`).

## Autorrevision

- 4D — f7e1017: helper buscado, usos buscados, criterios citados, 4 tests mutados
  - 4D-19: `transaccion_con_roadmap` con generador `None` → rojo `tests/roadmap.rs::la_transaccion_con_roadmap_lo_publica_en_el_mismo_commit` (el commit solo toca `notas/a.md`)
  - 4D-18: `ocupados_de` sin `pendiente=no` → rojo `tests/alta.rs::ocupados_de_sin_red_da_pendiente_no_con_la_orden`
  - 4D-20: `de_base_o_suelo_con_aviso` sin anadir el aviso → rojo `tests/config.rs::de_base_o_suelo_con_aviso_sin_base_da_el_suelo_y_el_aviso`
  - 4D-21: `leer_con_tope` devolviendo texto vacio → rojo `tests/seleccion.rs::diez_tareas_de_taskcodetwo` (test existente; confirma la cobertura sin test nuevo)
- rust-wasm-reviewer — cb2163f
- rust-wasm-reviewer — df6d10d
- 4D ronda 1 — df6d10d: usos buscados (fn no_se_lee, fn fallo_io y el informe NO_SE_LEE en todo crates/tc2/src; con_dueno en review), tests mutados por el corrector (con_dueno quitado en review, tope de fichero ignorado)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T15:09:26Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T15:10:01Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T15:10:04Z | start | automatico | persona | 0.19.0 |
| 2026-11-26T16:27:00Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T18:13:31Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T19:02:05Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T16:27:00Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 26 | 11049 | 6813188 | 6928 | 0 | 6831191 | - | - |
| 2026-11-26T16:27:00Z | implementacion | agente:ada8be70ace485a25 | 210 | 222038 | 17892843 | 52149 | 14 | 18167240 | - | - |
| 2026-11-26T17:26:00Z | revision | agente:a747828452cf99d8e | 116 | 187954 | 8960966 | 26343 | 4 | 9175379 | 1 | rust-wasm-reviewer |
| 2026-11-26T18:39:09Z | revision | agente:ad083927916400a75 | 60 | 438244 | 3312466 | 19463 | 7 | 3770233 | 2 | rust-wasm-reviewer |
| 2026-11-26T18:39:09Z | revision | agente:a4b236adcd6e03f8e | 152 | 343379 | 9780923 | 37190 | 4 | 10161644 | - | - |

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 232 min
- Paso de la hora: 232 min reales frente a 55 estimados
- Cierre (finish): 1374 s, de 2026-11-26T18:39:11Z a 2026-11-26T19:02:05Z
