---
id: TASK-090b
titulo: "calibracion en el informe por version (parte b de TASK-090)"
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
tokens_diseno: 1133462
tokens_implementacion: 9308122
tokens_revision: 3795940
creado: 2026-12-09
actualizado: 2026-12-09
dependencias: [TASK-090a]
---
## Objetivo

Parte b del troceo de TASK-090 (F8-7 Metricas finales de cada tarea y de cada lote), partes TASK-090a, TASK-090b, TASK-090c en la rama feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de.

Toca `metricas/fila.rs` (`duracion`), `metricas/agregado.rs` e `metricas/informe.rs` (`CIFRAS` de calibracion de F1-17 punto 4); tests del criterio 2.

## Criterios de aceptacion
- [ ] `Fila` lee `## Duracion` (`None` en formato 1 o sin la seccion)
- [ ] `tc2 metricas --informe X.Y.Z` da la fila `estimacion_error_medio_relativo`, la del agente y las que fije D3, con `—` si la version no tiene tareas con `## Duracion`, nunca 0
- [ ] El JSON de `--informe` lleva las mismas cifras en `cifras`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T05:36:56Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T08:46:07Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T08:46:08Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T09:15:32Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T08:46:06Z | diseno | agente:aa81002c0a5bee362 | 36 | 87672 | 1031987 | 13767 | 29 | 1133462 | - | - |
| 2026-12-09T09:15:32Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 64 | 37573 | 9251347 | 19138 | 3 | 9308122 | - | - |
| 2026-12-09T09:26:18Z | revision | agente:aa287123e19c579ee | 72 | 126617 | 3651328 | 17923 | 9 | 3795940 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — f977277f
- 4D — f977277f: helper buscado (estimacion::mediana/cuantil/P80, agregado::redondeo, duracion::leer, fila_vacia), usos buscados (literales Fila en agregado, informe y lote/informe; lecturas de ## Duracion en terminar y resumen), criterios citados (1-3 en los doc de tests), 9 tests mutados
- rust-wasm-reviewer — 0aaef269
- 4D ronda 1 — 0aaef269: usos buscados (calibracion solo en agregado; extractores de CIFRAS del agente), 3 tests mutados

## Verificacion ligera

- 2026-12-09T09:28:54Z: ronda 1; commit revisado 5c833833e86c8d598b58b7725fc33b5f3b89dc24; commit verificado 0aaef269f2d0311f89cc62622f800bed1dfe34b2; ficheros: crates/tc2/src/metricas/agregado.rs, crates/tc2/src/metricas/informe.rs; corregidos: MEN-1, MEN-2; pendientes: ninguno
