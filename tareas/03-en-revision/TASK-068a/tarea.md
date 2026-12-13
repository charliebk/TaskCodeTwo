---
id: TASK-068a
titulo: "encargo y auditoria volcada sin retocar (parte a de TASK-068)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-068-f9-6-auditoria-externa-repetida-con-el-m
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 198207
tokens_implementacion: 13198533
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-13
dependencias: [TASK-188, TASK-067b]
---
## Objetivo

Parte a del troceo de TASK-068 (F9-6 Auditoria externa repetida con el mismo encargo), partes TASK-068a, TASK-068b en la rama feature/task-068-f9-6-auditoria-externa-repetida-con-el-m.

Objetivo: dejar el encargo literal reconstruido y escrito, preparar el clon limpio y el aislamiento en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\auditoria-f9-6`, lanzar al subagente auditor y volcar su texto sin retocar en `docs/auditoria/AUDITORIA-EXTERNA-<fecha>.md`, con el veredicto en tres preguntas y la tabla de hallazgos. No toca codigo de produccion.

Objetivo de la tarea entera:

> Auditoría externa repetida con el mismo encargo
>
> Tarea F9-6 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F9-4, F9-5.

## Criterios de aceptacion

- [ ] `docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md` abre con el bloque «Encargo literal» (agente sin contexto, solo lo negativo, documentacion como afirmaciones por comprobar, las tres preguntas y el barrido de F9-5) y los limites del aislamiento
- [ ] El texto del auditor va sin retocar, con el veredicto en las tres preguntas (si o no explicito) y la tabla de hallazgos `| ID | Severidad | Area | Resumen | Evidencia | Verificado |`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T09:53:28Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T09:56:44Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T09:56:46Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T10:26:02Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T09:55:59Z | diseno | agente:a0e5142a277380b26 | 12 | 41138 | 146874 | 10183 | 13 | 198207 | - | - |
| 2026-12-13T10:26:02Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 18 | 18348 | 1480380 | 10600 | 0 | 1509346 | - | - |
| 2026-12-13T10:26:02Z | implementacion | agente:aa2aca55c179b0e9b | 160 | 386791 | 11267237 | 34999 | 7 | 11689187 | - | - |

## Autorrevision

- code-quality-reviewer — 78939b03
- 4D — 78939b03: helper buscado (estructura de docs/auditoria/AUDITORIA-EXTERNA-2026-11-13.md, reutilizada; ningun script de auditoria), usos buscados (referencias al encargo original en todo el repo: solo la cabecera de la auditoria), criterios citados (1: bloque Encargo literal y limites; 2: informe sin retocar con veredicto y tabla), 0 tests mutados (solo documentacion)
