# Informe de revision — TASK-087b (ronda 1)

- Commit revisado: 1df80cfaa5d50620f6e1cc841a95a20b2dffa5ac
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/lote/mod.rs:431 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**MEN-1.** Ningun test ve la escritura del evento `parada` que Dc2 mueve a `apartar_o_parar` (rama `Efecto::Parar`). Mutacion: quitar el `anotar(PARADA)` de esa rama deja en verde `rojo_aparta_con_dependientes_y_sigue` y `nunca_integra_en_rojo_ni_sobre_ajeno` (2 passed, 120 s). Ningun test de `tests/lote.rs` ni de `diario.rs` asertaba `parada` antes de la tarea; el hueco es previo, pero el codigo movido queda sin red y la parte c (`--reanudar`) depende de ese evento. Tampoco hay test de que la cascada sea una sola transaccion (un `anotar` por evento daria la misma salida observable). Sugerencia: aserto sobre el diario en un test que pare por un motivo del lote que pase por `apartar_o_parar`; o dejarlo a `parado_no_avanza_sin_reanudar` de la parte c.

## Regla 4D

- Duplicacion: cumple (el candidato `integradas`/`apartadas` ya comparte el filtro `de_clase` y `ids`: cada una es una linea; `arrastrar` se extrajo de `planificar` y se reutiliza, sin segundo bucle)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Alcance

Ficheros del diff que casan: `crates/tc2/src/lote/{diario,mod,paso,planificar}.rs`, `crates/tc2/src/progreso/lote.rs`, `crates/tc2/tests/lote.rs`. Sin `#[wasm_bindgen]` ni limite JS-WASM; sin cambios de `Cargo.toml`/`Cargo.lock`.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-087b-r1`, rama de la tarea, `CARGO_TARGET_DIR` propio.
- `cargo test -p tc2 --lib -- lote progreso`: 45 passed.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio.
- `cargo test -p tc2 --test lote`: 4 passed (250 s).
- Mutaciones (todas sobre el clon, revertidas): M1 `tope-de-rondas`->Parar, M2 brazo por defecto->Apartar, M3 `siguiente_paso` sin filtrar apartadas, M4 sin `NadaQueIntegrar`, M5 `fuera_con_apartadas` solo `plan.fuera`, M6 `pendientes` sin apartadas: cada una pone rojo un test (C1, C2, C3, C3, C4, C4). M7 `arrastrar` omitido en `apartar_o_parar`: rojo `rojo_aparta_con_dependientes_y_sigue`. M8 sin escribir `parada`: sobrevive (MEN-1).

## Revisado sin hallazgos

- Tabla `efecto` frente a D6 de TASK-087a: los seis motivos y nombres coinciden; lo demas, incluido desconocido, para.
- Cascada: una sola `Anotar` con `Vec<Evento>` (una transaccion); deduplicacion por clave con motivo; dependientes ya apartadas no duplican evento.
- Nunca se integra una apartada: `siguiente_paso` las salta; `final_` enumera solo integradas; `NadaQueIntegrar` si no hay ninguna integrada (el diario y la rama de lote no pueden tener una tarea a la vez integrada y apartada, porque el orden es topologico).
- Paradas de todo el lote (`manifiesto-cambiado`, `lote-con-commits-ajenos`, `rama-de-lote-ajena`, errores `Err` de plataforma) salen antes de `apartar_o_parar` o como `Err`, y siguen parando; el bloque de commit ajeno sigue en `nunca_integra_en_rojo_ni_sobre_ajeno`.
- El bloque `interferida-rama` quitado de ese test queda cubierto por `rojo_aparta_con_dependientes_y_sigue` (M7 lo pone rojo).
- Progreso: `apartar` no reescribe el progreso (`que_progreso` -> Nada si existe), desfase de una llamada aceptado en Dc4.

## Lecturas fuera del contexto permitido

- `tareas/04-terminadas/TASK-087a/planificacion/plan-final.md` (D6): para comparar la tabla `efecto`; coincide.
- `crates/tc2/src/lote/{mod,paso,diario}.rs` completos (`que_progreso`, `tras_auto`, `Evento::clave`): para ver los flujos que rodean al diff.
