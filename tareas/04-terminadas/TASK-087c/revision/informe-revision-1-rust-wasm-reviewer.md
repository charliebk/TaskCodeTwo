# Informe de revision — TASK-087c (ronda 1)

- Commit revisado: 8403615e8560f0dd5773e8b12a15a5b49fe772fe
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/lote/mod.rs:388 | implementacion |

### MEN-1 — Ningun test fija que la puerta de parada va antes del recorrido del primer padre

El plan promete que la puerta (`parada_pendiente` sin `--reanudar` → `motivo=parado`) va antes de
`primer_padre::integradas`. El codigo lo cumple (mod.rs:388-399, antes de `commit_de` e `integradas`),
pero ninguna prueba lo exige. Mutacion: mover el bloque de la puerta justo despues del `match` de
`integradas` (y antes de `let reservadas`) deja verdes los 21 tests de `lote::` de la lib y los 3
tests nuevos de `tests/lote.rs`. Lo que cambiaria: en un lote parado con un commit ajeno en
`lote/<nombre>`, la respuesta pasaria de `motivo=parado` a `lote-con-commits-ajenos`, y el recorrido
(coste de git por llamada) se haria antes de decidir. No hay perdida de datos ni estado corrupto; por
eso MENOR. Arreglo barato si se quiere: un caso de `parado_no_avanza_sin_reanudar` con un commit
ajeno empujado a `lote/noche` que siga dando `parado`.

Resto de lo mirado, sin hallazgos: ver `## Revisado sin hallazgos`.

## Regla 4D

- Duplicacion: cumple (`punta_de` extrae la busqueda que estaba en linea en `integrar` y la
  comparten `integrar` y la reconciliacion; `de_parada` se usa en `parada_pendiente` y en `Anotar`;
  los candidatos `que_progreso`/`QueProgreso` e `integradas_con` son nombres parecidos, no copias)
- Desviacion: cumple (sin firma `#[wasm_bindgen]`; solo cambian `integradas` y `que_progreso`, internas, y `Pedido` gana `reanudar`)
- Diluvio: cumple (un campo, un evento, una funcion; sin trait ni modulo nuevo)
- Disfraz: cumple (todos los tests aserten y la mutacion los pone en rojo salvo la posicion de la puerta, MEN-1)

## Alcance

Ficheros del diff que casan con los patrones: `crates/tc2/src/i18n/catalogo/lote.rs`,
`crates/tc2/src/lote/diario.rs`, `crates/tc2/src/lote/mod.rs`, `crates/tc2/src/lote/primer_padre.rs`,
`crates/tc2/tests/lote.rs`. Sin `#[wasm_bindgen]` ni tipos que crucen el limite JS-WASM; no hay
`Cargo.toml` ni `Cargo.lock` en el diff. El crate es una CLI nativa.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-087c-r1`, rama
  `feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in`, HEAD 142ab368 (peticion sobre 8403615e),
  `CARGO_TARGET_DIR` dentro del clon. Repo original sin tocar.
- `cargo test -p tc2 --lib -- lote progreso`: 49 passed, 0 failed.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio. `cargo fmt --check`: limpio.
- `cargo test -p tc2 --test lote`: 7 passed (272 s).
- No se compilo a wasm32: el diff no toca nada del limite ni del crate WASM.
- Mutaciones (todas restauradas con `git checkout`), resultado de los tests de C1-C3:
  - `parada_pendiente` siempre `None`: rojo (2 tests de la lib).
  - `parada_pendiente` con el primer evento en vez del ultimo (quitar `.rev()`): rojo (`parada_pendiente`).
  - `Anotar` deduplicando como antes (evento+id sin la regla de parada/reanudado): rojo (`anotar_parada_tras_reanudado`).
  - `que_progreso` ignorando `reanudado`: rojo (`que_progreso_tras_cada_paso`).
  - Reconciliar sin comparar con la punta en `origin`: rojo (`segundo_padre_distinto_de_origin_sigue_ajeno`).
  - No reconciliar nunca: rojo (`merge_sin_diario_se_reconcilia`).
  - Quitar `anotar(PARADA)` de `apartar_o_parar`: rojo (2 de los 3 tests de integracion).
  - No anotar `reanudado`: rojo (`reanudar_sin_repetir`).
  - No anotar las reconciliadas en `paso()`: rojo (`corte_tras_merge_se_reconcilia`).
  - Mover la puerta de parada detras del recorrido del primer padre: VERDE (MEN-1).

## Revisado sin hallazgos

- Puerta de parada: va tras la guarda del manifiesto y antes de `commit_de`/`integradas`; no anota
  nada, devuelve etapa `parar` (por eso `que_progreso` borra el progreso huerfano, comprobado en
  `parado_no_avanza_sin_reanudar` con progreso escrito a mano y dos relanzamientos) y no integra ni
  toca el diario. Con el PR final abierto no se aplica (`abierto` es `None`).
- `--reanudar`: anota un `reanudado` y sigue en la misma llamada; el diario del arranque se usa para
  integradas y apartadas, asi que no se repite ninguna (`reanudar_sin_repetir`: cada tarea una vez en
  `ci.integradas` y trailers; un solo `reanudado` aunque `--reanudar` se pase en todas las llamadas
  siguientes, porque entonces ya no hay parada pendiente: D-c2).
- Deduplicacion de `Anotar`: `parada(X)`, `reanudado`, `parada(X)` dejan tres eventos y repetir el
  ultimo no escribe nada; el resto de clases se compara igual que antes.
- Reconciliacion: `punta_de` solo se llama para un merge de una tarea del lote, no hecha y sin
  `integrada` en el diario; un segundo padre distinto de la punta (o sin rama) sigue siendo ajeno; la
  guarda `merge-tree` se mantiene detras. Un `Err` de `punta_de` se propaga por `?` sin anotar.
- Un `?` que falla tras anotar `reanudado` (`commit_de`, `integradas`, `punta_de`, anotar las
  reconciliadas): el `reanudado` ya esta en el diario, asi que la llamada siguiente, con o sin
  `--reanudar`, sigue sin pedirlo. Solo se pierde `reanudado=si` en esa linea de error y, si hubiera
  un progreso huerfano, su reescritura cae en la rama normal (`existe()`). Es benigno y coherente
  con "la persona ya decidio"; no es hallazgo. No se reprodujo (no hay doble que haga fallar esas
  llamadas locales), solo analisis del flujo.
- Estado obsoleto dentro de la llamada: tras reanudar o reconciliar, `self.diario` es el del
  arranque; el progreso de esa llamada no cuenta la reconciliada (riesgo ya aceptado en el plan) y
  `final_` usa `integradas` completas, reconciliadas incluidas.
- `pedido_de` acepta `--reanudar` en cualquier posicion sin tomarlo por una tarea; textos i18n es/en
  consistentes con `USO_LOTE`.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/lote/mod.rs` completo (`apartar_o_parar`, `integrar`, `crear_rama`, `con_progreso`):
  para comprobar que la puerta y la reanudacion no repiten pasos y que `parar` no anota.
- `crates/tc2/src/lote/diario.rs` (`Evento::clave`, `Anotar`): para la deduplicacion.
