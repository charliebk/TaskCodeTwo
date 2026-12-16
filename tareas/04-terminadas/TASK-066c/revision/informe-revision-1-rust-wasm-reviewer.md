# Informe de revision — TASK-066c (ronda 1)

- Commit revisado: 879efb21ba8947a24240b8e71f8731a7e5dd4486
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/tests/equipo.rs:305-368 (criterio de abandono) | especificacion |
| MEN-2 | MENOR | aceptado | crates/tc2/tests/comun/terminar.rs:24 | implementacion |

**MEN-1.** El criterio dice «tras `liberar`/`reasignar`» y «ana recibe `ajena`». El recorrido solo ejercita `reasignar` (`liberar` sigue cubierto por `tests/liberar.rs`), y el motivo real es `de-otra-persona`; `ajena` es el nombre del parametro en `tarea_propia` (`src/estado/dueno.rs`). El plan lo decide y el test asserta lo correcto; falta que el texto lo diga. Reproduccion: lectura de `tarea.md`, `plan-final.md` y `src/estado/tareas.rs:78-102`.

**MEN-2.** `comun::terminar::catalogo` se solapa con los catalogos previos de `tests/auto.rs:80`, `tests/lote.rs:151` y `tests/revision.rs:115` (los dos primeros, mismo cuerpo de dos operaciones). No es regresion: las copias ya existian; `terminar.rs` migro la suya a `comun`. Unificable en una limpieza 4D. Reproduccion: `grep` de `fn catalogo` y `desde_anotacion` en `crates/tc2/tests`.

Reproduccion general (clon propio, target propio): `equipo` 2 ok (78 s), `liberar` 12 ok, `solape` 16 ok, `terminar` 16 ok; `clippy -p tc2 --tests -D warnings` limpio. Mutaciones en produccion, las cuatro en rojo en `equipo::recorrido_de_tres_personas`:

| Mutacion | Cambio | Resultado |
|---|---|---|
| M1 | `tarea_propia` deja pasar `review` de quien no es dueno | rojo en `equipo.rs:354` (motivo `remoto-no-https` en vez de `de-otra-persona`) |
| M2 | `terminar` ignora `estado-puertas` rechazada | rojo en `equipo.rs:476` (`finish ok` en vez de `Rechazada`) |
| M3 | `Dejar::permiso` exige dias a la heredada | rojo en `equipo.rs:393` (`motivo=activa`) |
| M4 | `solape::calcular` sin cruce de modulos | rojo en `equipo.rs:273` |

Sin mutar: «reasignar recrea la rama desde `develop`» (la igualdad de `rev-parse` solo se razono).

## Regla 4D

- Duplicacion: MEN-2 (copias previas de `catalogo`); lo demas, movido a `comun`, no copiado
- Desviacion: cumple (solo tests; interpretacion de «ajena» en MEN-1)
- Diluvio: cumple (sin tests nuevos; tres fases en el recorrido existente)
- Disfraz: cumple (cada fase tiene una asercion que cae con M1-M4)

## Lecturas fuera del contexto permitido

`src/estado/dueno.rs`, `src/estado/tareas.rs`, `src/revision/operacion.rs`, `src/ciclo/liberar.rs`, `src/terminar/mod.rs`, `src/solape.rs` (para disenar mutaciones y ubicar `de-otra-persona`); `tests/comun/ops.rs`, `auto.rs`, `lote.rs`, `revision.rs` (para MEN-2).
