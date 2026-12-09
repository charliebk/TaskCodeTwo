---
id: TASK-090a
titulo: "error guardado al cerrar y resumen de finish (parte a de TASK-090)"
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
tokens_diseno: 1620256
tokens_implementacion: 18134713
tokens_revision: 4801290
creado: 2026-11-14
actualizado: 2026-12-09
dependencias: [TASK-058a, TASK-058b, TASK-083]
---
## Objetivo

Parte a del troceo de TASK-090 (F8-7 Metricas finales de cada tarea y de cada lote), partes TASK-090a, TASK-090b, TASK-090c en la rama feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de.

Toca `estimacion/` (`error_de_tarea`, `duracion.rs`), `tarea/cuerpo.rs` (`poner_seccion`), `ciclo` y `terminar` (Terminar con commits, resumen tras la linea), `metricas/fuente.rs` (`fila_de_tarea`) y `metricas/resumen.rs`; tests del criterio 1.

Objetivo de la tarea entera:

> Métricas finales al cerrar cada tarea y cada lote: estimado frente a real por fase, tokens, rondas y hallazgos, en el terminal y guardadas; calibración de las estimaciones en el informe por versión (RR-19)
>
> Tarea F8-7 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F8-1, F3-13.
>
> Contexto (Carlos, 2026-11-14, RR-19, imprescindible): mientras se trabaja lo importante no es un porcentaje sino qué fases faltan y el tiempo estimado de cada tarea, como información para el programador, visible en el terminal de trabajo (status line de Claude Code y `taskctl status --seguir`), escrito por el CLI sin gastar tokens; en un lote, además, tareas que faltan y hora estimada de fin. Al cerrar, métricas finales: estimado frente a real por fase, tokens, rondas y hallazgos, con la calibración de la estimación en el informe por versión. Base en la 0.16: `taskctl estado [--seguir]`, la status line (fase, paso, x/N, minutos) y la «Duración estimada» del plan. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5 quater.

## Criterios de aceptacion

- [ ] `error_de_tarea` existe y `tc2 estimar --error TASK-NNN` da la misma salida que antes (tests existentes de `medir`)
- [ ] `finish` de una tarea con `estimacion` deja `## Duracion` en el mismo commit de estado que la pasa a `terminada`, con las filas por fase, `total` y `agente`
- [ ] Sin estimacion o sin real, `## Duracion` lleva el motivo (`sin-estimacion`, `sin-real:<causa>`) y ninguna cifra
- [ ] La salida de `finish` en texto termina con el resumen (estimado frente a real por fase, tokens, rondas y hallazgos por severidad); `--json` lleva el hermano `resumen`; un `finish` repetido sobre una `terminada` da el mismo resumen
- [ ] `fuente::filas` usa `fila_de_tarea` y `tc2 metricas` no cambia

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T02:41:11Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T02:48:53Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T02:48:54Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T03:46:54Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T04:32:15Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T02:47:16Z | diseno | agente:a65138817565f2be9 | 46 | 97647 | 1502464 | 20099 | 39 | 1620256 | - | - |
| 2026-12-09T03:46:54Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 158 | 232947 | 17837927 | 63681 | 5 | 18134713 | - | - |
| 2026-12-09T04:10:13Z | revision | agente:ac361a753404bfdd4 | 76 | 145685 | 4638935 | 16594 | 7 | 4801290 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 7c0eb7b6
- 4D — 7c0eb7b6: helper buscado (poner_retomada -> poner_seccion, Lanzada::escribir -> escribir_con, error -> error_fase, bucle de fuente::filas -> fila_de_tarea, patron con_commits de toma), usos buscados (medir, Terminar::nueva/desde_anotacion, terminar_en en tests/terminar.rs), criterios citados (1-5 en los doc de tests), 7 tests mutados
- rust-wasm-reviewer — 834bd7ed
- 4D ronda 2 — 834bd7ed: helper buscado (minutos de forma.rs), usos buscados (fila_de unico escritor de ## Duracion; resumen_de unico constructor del resumen en finish), criterios citados (IMP-1 y MEN-1 en los doc de tests), 2 tests mutados
