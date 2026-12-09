---
id: TASK-090c
titulo: "metricas finales del lote (parte c de TASK-090)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2848065
tokens_implementacion: 11402180
tokens_revision: null
creado: 2026-12-09
actualizado: 2026-12-09
dependencias: [TASK-090b]
---
## Objetivo

Parte c del troceo de TASK-090 (F8-7 Metricas finales de cada tarea y de cada lote), partes TASK-090a, TASK-090b, TASK-090c en la rama feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de.

Toca `lote/mod.rs` (`filas_del_lote` con `fila_de_tarea`, `## Duracion` al marcar terminadas) y `lote/informe.rs` (estimado, real, hallazgos, error medio); tests del criterio 3.

## Criterios de aceptacion
- [ ] `lote::filas_del_lote` usa `fila_de_tarea`, y el informe del lote saca los hallazgos por tarea (ya no «no disponible»)
- [ ] «Terminadas» lleva estimado/real (total) por tarea y «Totales» el error medio del lote
- [ ] Las tareas del lote quedan con `## Duracion` al pasar a `terminada`, por el mismo `error_de_tarea` (segun D6)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T09:49:30Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T09:58:06Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T09:58:07Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T10:44:15Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T09:58:05Z | diseno | agente:a27b7776088d84046 | 66 | 129823 | 2689325 | 28851 | 47 | 2848065 | - | - |
| 2026-12-09T10:44:15Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 110 | 207667 | 11152352 | 42051 | 1 | 11402180 | - | - |

## Autorrevision

- rust-wasm-reviewer — 9b14c24d
- 4D — 9b14c24d: helper buscado (fuente::fila_de_tarea, agregado::calibracion_de, ciclo::Terminar+con_commits, estimacion::commits_de, git::contiene, Duracion::fila), usos buscados (informes_de: unico uso en lote, borrado; filas_del_lote en informe_en y final_; metricas::fila con tokens en auto, ciclo y gasto_del_lote no se tocan), criterios citados (C1-C3 en los doc de tests), 10 tests mutados
