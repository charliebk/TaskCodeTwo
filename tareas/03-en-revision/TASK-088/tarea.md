---
id: TASK-088
titulo: "F4-9 Progreso del lote en el terminal"
tipo: feature
sprint: 4
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-088-f4-9-progreso-del-lote-en-el-terminal
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1176840
tokens_implementacion: 11807940
tokens_revision: 18328607
creado: 2026-11-14
actualizado: 2026-12-01
dependencias: [TASK-084, TASK-086]
---
## Objetivo

Progreso del lote: tarea actual, tareas que faltan, apartadas y hora estimada de fin (RR-19)

Tarea F4-9 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F4-7, F3-12.

Contexto (Carlos, 2026-11-14, RR-19, imprescindible): mientras se trabaja lo importante no es un porcentaje sino qué fases faltan y el tiempo estimado de cada tarea, como información para el programador, visible en el terminal de trabajo (status line de Claude Code y `taskctl status --seguir`), escrito por el CLI sin gastar tokens; en un lote, además, tareas que faltan y hora estimada de fin. Al cerrar, métricas finales: estimado frente a real por fase, tokens, rondas y hallazgos, con la calibración de la estimación en el informe por versión. Base en la 0.16: `taskctl estado [--seguir]`, la status line (fase, paso, x/N, minutos) y la «Duración estimada» del plan. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5 quater.

## Criterios de aceptacion
- [ ] En un lote de 5 tareas se ve cuántas faltan y cuándo acabará
- [ ] Cumple lo que pide la tarea F4-9 del plan y los requisitos que cita

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-30T23:41:15Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T23:46:42Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T23:46:43Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T00:05:36Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T00:36:45Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T00:48:46Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-30T23:46:30Z | diseno | agente:afd48667e3960b8df | 32 | 102490 | 1056548 | 17770 | 28 | 1176840 | - | - |
| 2026-12-01T00:04:57Z | implementacion | agente:a0cc3026168983808 | 100 | 255119 | 9525075 | 54080 | 21 | 9834374 | - | - |
| 2026-12-01T00:05:36Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 28 | 28684 | 1940174 | 4680 | 0 | 1973566 | - | - |
| 2026-12-01T00:30:19Z | revision | agente:ac44134ce8776d3ed | 70 | 250209 | 4421845 | 16420 | 10 | 4688544 | 1 | rust-wasm-reviewer |
| 2026-12-01T00:30:19Z | revision | agente:a5a78dd284eeaffcd | 116 | 161027 | 8950033 | 35953 | 15 | 9147129 | 1 | code-quality-reviewer |
| 2026-12-01T00:48:33Z | revision | agente:a08321b3ba67b0309 | 30 | 153780 | 1716093 | 30765 | 12 | 1900668 | 2 | rust-wasm-reviewer |
| 2026-12-01T00:48:33Z | revision | agente:ab59bbd2d14ce2e0a | 42 | 153873 | 2408739 | 29612 | 4 | 2592266 | 2 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — f6e153ce
- code-quality-reviewer — f6e153ce
- 4D — f6e153ce: helper buscado (remuestre|bootstrap|suma, historico), usos buscados (historico_de en estimacion::leer y progreso::refrescar), criterios citados (C1 T1-T3, C2 T4-T6), 0 tests mutados (mutacion al revisor)
- rust-wasm-reviewer — 0bc9aa51
- code-quality-reviewer — 0bc9aa51
- 4D ronda 2 — 0bc9aa51: helper buscado (json_de, quitar_si_existe en progreso/fichero.rs), usos buscados (Progreso::json, fichero::borrar, ProgresoLote::json, lote::borrar, Diario::ids_integradas), criterios citados (C1, C2), 1 test mutado (T2 semilla con reloj, rojo)
- 4D ronda 3 — f9a5a890: usos buscados (que_progreso solo en con_progreso y su test), 1 test mutado (E2E lote_de_cinco con Borrar sin quitar_lote, rojo)

## Rondas extra

- Ronda 3: orquestador con la consigna de Carlos (opcion recomendada, cadena 088-058-087); IMP-1 de la ronda 2 corregido en f9a5a890 sin verificar por un revisor; un solo revisor acotado al diff
