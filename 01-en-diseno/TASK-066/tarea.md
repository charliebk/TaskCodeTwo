---
id: TASK-066
titulo: "F9-4 Suite E2E del flujo con dos personas a la vez"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2474015
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-12
dependencias: [TASK-033, TASK-054a, TASK-054b, TASK-055a, TASK-055b, TASK-055c, TASK-056a, TASK-056b, TASK-056c, TASK-057a, TASK-057b, TASK-076, TASK-077, TASK-081, TASK-082]
---
## Objetivo

Suite E2E del flujo con **tres** personas a la vez: altas simultáneas, toma de la misma tarea, tareas que tocan los mismos ficheros, una tarea abandonada y reasignada (RR-12)

Tarea F9-4 del plan (docs/plan/PLAN-TASKCODE-2.md), ampliada el 2026-11-14 de dos a tres personas. Dependencias en el plan: F7-*, F3-6, F2-4b, F2-13, F3-10, F3-11.

Contexto (Carlos, 2026-11-14, RR-12 reforzado): el trabajo con varias personas debe estar garantizado: todos saben qué tarea tiene cada uno y no se pueden pisar ni los nombres ni las tareas. Además de lo ya previsto (IDs por push atómico, toma atómica en start, roadmap con quién lleva cada tarea, status), se cierran los huecos: nombres de rama y títulos únicos, identidad real de la plataforma (no texto libre), liberar y reasignar tareas abandonadas, aviso de solape de ficheros entre tareas en curso y estado siempre fresco con hora de sincronización. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5 ter.

## Criterios de aceptacion
- [ ] Ningún ID, rama ni tarea pisada
- [ ] Tablero correcto y todos ven lo mismo
- [ ] Merge solo con puertas
- [ ] Cumple lo que pide la tarea F9-4 del plan y los requisitos que cita

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T19:54:59Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-12T20:02:53Z | diseno | agente:a056ae1ca49c5d1e5,a9eff784a695a6837,a197cba61ed291841,ae1fd07872df98fc7,a41dfb59ebcfa5e7a | 114 | 281925 | 2148959 | 43017 | 85 | 2474015 | - | - |
