---
id: TASK-207
titulo: "el lote no integra con la verificacion en rojo"
tipo: fix
sprint: 0
etiquetas: [cli, github, seguridad]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-207-el-lote-no-integra-con-la-verificacion-e
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 876667
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-16
dependencias: []
---
## Objetivo

tc2 lote integra una tarea cuyo check verificacion del sha revisado esta en failure si revision-ia dice verde (TASK-091b, segunda ejecucion: TASK-917 integrada con verificacion failure). La puerta de integracion del lote debe exigir verificacion en success y apartar la tarea con verificacion-en-rojo si no.

## Criterios de aceptacion
- [ ] con revision-ia verde y el check verificacion del sha revisado en failure (o ausente), tc2 lote no integra la tarea y la aparta con motivo verificacion-en-rojo, y sus dependientes con depende-de-apartada; test con dobles en lote.rs y mutacion (quitar la comprobacion: rojo)
- [ ] con verificacion en success el lote integra como hoy: los tests existentes de lote.rs siguen en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T00:10:24Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T00:14:08Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-16T00:14:41Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T00:14:07Z | diseno | agente:aac61b89d12303086 | 34 | 72439 | 789189 | 15005 | 26 | 876667 | - | - |
