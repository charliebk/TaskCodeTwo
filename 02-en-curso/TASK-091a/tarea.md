---
id: TASK-091a
titulo: "ampliar lote.rs a 10 tareas (parte a de TASK-091)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 521892
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-15
dependencias: [TASK-188, TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e, TASK-196b]
---
## Objetivo

Parte a del troceo de TASK-091 (F9-4b Prueba nocturna de un lote de 10 tareas), partes TASK-091a, TASK-091b en la rama feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t.

`crates/tc2/tests/lote.rs` con dobles: 10 tareas con una en rojo, una con CRITICO y una dependiente; mutacion de la puerta forzada a verde; diario con motivo y dependientes; muerte tras merge y `--reanudar` sin repetir. 45 min, sin red ni gasto.

Objetivo de la tarea entera:

> Prueba nocturna: lote de 10 tareas reales desatendido en un repo de pruebas (RR-18)
>
> Tarea F9-4b del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F4-8, F9-4.
>
> Contexto (Carlos, 2026-11-14, RR-18, imprescindible): hoy se hace por instrucción al agente («arrancar consecutivamente TASK-xxx a TASK-yyy, sin trocear y aceptando las recomendaciones en todas las preguntas») en ToolsaWeb, OpenDockTrading y TaskCode, para listas de documentación o programación que no necesitan revisión humana hasta el final, o para dejar trabajo por la noche. Diseño propuesto (P13 del plan): rama `lote/<nombre>` desde develop; cada tarea pasa sus puertas automáticas y se integra en la rama del lote (la siguiente ve el código de la anterior); al final un único PR del lote contra develop que aprueba la persona. Solo carriles permitidos; una tarea en rojo o con un CRÍTICO/IMPORTANTE sin resolver se aparta con sus dependientes y el lote sigue; nunca se integra nada en rojo. Presupuesto de tiempo y tokens; `--reanudar` sin repetir; informe de la mañana (terminadas, apartadas y por qué, hallazgos sin corregir, tokens, tiempo). Lo ejecuta el CLI de forma determinista, no el agente. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5 bis.

## Criterios de aceptacion

- [ ] lote.rs lleva un lote de 10 tareas con una en rojo, una con CRITICO y una dependiente: integra las demas, aparta esas tres con su motivo en el diario y nunca integra en rojo (mutacion de la puerta forzada a verde: rojo)
- [ ] lote.rs mata el lote tras un merge y antes de `integrada`; `tc2 lote --reanudar` reconcilia sin repetir la integracion

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T13:36:53Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T21:45:03Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-15T21:45:04Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T13:40:10Z | diseno | agente:affaea9b33fd812e3,a472cc6ba0a03475d,a4be94cea5b3d515b,af9859f76632c1a58 | 34 | 143871 | 361698 | 16289 | 26 | 521892 | - | - |
