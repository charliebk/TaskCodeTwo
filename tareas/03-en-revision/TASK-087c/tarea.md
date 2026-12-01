---
id: TASK-087c
titulo: "--reanudar y reconciliacion (parte c de TASK-087)"
tipo: feature
sprint: 4
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 514137
tokens_implementacion: 13619760
tokens_revision: null
creado: 2026-12-01
actualizado: 2026-12-01
dependencias: [TASK-087b]
---
## Objetivo

Parte c del troceo de TASK-087 (F4-8 Fallos, presupuesto, reanudacion e informe del lote), partes TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e en la rama feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in.

Un lote parado solo sigue con `--reanudar`, sin repetir integradas ni apartadas, y un merge sin anotar en el diario se reconcilia.

## Criterios de aceptacion
- [ ] Una `parada` sin `reanudado` detras no avanza sin `--reanudar` y borra el progreso huerfano
- [ ] `--reanudar` anota `reanudado`, sigue sin repetir integradas ni apartadas y reescribe el progreso
- [ ] Un merge con el trailer de una tarea del lote y segundo padre igual a la punta de su rama en `origin`, ausente del diario, se anota `integrada` con `motivo: reconciliada`; cualquier otro sigue siendo `lote-con-commits-ajenos`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T10:58:24Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T11:02:23Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T11:02:25Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T11:28:47Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T11:02:22Z | diseno | agente:a551df0d52686b70f | 20 | 79427 | 419100 | 15590 | 16 | 514137 | - | - |
| 2026-12-01T11:28:45Z | implementacion | agente:abef1f52d0015fc9e | 134 | 211916 | 11149460 | 55346 | 17 | 11416856 | - | - |
| 2026-12-01T11:28:47Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 10 | 10977 | 2189223 | 2694 | 0 | 2202904 | - | - |

## Autorrevision

- rust-wasm-reviewer — df49a35d
- 4D — df49a35d: helper buscado (punta en origin extraida a Lote::punta_de, patron rev().find de pr_final, Lote::parar y que_progreso para borrar), usos buscados (punta_de en integrar y reconciliacion; Anotar solo en lote/mod.rs), criterios citados (C1-C3), 4 tests mutados
