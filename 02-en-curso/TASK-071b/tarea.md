---
id: TASK-071b
titulo: "ensayo cronometrado de la guia y marketplace (parte b de TASK-071)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 159061
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-13
actualizado: 2026-12-13
dependencias: [TASK-071a]
---
## Objetivo

Parte b del troceo de TASK-071 (F9-9a Prueba de instalacion en maquinas limpias), partes TASK-071a, TASK-071b en la rama feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas.

Objetivo: un subagente sin contexto sigue solo `docs/guia.md` desde un repo E2E preparado hasta tarea terminada (con la aprobacion del PR de Carlos), con inicio y fin en UTC, ordenes, esperas restadas y tiempo neto; el marketplace queda como hallazgo N6 con su tarea de seguimiento, y el `## Resultado` lleva la tabla sistema × canal.

## Criterios de aceptacion
- [ ] Ensayo de `docs/guia.md` con un subagente sin contexto: inicio y fin en UTC, ordenes, esperas restadas y tiempo neto en `## Resultado`
- [ ] Hallazgo del marketplace (N6) con evidencia y tarea de seguimiento creada
- [ ] `## Resultado` con la tabla sistema × canal (ejecutable, linea, marketplace) y cada celda «verificado en <runner>» o «no verificado — <motivo>»

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T13:13:27Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T13:15:43Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T13:15:44Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T13:15:43Z | diseno | agente:a45493482da631067 | 14 | 33530 | 113416 | 12101 | 9 | 159061 | - | - |
