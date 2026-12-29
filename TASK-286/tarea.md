---
formato: 2
id: "TASK-286"
titulo: "reasignar solo por persona: el agente nunca asigna"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-286-reasignar-solo-por-persona-el-agente"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M02", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T14:30:02Z"
  nivel: "carril"
  n: 17
  por_fase: {implementacion: [89, 107], rondas: [0, 0], cierre: [52, 85]}
  total: [141, 180]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-27"
actualizado: "2026-12-29"
dependencias: ["TASK-263"]
---
## Objetivo

Quitar al agente del dueno el camino de tc2 reasignar (D3a de la TASK-081, ciclo/liberar.rs), segun la decision 6 de Carlos en el ADR F11-2. liberar de la tarea propia por su agente y start sobre una tarea libre siguen permitidos.

## Criterios de aceptacion

- [ ] reasignar lanzado por el agente del dueno se rechaza con requiere-persona (test)
- [ ] La persona duena reasigna por TTY (test)
- [ ] liberar de la propia por su agente sigue permitido (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 95d93062: helper buscado (Dejar::permiso, Fallo::de_tarea, como_persona, identidad::exigir_persona descartado por motivo), usos buscados (reasignar en tests liberar/estimacion/progreso y lib.rs:740), criterios citados (N20, decision 6 F11-2, D3a TASK-081), 8 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T13:26:52Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T13:32:35Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T14:30:02Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T15:37:58Z | review | automatico | agente | 0.1.0-rc.1 |
