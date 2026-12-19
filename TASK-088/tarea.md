---
formato: 2
id: "TASK-088"
titulo: "F4-9 Progreso del lote en el terminal"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-088-f4-9-progreso-del-lote-en-el-terminal"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1176840
tokens_implementacion: 11807940
tokens_revision: 28952298
creado: "2026-11-14"
actualizado: "2026-12-01"
dependencias: ["TASK-084", "TASK-086"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Progreso del lote: tarea actual, tareas que faltan, apartadas y hora estimada de fin (RR-19)

Tarea F4-9 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F4-7, F3-12.

Contexto (Carlos, 2026-11-14, RR-19, imprescindible): mientras se trabaja lo importante no es un porcentaje sino qué fases faltan y el tiempo estimado de cada tarea, como información para el programador, visible en el terminal de trabajo (status line de Claude Code y `taskctl status --seguir`), escrito por el CLI sin gastar tokens; en un lote, además, tareas que faltan y hora estimada de fin. Al cerrar, métricas finales: estimado frente a real por fase, tokens, rondas y hallazgos, con la calibración de la estimación en el informe por versión. Base en la 0.16: `taskctl estado [--seguir]`, la status line (fase, paso, x/N, minutos) y la «Duración estimada» del plan. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5 quater.

## Criterios de aceptacion
- [x] En un lote de 5 tareas se ve cuántas faltan y cuándo acabará
- [x] Cumple lo que pide la tarea F4-9 del plan y los requisitos que cita

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-30T23:41:15Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T23:46:42Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T23:46:43Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T00:05:36Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T00:36:45Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T00:48:46Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T01:47:55Z | finish | automatico | persona | 0.20.0 |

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
| 2026-12-01T01:00:26Z | revision | agente:a33ba3cebc886bfb3 | 42 | 136874 | 2260807 | 23374 | 6 | 2421097 | 3 | code-quality-reviewer |
| 2026-12-01T01:00:26Z | revision | agente:ae8f58820b2c22f9a | 118 | 166543 | 8000479 | 35454 | 8 | 8202594 | 3 | rust-wasm-reviewer |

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

## Resultado

**Implementado.** `tc2 lote` escribe el fichero derivado `progreso/lote-<nombre>.json` (en `.git/taskcodetwo/progreso/`) tras `crear-rama-lote`, `reservar` e `integrar` correctos, y tras cualquier paso en marcha (`ok`, `sin-cambios`, `esperando`) si falta (reanudar tras parar, reintentar un `no-escrito`); lo borra en `parar`, `final` y `fin`. `progreso::linea_en` (status line y `status --seguir`) anade el tramo `lote <n>: tarea K de T · faltan F · apartadas A · fin ≈HH:MM UTC (p80 HH:MM, p80 corto)`, o solo ese tramo entre tareas, sin git ni tokens. La hora de fin suma el restante en vivo de la tarea actual y la nueva `estimacion::suma_remuestreada` (p50/p80 remuestreado, determinista, ADR F1-17 p.8) de las siguientes; con siguientes sin datos da la cota `fin ≥…`. Extraidos `estimacion::historico_de` (quita la duplicacion de `estimacion::leer` y `progreso::refrescar`) y `progreso::fichero::{json_de, quitar_si_existe}`. Adenda en `docs/adr/F1-17-progreso-y-estimacion.md`.

**Criterios.** C1 (lote de 5: cuantas faltan y cuando acaba): T1 (`progreso::lote`, linea exacta), T2 (`suma_remuestreada`), T3 (E2E `lote_de_cinco_termina_con_un_pr`: tras la 3.ª reserva la linea dice `tarea 3 de 5 · faltan 3 · fin`; tras `final` ya no hay tramo). C2 (F4-9/RR-19: status line y `--seguir`, sin tokens, actual y apartadas): T4, T5, T6 y los unitarios de `que_progreso`/`integradas_con`/`con_no_escrito`.

**Revision (3 rondas, la 3.ª extra con revision acotada).**
- Ronda 1, rust-wasm: IMP-1 duplicacion de `json`/`borrar` (corregido), IMP-2 T2 no veia una semilla aleatoria (corregido), MEN-1 `reservar` recalcula el historico O(N) sin cambiar recuentos (aceptado: coste acotado a una vez por tarea).
- Ronda 1, calidad: IMP-1 al reanudar no se reescribia el progreso (corregido), IMP-2 decision sin tests (corregido con funciones puras y tests), MEN-1 `json` duplicado (corregido con IMP-1 de rust), MEN-2 aviso de antiguedad casi permanente (corregido: solo sin restante en vivo).
- Ronda 2, calidad: IMP-1 pasos `esperando` no reescribian (corregido en f9a5a890), IMP-2 cableado de `con_progreso` sin test (aceptado: falso positivo, lo cubre el E2E T3; mutante sin `quitar_lote` -> `lote_de_cinco_termina_con_un_pr` FAILED), MEN-3 aviso de antiguedad oculto con restante en vivo (aceptado: los recuentos no cambian entre limites de tarea). Rust: aprobada.
- Ronda 3: ambos aprueban; mutante sin `Esperando` en `que_progreso` -> rojo.

**No corregido / para despues.** Fallo de escritura sobre un fichero existente: queda el anterior hasta el siguiente limite (aceptado). El lote no emite el aviso por stderr de `progreso=no-escrito` que si emiten las transiciones (MEN-2 de calidad, parte no corregida). Huerfano si se mata el proceso: lo acota la antiguedad y lo limpiara `--reanudar` (TASK-087).

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 121 min
- Paso de la hora: 121 min reales frente a 60 estimados
- Cierre (finish): 1305 s, de 2026-12-01T01:26:10Z a 2026-12-01T01:47:55Z
