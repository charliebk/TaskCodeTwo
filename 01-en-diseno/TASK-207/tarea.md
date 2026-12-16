---
id: TASK-207
titulo: "el lote no integra con la verificacion en rojo"
tipo: fix
sprint: 0
etiquetas: [cli, github, seguridad]
complejidad: simple
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: fix/task-207-el-lote-no-integra-con-la-verificacion-e
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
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
