---
formato: 2
id: "TASK-270"
titulo: "Editor del plan en Accion"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-270-editor-del-plan-en-accion"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:36:35Z"
  nivel: "repo"
  n: 275
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-26"
dependencias: ["TASK-264", "TASK-268"]
---
## Objetivo

GET del plan, editor Markdown y Guardar mi version por tc2 plan guardar con trailer Origen: panel (ADR F11-2, pieza 3). Guardar no pide Hello; la decision es el approve sobre ese blob.

## Criterios de aceptacion

- [ ] Guardar crea un Plan-Blob nuevo y la tarea vuelve a la bandeja (test)
- [ ] Vista previa sin v-html (test)
- [ ] GET del plan tambien en modo lectura (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
