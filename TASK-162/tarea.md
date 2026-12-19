---
formato: 2
id: "TASK-162"
titulo: "Regla 4D: Tablas Markdown, eventos y estados"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-162-regla-4d-tablas-markdown-eventos-y-estad"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1735262
tokens_implementacion: 29435353
tokens_revision: 7527366
creado: "2026-11-26"
actualizado: "2026-11-27"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

un lector de celdas y de Transiciones, una lista de eventos que comparten progreso y estimación, y los estados y carriles desde tarea::ESTADOS y Carril. (docs/auditoria-4d-2026-11-25.md, ola 12)

## Criterios de aceptacion
- [ ] 4D-59 (Duplicacion IMPORTANTE, crates/tc2/src/tarea/cuerpo.rs:229) corregido y comprobado contra el informe: Divergente. La tabla de Transiciones se lee de dos formas: en_pausa y ultima_fecha por posición y con ms_de_iso laxo; estimacion::real::eventos (crates/tc2/src/estimacion/real.rs:132-191) por cabecera y con segundos_de estricto. La misma fila cuenta como...
- [ ] 4D-60 (Duplicacion IMPORTANTE, crates/tc2/src/estimacion/real.rs:133) corregido y comprobado contra el informe: El partido de celdas de una tabla Markdown está repetido en crates/tc2/src/seleccion/tabla.rs:139-144, con variantes en plan/operacion.rs:242 y doctor/capacidades.rs:668
- [ ] 4D-61 (Duplicacion IMPORTANTE, crates/tc2/src/progreso/calculo.rs:70) corregido y comprobado contra el informe: La lista de eventos (commits, coste y transiciones, ordenados y sin repetir) se decide aparte de crates/tc2/src/estimacion/real.rs:265-269
- [ ] 4D-62 (Duplicacion IMPORTANTE, crates/tc2/src/progreso/calculo.rs:21) corregido y comprobado contra el informe: Los nombres de estado se redefinen como constantes en varios sitios (aquí, crates/tc2/src/toma/operacion.rs:47, revision/operacion.rs:38, estimacion/historico.rs:23, grafo.rs:27-29, ciclo/liberar.rs:69) y como literales en roadmap/generar.rs:102-104,...
- [ ] 4D-63 (Duplicacion IMPORTANTE, crates/tc2/src/seleccion/tabla.rs:17) corregido y comprobado contra el informe: CARRILES escrito a mano otra vez; la fuente es Carril::TODOS y Carril::nombre (crates/tc2/src/carril.rs:27-43)

## Resultado

Que se hizo, por ID, en el orden del plan (rutas relativas a `crates/tc2/`):

- **4D-60 — `3e50978`.** Nuevo modulo hoja `src/tabla_md.rs` (privado, `pub(crate)`)
  con `celdas(linea) -> Option<Vec<&str>>`, `tabla(texto) -> Vec<Vec<(&str, &str)>>`
  (la de `estimacion::real`, movida con las celdas prestadas) y `celda(fila, clave)`
  (tambien movida de `real.rs`). `estimacion/real.rs` pierde `tabla` y `celda`;
  `seleccion::tabla::filas` usa `celdas` y conserva su regla de saltar `Id` y el
  separador; el test `la_tabla_compilada_es_la_de_f1_13` de `doctor/capacidades.rs`
  usa `celdas` (indices -1, 9 celdas en vez de 11). Tests: `celdas_de_una_fila`
  (nuevo) y `tabla_por_cabecera` (sale de `fechas_exactas_y_tablas` de `real.rs`).
- **4D-59 — `4dd712c` y `51e43ca`.** `segundos_de` pasa de `estimacion::real` a
  `crate::fecha` (publica, junto a `instante`). En `tarea/cuerpo.rs`,
  `FilaTransicion<'a> { fecha: Option<i64>, fase: &'a str, modo: &'a str }`
  (reexportada en `tarea`) y `Cuerpo::transiciones()`, sobre `tabla_md::tabla` y
  `fecha::segundos_de`, en el orden del fichero. La usan `en_pausa` (todas las
  filas, tambien las sin fecha), `ultima_fecha` (ultima con fecha),
  `estimacion::real::eventos` (malas = `fecha.is_none()`; `## Coste` sigue con
  `tabla_md::tabla`) y `plan::operacion::modo_congelado`. Los tests de integracion
  `tests/comun/mod.rs` y `tests/estimacion.rs` (dos sitios) pasan a
  `tc2::fecha::segundos_de`. `ms_de_iso` queda para el ISO ajeno. Tests:
  `segundos_de_solo_la_forma_exacta` (sale de `real.rs`) y
  `transiciones_por_cabecera_y_fecha_estricta` (nuevo). `51e43ca` añade la
  cabecera a la tabla de prueba de `tablero::tests::inactivas_por_filas_y_commits_de_la_rama`
  (ver divergencias).
- **4D-61 — `75bb4d2`.** `Eventos::instantes()` en `estimacion/real.rs`; `real` y
  `progreso::calculo::calcular` (`ev.instantes()` + `retain(<= ahora)`) la usan.
  Test: `instantes_ordenados_sin_repetir`.
- **4D-62 — `9d32658`.** Constantes `PLANIFICADA`, `EN_DISENO`, `EN_CURSO`,
  `EN_REVISION`, `TERMINADA` y `DESCARTADA` en `tarea/modelo.rs`; `ESTADOS`,
  `ESTADOS_V1`, `ABIERTOS` (nuevo) y `CERRADOS` (nuevo) escritos con ellas y
  reexportados en `tarea`. Borradas las copias de `progreso/calculo.rs` (dos),
  `toma/operacion.rs` (`EN_CURSO`), `revision/operacion.rs` (`EN_REVISION` y su
  reexportacion en `revision`), `estimacion/historico.rs`, `grafo.rs` (tres),
  `ciclo/liberar.rs` y `plan/operacion.rs` (`EN_DISENO`). Fusionados
  `alta::ABIERTOS` y `ciclo::operacion::ABIERTAS` en `tarea::ABIERTOS` y
  `estimacion::CERRADOS` en `tarea::CERRADOS`. `EMPEZADA`, `EMPEZABLES`,
  `LIBERABLES`, `PLANIFICABLES`, `grafo::EN_MARCHA` y `solape::ESTADOS` se quedan,
  escritos con las constantes. Literales de produccion a constantes:
  `roadmap/generar.rs` (claves del `match` y `en_marcha`), `tablero.rs` (claves
  de `grupos` y del `match`) y `tarea/modelo.rs` (`descartada` del motivo y
  `planificada` de `Tarea::nueva`). Imports reapuntados (de `grafo::` y otras
  copias a `tarea::`) en `doctor/recursos.rs`, `estado/prueba.rs`,
  `estado/tareas.rs`, `plan/aprobar.rs`, `plan/guardar.rs`, `revision/guardar.rs`,
  `revision/mod.rs`, `progreso/linea.rs` (test), `ciclo/*`, `tablero.rs`.
  Test: `estados_salen_de_sus_constantes` (en `tarea/modelo.rs`, sale de
  `abiertos_son_los_estados_del_modelo_menos_los_de_cierre` de `alta.rs`).
- **4D-63 — `abc9ede`.** Se borra `seleccion::tabla::CARRILES`; `atomo_valido` y
  `modelo` usan `Carril::desde` y `Carril::TODOS.map(Carril::nombre)`.
  `fuera_del_vocabulario_es_error` ampliado: todo `Carril::TODOS` se acepta con
  `=` y `!=`.

**Divergencias con el plan:**

1. `celda` tambien se mueve a `tabla_md` (el plan nombraba dos funciones): sin
   moverla, `Cuerpo::transiciones` habria repetido la busqueda por cabecera de
   `real.rs`.
2. `tablero.rs:841-842` (`quien_del_roadmap`, test) **no** pasa a `celdas`: lo
   probe y `board_next_y_roadmap_dicen_lo_mismo` falla, porque el ROADMAP escapa
   `|` en los titulos como `\|` (`roadmap/generar.rs:159`) y `split(" | ")` lo
   respeta por casualidad, mientras que `celdas` (como la PoC) no. Hacer
   `celdas` consciente de `\|` cambiaria la lectura de Transiciones, Coste y ADR
   fuera del plan; se deja como estaba.
3. La lectura por cabecera (riesgo aceptado 2) dejo sin filas la tabla sin
   cabecera de `tablero::tests::inactivas_por_filas_y_commits_de_la_rama`; el
   commit `4dd712c` quedo con ese test en rojo (no lo detecte hasta correr todo
   `--lib` en 4D-62) y `51e43ca` añade la cabecera al dato de prueba, como la
   escribe el CLI. No se reescribio la historia (sin rebase interactivo).
4. `plan::operacion::EN_DISENO` se borra aunque el paso 4 no lo listaba: es otra
   copia del nombre de estado y la decision 3 manda todos los sitios de produccion.

**Visto fuera del plan (no se toca):**

- `doctor/recursos.rs:96` (`estado != TERMINADA && estado != DESCARTADA`) y
  `plan/aprobar.rs:336` (`e != TERMINADA && e != DESCARTADA`) son
  `!CERRADOS.contains(..)` escritos a mano; ya usan las constantes.
- `estado/tareas.rs:122-123` (`por_estado`) devuelve los motivos `"terminada"` y
  `"descartada"`: son codigos de salida que coinciden con el estado; se dejan
  como rotulos. Igual `roadmap/generar.rs:102,113` (texto y clase) y
  `:336-337` (clases de Mermaid).
- `celdas` no entiende `\|`; si algun dia una celda de Transiciones o Coste
  lleva `|`, se partira mal (hoy ningun escritor lo pone).

**Comprobacion con `git grep` al terminar (src, tests y xtask):** el unico
partido de celdas de tabla es `tabla_md::celdas` (quedan las anotaciones `a|b|c`
de `ciclo/liberar.rs:349`, `tests/comun/ops.rs:131` y `alta.rs:611`, que el plan
excluye, y el test de `tablero.rs:838` de la divergencia 2); el unico lector de
`
- rust-wasm-reviewer — ca0b3c1
- 4D menores — 0281794: usos buscados (`!= TERMINADA && .* != DESCARTADA` en crates: los dos sitios), 0 tests mutados (sustitucion por CERRADOS; los tests de doctor::recursos y plan::aprobar siguen en verde)

## Transiciones` es `Cuerpo::transiciones` (`anadir_transicion` escribe); la
lista de eventos solo en `Eventos::instantes`; ningun `const` de nombre de estado
fuera de `tarea/modelo.rs`; ningun literal de estado en produccion salvo los
rotulos citados; `"riesgo-alto"` solo en `carril.rs`.

**Suite:** `cargo fmt --all` sin cambios, `cargo clippy --workspace --all-targets
-- -D warnings` limpio y `cargo test --workspace --no-fail-fast` (target propio):
921 pasan, 0 fallan, 13 ignorados, 51 binarios de test; sin fallos intermitentes
ni relanzamientos.

## Autorrevision

- 4D — abc9ede: helper buscado, usos buscados, criterios citados, 8 tests mutados
  - M1 (4D-60): quitar el `trim` de cada celda en `tabla_md::celdas`. ROJO:
    `celdas_de_una_fila`, `tabla_por_cabecera`, `las_tablas_del_adr_se_leen`,
    `fuera_del_vocabulario_es_error` y `la_tabla_compilada_es_la_de_f1_13`.
    Restaurado.
  - M2 (4D-60): `skip(2)` por `skip(1)` en `tabla_md::tabla`. ROJO:
    `tabla_por_cabecera` y `eventos_del_cuerpo`. Restaurado.
  - M3 (4D-59): quitar `b.len() == 20 &&` en `fecha::segundos_de`. ROJO:
    `segundos_de_solo_la_forma_exacta`. Restaurado.
  - M4 (4D-59): `ms_de_iso` en vez de `segundos_de` en `Cuerpo::transiciones`.
    ROJO: `transiciones_por_cabecera_y_fecha_estricta`. Restaurado.
  - M5 (4D-59): fase por posicion (`f.get(1)`) en `Cuerpo::transiciones`. Con la
    primera version del test (fase en la columna 1) sobrevivio; reordene las
    columnas del dato (`modo | fecha | fase`) y quedo ROJO:
    `transiciones_por_cabecera_y_fecha_estricta`. Restaurado.
  - M6 (4D-61): quitar `dedup()` en `Eventos::instantes`. ROJO:
    `instantes_ordenados_sin_repetir`. Restaurado.
  - M7 (4D-62): quitar `EN_REVISION` de `ABIERTOS`. ROJO:
    `estados_salen_de_sus_constantes`. Restaurado.
  - M8 (4D-63): `Self::TODOS[..3]` en `Carril::desde`. ROJO:
    `fuera_del_vocabulario_es_error` y `las_tablas_del_adr_se_leen`. Restaurado.
  - Antes de crear `tabla_md`, `FilaTransicion`, `transiciones`, `instantes` y
    las constantes se busco con `git grep` (no existian; `tabla`, `celda` y
    `segundos_de` se movieron, no se reescribieron). Sin alias de compatibilidad
    ni envoltorios de una llamada: salen `estimacion::real::{tabla, segundos_de}`,
    `grafo::{PLANIFICADA, TERMINADA, DESCARTADA}`, `revision::EN_REVISION`,
    `progreso::calculo::{EN_CURSO, EN_REVISION}`, `toma::operacion::EN_CURSO`,
    `plan::operacion::EN_DISENO` y `ciclo::operacion::ABIERTAS`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T12:26:01Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T12:35:35Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T12:35:37Z | start | automatico | persona | 0.19.0 |
| 2026-11-27T13:51:51Z | review | automatico | persona | 0.19.0 |
| 2026-11-27T15:25:49Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T12:35:34Z | diseno | agente:a761a658a945ad332 | 50 | 98081 | 1610608 | 26523 | 45 | 1735262 | - | - |
| 2026-11-27T13:51:51Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 24 | 13111 | 9525778 | 3994 | 0 | 9542907 | - | - |
| 2026-11-27T13:51:51Z | implementacion | agente:a9ceaac4e2e8511f2 | 216 | 759359 | 19064130 | 68741 | 17 | 19892446 | - | - |
| 2026-11-27T14:43:17Z | revision | agente:ade6dbdcd3f625e6c | 92 | 192402 | 7306541 | 28331 | 5 | 7527366 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-11-27T14:45:03Z: ronda 1; commit revisado a6b575ad32dc255d9de6938591edea310e0cc546; commit verificado 0281794762013b975bd3a99229c2cc9c6c7d9498; ficheros: crates/tc2/src/doctor/recursos.rs, crates/tc2/src/plan/aprobar.rs; corregidos: MEN-2, MEN-3; pendientes: MEN-1

## Duracion

- Estimada: 70 min
- Real (de la rama abierta al cierre con merge, sin pausas): 170 min
- Paso de la hora: 170 min reales frente a 70 estimados
- Cierre (finish): 2436 s, de 2026-11-27T14:45:13Z a 2026-11-27T15:25:49Z
