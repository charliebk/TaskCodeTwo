---
formato: 2
id: "TASK-090a"
titulo: "error guardado al cerrar y resumen de finish (parte a de TASK-090)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1620256
tokens_implementacion: 18134713
tokens_revision: 12719797
creado: "2026-11-14"
actualizado: "2026-12-09"
dependencias: ["TASK-058a", "TASK-058b", "TASK-083"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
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

- [x] `error_de_tarea` existe y `tc2 estimar --error TASK-NNN` da la misma salida que antes (tests existentes de `medir`)
- [x] `finish` de una tarea con `estimacion` deja `## Duracion` en el mismo commit de estado que la pasa a `terminada`, con las filas por fase, `total` y `agente`
- [x] Sin estimacion o sin real, `## Duracion` lleva el motivo (`sin-estimacion`, `sin-real:<causa>`) y ninguna cifra
- [x] La salida de `finish` en texto termina con el resumen (estimado frente a real por fase, tokens, rondas y hallazgos por severidad); `--json` lleva el hermano `resumen`; un `finish` repetido sobre una `terminada` da el mismo resumen
- [x] `fuente::filas` usa `fila_de_tarea` y `tc2 metricas` no cambia

## Resultado

Hecho: `finish` escribe `## Duracion` (estimacion guardada frente al real por fase, `total` y `agente`) en el mismo commit que pasa la tarea a `terminada`, y muestra el resumen de la tarea detras de su linea (con `--json`, en el hermano `resumen`).

- `estimacion::error_de_tarea` (funcion pura) sale de `estimar --error`, que la usa sin cambiar su salida. El formato es de `estimacion/duracion.rs`, `Cuerpo::poner_seccion` generaliza `poner_retomada` y `fuente::fila_de_tarea` sirve a `metricas` y al resumen.
- Divergencia con el plan: los commits del real se leen despues del merge, con un fetch mas, y no antes de la transaccion. Los commits de la tarea se reconocen por el asunto y solo estan en `develop` despues del merge. Si el fetch falla, la seccion pone `historia: sin-log`.
- Limite conocido: en un hotfix contra `main` los commits pueden no estar todavia en `develop`, y el real sale solo de las transiciones y el coste.
- Revision: ronda 1 con cambios solicitados. IMP-1 (el resumen podia perder la duracion sin que fallara ningun test) y MEN-1 (`error_min` no cuadraba con la resta) estan corregidos. MEN-2 y MEN-3 aceptados: MEN-2 es un mutante equivalente, porque `escribir` nunca pone motivo y filas a la vez, y la guarda queda como defensa ante una seccion editada a mano; MEN-3 es el fetch extra, necesario y documentado. Ronda 2 aprobada. Nota no corregida: `relativo` y `razon` salen de las cifras sin redondear (documentado en `fila_de`).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T02:41:11Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T02:48:53Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T02:48:54Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T03:46:54Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T04:32:15Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T05:36:11Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T02:47:16Z | diseno | agente:a65138817565f2be9 | 46 | 97647 | 1502464 | 20099 | 39 | 1620256 | - | - |
| 2026-12-09T03:46:54Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 158 | 232947 | 17837927 | 63681 | 5 | 18134713 | - | - |
| 2026-12-09T04:10:13Z | revision | agente:ac361a753404bfdd4 | 76 | 145685 | 4638935 | 16594 | 7 | 4801290 | 1 | rust-wasm-reviewer |
| 2026-12-09T05:17:29Z | revision | agente:a3d9fd2de8caee2ac | 108 | 179241 | 7709047 | 30111 | 22 | 7918507 | 2 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 7c0eb7b6
- 4D — 7c0eb7b6: helper buscado (poner_retomada -> poner_seccion, Lanzada::escribir -> escribir_con, error -> error_fase, bucle de fuente::filas -> fila_de_tarea, patron con_commits de toma), usos buscados (medir, Terminar::nueva/desde_anotacion, terminar_en en tests/terminar.rs), criterios citados (1-5 en los doc de tests), 7 tests mutados
- rust-wasm-reviewer — 834bd7ed
- 4D ronda 1 — 834bd7ed: helper buscado (minutos de forma.rs), usos buscados (fila_de unico escritor de ## Duracion; resumen_de unico constructor del resumen en finish), criterios citados (IMP-1 y MEN-1 en los doc de tests), 2 tests mutados

## Duracion

- Estimada: 120 min
- Real (de la rama abierta al cierre con merge, sin pausas): 167 min
- Paso de la hora: 167 min reales frente a 120 estimados
- Cierre (finish): 1104 s, de 2026-12-09T05:17:47Z a 2026-12-09T05:36:11Z
