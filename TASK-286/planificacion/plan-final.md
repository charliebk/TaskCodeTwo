# Plan final: TASK-286. reasignar solo lo lanza una persona: el agente nunca asigna

- Tarea: TASK-286 (fix), N20 del ADR F11-2. Depende de TASK-263 (integrada).
- Base: develop en bc14086a. Precedente: TASK-285 (N19).
- Rol unico: brainstorm-arquitectura; esta respuesta es el plan final.

## Enfoque

El cambio va en la regla de la operacion `Reasignar::aplicar` (`crates/tc2/src/ciclo/liberar.rs:387-404`), que ya decide quien puede dejar una tarea via `Dejar::permiso` y ya devuelve `requiere-persona` cuando el agente quita una tarea ajena (`liberar.rs:157-170`). Si quien lanza no es persona (`decidido_por != "persona"`), `reasignar` se rechaza tambien con `requiere-persona` sobre la tarea propia y sobre una libre. `Liberar` y `start` no cambian. El binario no se toca: `lib.rs:364` -> `ciclo::orden_reasignar` -> `dejar_en` -> `paso_dejar`, que aplica en seco antes de escribir (`ciclo/mod.rs:698-701`): rechazo con codigo 3 sin escribir.

1. Catalogo: `REASIGNAR_SIN_PERSONA` en `crates/tc2/src/i18n/catalogo/ciclo.rs` junto a `REQUIERE_PERSONA`, es/en, placeholder `{id}`. es: «reasignar {id} lo decide una persona en su terminal (tc2 reasignar con TC2_TOKEN_PERSONA), no el agente: el agente nunca asigna, tampoco su propia tarea (decision 6 del ADR F11-2); para soltar la tuya, tc2 liberar {id}». Reescribir `QUE_REASIGNAR`: «Pasa una tarea a otra persona. Solo la lanza una persona en su terminal; el agente se rechaza con requiere-persona.»
2. Regla en `Reasignar::aplicar`, en este orden: estado (`ABIERTOS`); «ya la lleva» -> sin cambios; `self.d.permiso(...)` (sigue dando `activa` o `requiere-persona` sobre ajena); NUEVO: `if self.d.base.decidido_por != "persona" { return Err(Fallo::de_tarea("requiere-persona", Mensaje::nuevo(&txt::REASIGNAR_SIN_PERSONA), id)); }` con comentario que cite TASK-286, N20 y decision 6. Actualizar doc del modulo (lineas 7-12, 26-27) y de `desde_anotacion` (407-411): un reasignar reconstruido lleva agente y se rechazaria; no pasa porque `exige_red` es true.
3. Docs en `ciclo/mod.rs` (`orden_reasignar` 586-587, `dejar_en` 598-599): reasignar solo lo lanza una persona. Sin cambio de codigo.
4. (D4) En `lib.rs` extraer la lista de ordenes que borran el progreso (`lib.rs:740`) a `fn quita_el_progreso(nombre: &str) -> bool` con unitario en `mod tests`, porque M4 de `tests/progreso.rs` ya no puede cubrirlo por el binario.
5. Ajustar tests que reasignan como agente y anadir los `n20_*` (Plan de pruebas).
6. Regenerar referencia: `TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia`.
7. ADR: F11-2 «Adenda TASK-286 (2026-12-29): reasignar exige persona (N20)», formato de la adenda TASK-285 (que se hizo, motivo, tests, residuos: `--confirmar so` en N2/N11; TTY fabricado A5/RN-06 lo contiene C1); nota opcional en la linea 80. F1-2, adenda TASK-263 (linea 656): sustituir «Hasta que N20 este integrada, el codigo sigue la D3a original» por remision a la adenda TASK-286 de F11-2.

## Reutilizacion (Regla 4D)

| Que existe | Donde | Uso |
|---|---|---|
| `Quien::decidido_por()` | `identidad.rs:80` | ya viaja en `Lanzada.decidido_por`; misma senal que `permiso` en `liberar.rs:157` |
| `Dejar::permiso` y su `requiere-persona` | `liberar.rs:128-172` | no cambia; la comprobacion nueva va despues, solo en Reasignar |
| `Fallo::de_tarea` | `estado/transaccion.rs:58` | construye el rechazo con id |
| `paso_dejar` en seco | `ciclo/mod.rs:698-701` | rechazo sin escribir, sin codigo nuevo |
| `con_rechazo` | `ciclo/mod.rs:748-767` | ya trata requiere-persona (asignado= solo con dueno ajeno) |
| `como_persona` / `como_persona_en` | `tests/comun/remoto.rs:478-496` | persona por terminal en integracion |
| `cuenta`, `ana`, `fila` | `estado/prueba.rs` | unitarios |

No se reutiliza: `identidad::exigir_persona` (fija `motivo=identidad rol=persona`; el criterio y la fila N20 piden `requiere-persona`, el motivo de la familia liberar/reasignar; D1). `txt::REQUIERE_PERSONA` dice que la tarea la lleva otra persona: falso con propia o libre. Nada adecuado en `presencia.rs`.

## Zonas

- `crates/tc2/src/ciclo/liberar.rs` (regla, docs, unitarios)
- `crates/tc2/src/ciclo/mod.rs` (solo docs)
- `crates/tc2/src/i18n/catalogo/ciclo.rs`
- `crates/tc2/src/lib.rs` (`quita_el_progreso` y unitario)
- `crates/tc2/tests/liberar.rs`, `tests/estimacion.rs`, `tests/progreso.rs`
- `docs/referencia.md`, `docs/referencia.en.md` (regeneradas)
- `docs/adr/F11-2-panel-puesto-de-trabajo.md`, `docs/adr/F1-2-escrituras-atomicas-ids-y-toma.md`

Sin cambios de formato ni esquema. El panel no llama a reasignar.

## Decisiones por defecto (tomadas con lo recomendado)

- D1. Motivo `requiere-persona` en la operacion, no `identidad rol=persona` en la orden (criterio literal, fila N20, una regla para todo llamante).
- D2. La comprobacion va despues de `permiso` y de «ya la lleva»: `activa`, `fuera-de-lista` y `sinred` salen antes (c4, c5, c7 sin cambios). El rechazo llega tras el fetch, que no escribe en la rama de estado; los tests comprueban punta y huella.
- D3. Agente que reasigna a quien ya la lleva: sin cambios (no asigna ni escribe).
- D4. Se extrae `quita_el_progreso` con unitario; M4 pasa a probar que el reasignar rechazado no borra el progreso.
- D5. Sin `--confirmar so` en reasignar (es de N2/N11).
- D6. Sin variable de escape ni migracion.
- D7. Se mantienen los nombres c3 y c8 (F1-9 cita c3); se actualiza su doc.

## Plan de pruebas

Tests existentes a cambiar:

| Test | Cambio |
|---|---|
| `tests/liberar.rs::c3_reasignar_y_el_nuevo_sigue_en_la_rama` | `como_persona(ana)` + `dejar_en(e,"TASK-001",Some("beto"))`, fila persona; beto sigue en la rama |
| `tests/liberar.rs::c6_el_agente_reasigna_la_propia` | sustituido por `n20_el_agente_no_reasigna_la_propia_y_si_la_libera` |
| `tests/liberar.rs::c8_trabajo_sin_publicar_no_se_suelta` | el paso de reasignar como persona; mismas comprobaciones |
| `tests/liberar.rs::uso_y_json` | espera codigo 3 y JSON con `claves.motivo == "requiere-persona"`, `claves.id == "TASK-001"` |
| `tests/estimacion.rs::c5_start_recalcula_y_el_ciclo_no_la_toca` | reasignar con `como_persona(ana)`; estimacion igual; el liberar de beto sigue |
| `tests/progreso.rs::m4_reasignar_borra_el_progreso` | renombrar a `m4_n20_reasignar_rechazada_no_borra_el_progreso`: rechazo requiere-persona y TASK-007.json sigue existiendo |
| unitario `reasignar_escribe_solo_el_asignado` | `ana_persona()` (helper local `Quien::Persona(cuenta(7,"ana"))`), fila persona |
| unitario `rechazos_por_estado_y_ya_libre` | ok con `ana_persona()`; rechazos por estado siguen con `ana()` |

No cambian: c4, c5, c7, c12, `el_agente_no_quita_tareas` (solo comentario), `heredado_se_reasigna_a_un_objeto`, `anotacion_ida_y_vuelta`, `ciclo/mod.rs:1289`, `tests/equipo.rs`.

Por criterio:
1. Agente -> requiere-persona: unitario `n20_el_agente_nunca_asigna` (cada estado de ABIERTOS, propia y libre -> requiere-persona sin cambiar dueno; a quien ya la lleva -> Ok(vec![])); integracion `n20_el_agente_no_reasigna_la_propia_y_si_la_libera` (binario sin TTY: codigo 3, `reasignar rechazada id=TASK-001 ` con `motivo=requiere-persona`, sin `asignado=`, huella intacta).
2. La persona reasigna por TTY: c3 reescrito (`reasignar ok`, fila `| reasignar | manual | persona |`) y el unitario con `ana_persona()`.
3. Liberar de la propia por su agente: en el mismo test n20, tras el rechazo, `liberar TASK-001` por el binario da 0, `liberar ok`, `asignado-anterior=ana`, fila liberar agente. Refuerzan c1 y `el_agente_no_quita_tareas`.

Tests nuevos: 3 (los dos n20 y el unitario de `quita_el_progreso`).

Mutantes previstos: borrar el if nuevo; `!=` por `==`; condicion `true`; condicion `false`; mover la comprobacion a `Dejar::permiso`; `quita_el_progreso` siempre true/false o sin REASIGNAR. Cada uno lo mata al menos un test de los anteriores.

## Riesgos

- R1. Una persona sin terminal (panel) no reasigna hasta N2/N11: ya lo dice el ADR.
- R2. Orden de rechazos para el agente: nunca escribe; lo fijan c4, c5, c7 y n20 con punta y huella.
- R3. Re-ejecutar una anotacion reconstruida con agente se rechazaria: no ocurre (`exige_red` true); documentado.
- R4. A5/RN-06 (TTY fabricado con token de persona): residuo como en TASK-285, lo contiene C1.
- R5. Tests de catalogo i18n: solo `{id}` en es y en, y el texto se usa.

Duracion estimada: 115 min

(Implementacion y tests ~35, verificacion completa ~50, revision ~15, cierre ~15.)

## Troceo

Pasa de 60 min por la verificacion completa, pero no se trocea: la regla de produccion es un if y un texto; trocear dejaria develop en rojo o a medias y pagaria la verificacion dos veces. Cambio pequeno y atomico (decision por defecto de la cadena autonoma: lo recomendado).
