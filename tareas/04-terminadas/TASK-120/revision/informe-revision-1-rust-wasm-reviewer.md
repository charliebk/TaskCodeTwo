# Informe de revision — TASK-120 (ronda 1)

- Commit revisado: 0a9fde1b47e49f84ba2ba8a5039bcf0c1ce3bdbb
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lib.rs:682 y crates/tc2/src/importar/mod.rs:394 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/importar/mod.rs:457 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/importar/mod.rs:424 | implementacion |

**IMP-1 — el cableado del aviso de dependencia descartada no lo ejercita ningun test.** Los tests unitarios
comprueban `Plan::descartadas`, `Alta::descartadas()` y `aviso_descartadas`, pero nada comprueba que el
aviso llegue a stderr. Mutante reproducido: borrar `avisos.extend(alta::aviso_descartadas(&op.descartadas()));`
(`lib.rs`, `orden_new`) deja verde `cargo test -p tc2 --lib` (489 ok); borrar
`avisos.extend(alta::aviso_descartadas(&p.descartadas));` (`importar_en`) deja verde `--test importar`
(9 ok). Es el criterio 4 de la tarea («una dependencia a una tarea descartada avisa») y se puede revertir en
las dos ordenes sin que se ponga rojo nada. En cambio el aviso de sprint 0 si esta cubierto de extremo a
extremo (el mutante rompe `c2_dependencias_externas_validadas_y_errores_sin_commit`). Correccion: en
`tests/importar.rs` un import (y un `new --dependencia`) a una tarea descartada con `stderr` que contenga
«depende de tareas descartadas» y codigo 0.

**MEN-1 — la exclusion de `renombradas` de las parecidas no tiene test.** Mutante: quitar
`&& !renombradas.contains(&t.id)` del `filter` deja verde `--lib importar`. Un test con una entrada
reconocida por la segunda via cuyo titulo no saliera como `parecidas=` lo cubriria.

**MEN-2 — la segunda via no tiene test que distinga `ends_with` de `contains`.** Mutante
`l.ends_with(&fin)` -> `l.contains(&fin)` sigue verde; con `contains`, la clave `A1` casaria un lote
`x/A10` con titulo identico. El codigo real es correcto (`ends_with` con la barra delante); falta el caso
`lote/A10` frente a la clave `A1` en `la_segunda_via_exige_titulo_y_solo_sin_cabecera`.

## Regla 4D

- Duplicacion: cumple (`descartadas` de alta.rs y la de estimacion/historico.rs resuelven cosas distintas; `numero` se reutiliza con `pub(crate)`, no se copia)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (los tests comprueban resultados; el hueco es de cobertura, IMP-1)

## Alcance

Ficheros del diff que casan: alta.rs, estado/tareas.rs (solo doc), i18n/catalogo/importar.rs,
importar/fichero.rs, importar/mod.rs, lib.rs, tests/importar.rs. Crate nativo, sin `#[wasm_bindgen]`, sin
cambios de firma exportada ni de limite JS-WASM; sin `unsafe`, sin `unwrap`/`expect`/`panic!` nuevos en codigo
de produccion, sin aritmetica de coma flotante.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-120-r1-rust`, rama de la tarea, `CARGO_TARGET_DIR` propio.
- `cargo fmt --check -p tc2`: limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio.
- `cargo test --locked -p tc2 --lib -- importar alta::`: 27 ok. `cargo test --locked -p tc2 --test importar`: 9 ok.
  No se paso la suite entera ni wasm32 (crate nativo sin tocar el limite).
- Mutaciones (siete, sobre lo nuevo): detectadas — quitar `numero(r).is_some()` del rechazo por ilegible
  (`tarea_ilegible_rechaza_el_import` rojo), quitar `opcion.is_none()` del aviso de sprint 0, quitar el aviso
  de sprint 0 del cableado (`c2_...` rojo). Supervivientes: IMP-1 (dos), MEN-1, MEN-2.

## Revisado sin hallazgos

- `cabecera`: indices con blancos previos, `linea=` del fichero, CRLF y `---\t`; fichero solo de blancos y
  fichero sin cabecera tras blancos devuelven `(None, None, 0)` sin panico.
- Rechazo por `tarea.md` ilegible: solo carpetas numeradas; formato 1 y sufijo de troceo no rechazan.
- `con_aviso`: sigue sin emitir nada con codigo distinto de 0; el orden parecidas y luego avisos es estable.
- `con_rechazo`: solo anade claves con `motivo=referencia-inexistente`; `rechazo` se reinicia en cada intento.
- Dedup y orden de `descartadas`.

## Lecturas fuera del contexto permitido

ninguna

## Estado de los hallazgos (ronda 1)

- IMP-1 — corregido — test E2E `dependencia_descartada_avisa_en_stderr_en_import_y_new` en `crates/tc2/tests/importar.rs` (codigo 0 y aviso en stderr en `import` y en `new --dependencia`); quitar el `avisos.extend(alta::aviso_descartadas(..))` de `orden_new` (lib.rs) o de `importar_en` (importar/mod.rs) lo pone ROJO.
- MEN-1 — corregido — asercion `p.parecidas.is_empty()` en `la_segunda_via_exige_titulo_y_solo_sin_cabecera` (`crates/tc2/src/importar/mod.rs`); quitar `&& !renombradas.contains(&t.id)` la pone ROJO.
- MEN-2 — corregido — caso clave `A1` frente a lote `x/A10` en `la_segunda_via_exige_titulo_y_solo_sin_cabecera` (`crates/tc2/src/importar/mod.rs`); `ends_with` -> `contains` lo pone ROJO.
