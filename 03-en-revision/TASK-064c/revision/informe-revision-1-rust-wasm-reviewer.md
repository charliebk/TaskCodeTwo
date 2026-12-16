# Informe de revision — TASK-064c (ronda 1)

- Commit revisado: 48d4df4c26955022f61ab7e158efb289f37c7a09
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/criterio.rs | implementacion |
| MEN-1 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | especificacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/migrar/criterio.rs | implementacion |

- IMP-1: `historia`, `follow` y `formato2` del criterio no tenian test que los pusiera en rojo (mutaciones `historia += 1`, `follow += 1`, sin `formato2` en `verde()` y `commits_por_tarea` de la base sin filtrar `tarea.md`: sobrevivian). Corregido en 5927ea66: `historia_y_follow_cortos_en_rojo` (rama de estado huerfana; base con un commit mas en `TASK-001/tarea.md` y otro fuera del `tarea.md` de TASK-002) y `tarea_en_formato_1_en_rojo`; las cuatro mutaciones en rojo.
- MEN-1: el ADR F1-12 punto 4 dice codigo 6 para el criterio en rojo; vale `rechazada motivo=criterio` (3), decidido por Carlos en el plan. Aceptado: anotado en el Resultado; la nota del ADR la deja TASK-201 (parte d del plan).
- MEN-2: `roadmap()` lee columnas por cabecera (`Tarea`/`Depende de`/`Estado`), solo la primera cabecera de cada bloque contiguo, y `contains("terminada")`. Sin falso verde; comprobado con el ROADMAP real del repo (238 tareas, 238 filas, sin diferencias). Aceptado: lo vigila TASK-201.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1 (tests que no ejercian parte del criterio), corregido

## Reproduccion

Clon propio en b6181582: `--lib migrar` 38 ok, `--lib metricas` 52 ok, `--test actualizar_proyecto` 26 ok, clippy limpio. Mutaciones propias: las cuatro de IMP-1 sobrevivian. Un `tc2 actualizar --plan` real sobre un clon de este repo (3327 commits, 238 tareas) se mato tras mas de 30 min sin acabar la construccion de la historia (TASK-064b): no verificado; lo mide TASK-201.

## Lecturas fuera del contexto permitido

- La PoC de TASK-013, el ADR F1-12, `tabla_md.rs`, `tarea/modelo.rs`, `estado/tareas.rs`, `git/puerto.rs`, `tareas/ROADMAP.md` y `tareas/**` del repo, y `aplicar.rs`/`migrar.rs` fuera del diff.
