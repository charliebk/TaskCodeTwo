# Informe de revision — TASK-209c (ronda 1)

- Commit revisado: 344fce9b5229bca156aee36116738c767c2276e2
- Revisor: rust-wasm-reviewer (general-purpose sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/terminar/mod.rs (`paso`, primer `en_seco`) | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/lote/mod.rs:1082 (`Terminar::nueva` sin `con_modo`) | especificacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/terminar/mod.rs (`mergeado_sin_puertas`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

- **MEN-1 — rechazo prematuro en `Local`.** El `en_seco` previo al merge usa `informes_de_ultima_ronda` (ronda mas alta): si solo el informe de mayor ronda carece de `## Regla 4D` y el del commit mergeado la tiene, `finish` rechaza antes de mirar el merge. Falso negativo, nunca cierre falso; ya declarado como pendiente en la tarea. Deducido del codigo (rama `(modo, _)` con `mergeado == None`), sin test propio.
- **MEN-2 — `lote::fin` construye `Terminar` con el suelo `Ci{origen:None}`.** En una base `modo_revision: local`, un informe `origen: local` no contaria y el cierre del lote daria `regla-4d-sin-informe`. Hoy no se alcanza: el lote rechaza el modo local (`sin_puertas_el_lote_no_da_paso`). Anotar que 209d/e no lea el modo ahi sin revisarlo.
- **MEN-3 — `git::traer` sin `--prune`** (ya declarado). Una `origin/<rama>` borrada en el remoto pero con ref local obsoleta no da `rama-sin-origen`; si su punta esta en la base con merge propio, cierra (correcto, el merge existe); si no, `rama-sin-mergear` (accionable). Sin cierre falso.

Comprobacion del `## Decidido por la persona` contra el codigo:
- Merge real en `Local`: `mergeado_sin_puertas` exige punta de `origin/<rama>` ancestro de `origin/<base>` y merge de primer padre con ella como segundo padre (`git::merge_con_segundo_padre`); fast-forward o rama sin commits propios, `sin-merge-de-la-rama`; sin `origin/<rama>`, `rama-sin-origen`; sin mergear, `esperando pr=` o `rama-sin-mergear`. Nunca `integrar_pr` ni el modelo de puertas.
- Informe del commit mergeado: tras el merge, `op.con_merge(&sha)` se evalua otra vez en seco y la transaccion usa el mismo `op`; `(Local, Some(sha))` usa `md_del_commit`; sin informe de ese commit, `regla-4d-sin-informe`.
- `origen: ci` en `Local`: `admitido` exhaustivo, origen del JSON; en `Ci` los locales se filtran antes del `max`.
- `release` sigue en `puertas-sin-origen` (`release/mod.rs:144`, test `release_sin_puertas_sigue_en_puertas_sin_origen`); hotfix en `Local`, pendiente declarado para 209d/e.
- `tc2 hallazgos veredicto --salida <dir>` y `--informe`, citados en `REGLA_4D_SIN_INFORME_LOCAL`, existen.

Sin `unsafe`, `unwrap`, `expect` ni `panic` nuevos fuera de tests; sin dependencias nuevas; limite JS-WASM no aplica.

Evidencia (clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-209c-rust`, 1282668b, target propio, sin `--ignored`):
- `cargo fmt --all --check`: exit 0.
- `cargo clippy --all-targets --locked -- -D warnings`: sin avisos.
- `cargo test --locked -p tc2`: todos los binarios ok, 1378 pasados, 0 fallos (lib 770 pasados, 2 ignorados).
- Mutantes con rojo por test: `admitido(Ci, Local)` a `true`; `md_del_commit` por la ronda mas alta; `mergeado_sin_puertas` sin merge propio; `arreglo_4d` local sin `--informe`; PR abierto ignorado; `ronda_de_titulo` sin comprobar; sin `evidencia_completa`; sin filtro de origen. El orden filtro/`max` lo sostiene el unitario «local ronda 5 sin seccion, ci ronda 3 completo», sin mutante aparte.
- Clon borrado; sin cargo en marcha.

## Regla 4D

- Duplicacion: cumple (el aviso del 100 % entre `integrar_con_puertas` e `integrar` es un renombrado: el nuevo `integrar` solo despacha por modo; se reutilizan `es_ancestro`, `merge_con_segundo_padre`, `commit_de`, `informe_del_commit`, `OPCION_INFORME`; `admitido` es unico)
- Desviacion: cumple (las desviaciones declaradas son coherentes con lo decidido)
- Diluvio: cumple
- Disfraz: cumple (aseveran resultado, `modelos`/`merges` vacios, rama de estado sin cambios y `Nada`; los mutantes los ponen en rojo)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/mod.rs` y `crates/tc2/src/git/notas.rs`: semantica de `commit_de`, `es_ancestro` y `merge_con_segundo_padre`.
- `crates/tc2/src/lote/mod.rs` (~l.1050): otros usos de `Terminar::nueva` (origen de MEN-2).
- Grep en `crates/tc2/src` de `Terminar::nueva`, `informes_de_ultima_ronda`, `integrar_pr`, `revision::modo`/`Modo::Local` y `--salida`/`veredicto`.
