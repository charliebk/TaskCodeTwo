# Informe de revision — TASK-200b (ronda 1)

- Commit revisado: ccb9bb0265e5846ea8b2f6ea46977d39832ffa91
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/deshacer.rs | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/src/migrar/deshacer.rs | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/migrar/deshacer.rs | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/migrar/deshacer.rs | plan |

- IMP-1: con `origin/taskcodetwo/tareas` por delante, `--deshacer` congela sobre la punta local y el push sale `no-fast-forward`; repetir no converge (`congelar` reutiliza la congelada por el trailer), `actualizar/deshacer` no se publica y el diagnostico aconseja borrar la rama remota de estado (F1-5). Reproducido con dos ejecuciones seguidas.
- MEN-1: `tareas/` sucia: `error git=worktree paso=worktree` con el diagnostico crudo de git («use --force»), refs locales escritas y nada publicado; converge al limpiar. Aceptado: el plan lo preveia sin test; no destruye nada.
- MEN-2: sobreviven quitar `&& m.estado.is_some()` en `leer` (defensivo) y publicar en orden `(DESHACER, ESTADO)`. Aceptado: ciclo corto.
- MEN-3: `--deshacer` repetido tras mergear el PR del revert republica `actualizar/deshacer` (por analisis). Aceptado: inocuo.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Reproduccion

Clon propio en 1b61b0ee: `--lib migrar` 45 ok, `--lib git` 63, `--test actualizar_proyecto` 33, `--test hallazgos` 13, clippy limpio. Tests temporales: `tareas/` sucia (3 ejecuciones) y estado remoto por delante (2). Revisado sin hallazgos: fase 1 sin refs, sin force ni borrado, cerrojo sostenido, revert equivalente a `git revert -m 1`, `arbol_de_fusion` equivalente, sin `unwrap`/`panic` de produccion.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estado/transaccion.rs` (`adelantar`) y `tarea.md` de la tarea.
