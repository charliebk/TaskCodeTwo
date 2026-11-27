# Informe de revision — TASK-162 (ronda 1)

- Commit revisado: a6b575ad32dc255d9de6938591edea310e0cc546
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/tablero.rs:239 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/doctor/recursos.rs:96 | implementacion |
| MEN-3 | MENOR | abierto | crates/tc2/src/plan/aprobar.rs:336 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. Los cinco hallazgos de la auditoria (4D-59 a 4D-63) quedan
resueltos en el codigo y los tests nuevos mueren todos ante su mutante.

### MENOR-1 — Lineas tocadas por 4D-62/4D-63 que ningun test ejerce (tres mutantes vivos)
- Donde: crates/tc2/src/tablero.rs:239 (tambien crates/tc2/src/seleccion/tabla.rs:265 y crates/tc2/src/plan/operacion.rs:228)
- Que pasa: el diff reescribe tres lineas cuya proteccion no tiene test que la rompa. La condicion ya existia antes del diff (no es una regresion), pero el diff las toca y la autorrevision no las muto.
  1. `tablero.rs:239`, `ABIERTOS.contains(&e)` en `ya_no_tuyas` (antes `ciclo::operacion::ABIERTAS`): sustituida por `true`, siguen verdes `cargo test -p tc2 --lib tablero` (9) y `--test tablero` (6). Una tarea cerrada con worktree vivo de otra persona saldria como "ya no es tuya".
  2. `seleccion/tabla.rs:265`, `Carril::desde(&carril).is_none()` en `modelo` (antes `!CARRILES.contains`): sustituida por `false && ...`, sigue verde `cargo test -p tc2 --lib` entero (459). El mensaje `carril desconocido` no lo prueba ningun test; el test nuevo de 4D-63 solo ejerce `atomo_valido`.
  3. `plan/operacion.rs:228`, `.rev()` en `modo_congelado`: quitado, sigue verde la lib entera (459). `modo_de_la_ultima_fila_plan` usa filas `plan/automatico`, `start`, `plan/raro`: la ultima valida y la primera valida coinciden, asi que no distingue "la ultima" de "la primera".
- Reproduccion: en el clon, mutante a mutante, `cargo test -p tc2 --lib` (o el filtro/fichero indicado) con la salida `test result: ok` en los tres. Control: quitar `.rev()` de `Cuerpo::ultima_fecha` pone en rojo `ultima_fecha_de_las_transiciones` y `transiciones_por_cabecera_y_fecha_estricta`.
- Impacto: una regresion futura en esas tres condiciones pasaria la suite. No cambia el comportamiento actual.
- Sugerencia: un caso por mutante. Una tarea cerrada con worktree ajeno en `ya_no_tuyas`; una fila de `tabla-modelo` con carril desconocido que debe dar `Err`; en `modo_congelado`, dos filas `plan` validas con modos distintos (gana la ultima). Es aceptable dejarlo `aceptado` por ser anterior al diff.

### MENOR-2 — El predicado "tarea cerrada" sigue escrito a mano en dos sitios, con `CERRADOS` ya creado
- Donde: crates/tc2/src/doctor/recursos.rs:96 (y crates/tc2/src/plan/aprobar.rs:336)
- Que pasa: `cuenta_la_tarea` (`estado != TERMINADA && estado != DESCARTADA`) y la clausura `abierta` de `del_hito` repiten `!CERRADOS.contains(..)`. La tarea fusiona `estimacion::CERRADOS` en `tarea::CERRADOS` y crea `ABIERTOS`, pero estos dos sitios no la usan. El implementador los cita en `## Resultado` ("Visto fuera del plan") y los deja.
- Reproduccion: `git grep -nE "!= TERMINADA && .* != DESCARTADA" -- crates` da los dos sitios. Hoy coinciden con `CERRADOS`; si `CERRADOS` ganara un estado, estos dos lo tratarian como abierto, y `estados_salen_de_sus_constantes` no los vigila.
- Impacto: ninguno hoy. Es la misma clase de duplicacion que la tarea quiere cerrar, en dos sitios que el hallazgo 4D-62 no cita (solo habla de nombres de estado, que aqui ya salen de las constantes).
- Sugerencia: `!CERRADOS.contains(&estado)` en ambos (dos lineas). Lo clasifico MENOR y no IMPORTANTE porque no redefine nombres de estado, queda fuera de los sitios de 4D-62 y no diverge hoy; si quien coordina lo considera duplicacion real segun la Regla 4D, sube a IMPORTANTE.

## Regla 4D

- Duplicacion: MEN-2
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (los tests nuevos mueren ante su mutante; los mutantes vivos de MEN-1 son de tests anteriores al diff)

## Alcance

Los 32 ficheros `.rs` del diff de la peticion (patron `**/*.rs`), mas `tests/comun/mod.rs` y `tests/estimacion.rs`. Sin cambios de firma `#[wasm_bindgen]` ni de tipos que crucen el limite JS-WASM: el diff no toca ninguna superficie exportada a WebAssembly (`tc2` es un CLI nativo). Los cambios de API publica son internos (`tc2::fecha::segundos_de` pasa a `pub`, `tarea::{FilaTransicion, ABIERTOS, CERRADOS, estados}` nuevas, `Eventos::instantes`).

## Reproduccion

- Clon: `C:\Users\nullcad2025\AppData\Local\pruebas-claude\TaskCodeTwo\task-162-r1\clon`, rama `fix/task-162-regla-4d-tablas-markdown-eventos-y-estad`, HEAD `0c9cd22` (solo anade la peticion sobre `a6b575a`; el codigo es el del commit revisado). `CARGO_TARGET_DIR` propio en la misma carpeta. Mutantes aplicados solo en el clon y revertidos con `git checkout`. El repo original no se toco salvo este informe.
- Build: `cargo test --workspace --no-fail-fast` compila sin errores. Objetivo `wasm32`: no aplica (sin codigo WASM en el diff).
- `cargo fmt --all --check`: limpio. `cargo clippy --workspace --all-targets --locked -- -D warnings`: limpio.
- Suite (una sola pasada, `cargo test --workspace --no-fail-fast`): 51 resultados de test, **921 pasan, 0 fallan, 13 ignorados**. Coincide con el recuento de la autorrevision.
- Candidatos 4D de la peticion:
  - `segundos_de`: la copia de `estimacion::real` ya no existe; solo queda `crate::fecha::segundos_de` (`fecha.rs:20`) y sus usos (`real.rs`, `cuerpo.rs`, tests de integracion) apuntan alli. `ms_de_iso` queda para el ISO ajeno (`inventario.rs:673`, `app_github.rs:257`).
  - `celdas`/`tabla`/`celda`: `git grep` de `split('|')`, `trim_matches('|')`, `strip_prefix('|')` y `split(" | ")` en `crates` y `xtask` deja `tabla_md::celdas` como unico partidor de celdas de tabla. Restan `alta.rs:611`, `ciclo/liberar.rs:349` y `tests/comun/ops.rs:131` (anotaciones `a|b|c`, no tablas) y `tablero.rs:838-839` (test, divergencia 2 del implementador: el ROADMAP escapa `\|`). `roadmap/generar.rs:159 celda`, `hallazgos/mod.rs:1176 celdas` y `seleccion/mod.rs:970 celdas` son escritores o ayudantes de test, no lectores.
  - `instantes` ~ `instante` (`distribucion/fecha.rs:16`): nombre parecido, otra cosa (el reloj).
  - Lector de `## Transiciones`: unico `Cuerpo::transiciones`; `en_pausa`, `ultima_fecha`, `eventos` y `modo_congelado` lo usan. `anadir_transicion` (`cuerpo.rs:194`) solo escribe.
  - Lista de eventos: solo `Eventos::instantes`; `real` y `progreso::calculo::calcular` la usan.
  - Estados: ningun `const` de nombre de estado fuera de `tarea/modelo.rs`; el barrido de literales en produccion (hasta `#[cfg(test)]` de cada fichero) solo deja rotulos (`estado/tareas.rs:122-123`, `roadmap/generar.rs:102,113,336-337`, `roadmap/mermaid.rs:23,25`). `"riesgo-alto"` y compania solo en `carril.rs`.
- Datos reales: de las 158 `tarea.md` del repo, las 53 sin cabecera `fecha` son planificadas sin filas de transicion; todas las que tienen filas llevan cabecera, asi que la lectura por cabecera (divergencia 3 del implementador) no pierde filas reales.
- Mutantes propios (fichero o filtro concreto, no la suite entera):
  1. `Cuerpo::ultima_fecha` sin `.rev()`: ROJO (`ultima_fecha_de_las_transiciones`, `transiciones_por_cabecera_y_fecha_estricta`).
  2. `modo_congelado` sin `.rev()`: VERDE en toda la lib (459), vivo (MEN-1.3).
  3. `Carril::desde(..).is_none()` de `seleccion::tabla::modelo` anulado: VERDE en toda la lib (459), vivo (MEN-1.2).
  4. `ABIERTOS.contains` de `tablero::ya_no_tuyas` anulado: VERDE en `--lib tablero` y `--test tablero`, vivo (MEN-1.1).
  5. `roadmap::generar` con `&[EN_CURSO]` en vez de `&[EN_REVISION]` en el grupo "En revision": ROJO (2 tests de `--lib roadmap`).
  Las ocho mutaciones de la autorrevision (M1-M8) no se repitieron; las cinco anteriores son adicionales.

## Revisado sin hallazgos

- `tabla_md.rs`: `celdas` conserva el recorte de la version anterior (incluida la rareza `||` que ya documenta su test); `tabla` y `celda` son el movimiento literal con celdas prestadas, sin copias nuevas.
- `Cuerpo::transiciones` y los cuatro llamadores: misma semantica que antes salvo la fecha estricta (intencion declarada de 4D-59) y la lectura por cabecera; sin `unwrap`, `expect` ni indexado nuevos.
- `Eventos::instantes`: mismo orden y deduplicado que las dos copias que sustituye; `calcular` conserva su `retain(<= ahora)`.
- Constantes de estado, `ABIERTOS` y `CERRADOS`: partición exacta de `ESTADOS` (test nuevo, y mutante M7 de la autorrevision); reexportaciones y borrados de copias sin alias de compatibilidad ni importaciones sin uso (clippy limpio).
- `EMPEZABLES` y `PLANIFICABLES`, y `EMPEZADA` y `solape::ESTADOS`, tienen el mismo contenido pero responden a reglas distintas (D1 de TASK-033, plan, D2a de TASK-082); no los marco como duplicacion.
- `tablero.rs` (claves de `grupos` y del `match`), `roadmap/generar.rs`, `grafo.rs`, `toma`, `revision`, `plan`, `ciclo`: sin cambios de comportamiento.

## Lecturas fuera del contexto permitido

- `docs/auditoria-4d-2026-11-25.md` (lineas de 4D-59 a 4D-63 y la Ola 12): para saber si los dos predicados de MEN-2 estaban en el alcance del hallazgo 4D-62.
- `crates/tc2/src/carril.rs`, `crates/tc2/src/hallazgos/mod.rs`, `crates/tc2/src/seleccion/mod.rs`, `crates/tc2/src/inventario.rs`, `crates/tc2/src/plataforma/app_github.rs` y `crates/distribucion/src/fecha.rs` (solo `git grep` y lineas citadas): para descartar duplicados de los candidatos 4D.
- `tareas/*/tarea.md` del clon (solo la primera fila de tabla de `## Transiciones`): para comprobar que la lectura por cabecera no pierde filas reales.

## Nota del orquestador

MEN-3 es la segunda ubicacion de MEN-2 (`plan/aprobar.rs:336`), separada en su propia fila para que cada MENOR cite un solo fichero. MEN-1 se acepta: son tres lineas cuyos huecos de test ya existian antes del diff; se anotan para la ola de tests que no prueban.
