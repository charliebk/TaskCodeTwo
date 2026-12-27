---
formato: 2
id: "TASK-275"
titulo: "Accion > Asignar: propuesta y confirmacion del responsable"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-275-accion-asignar-propuesta-y-confirmacion"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:37:08Z"
  nivel: "repo"
  n: 275
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-27"
dependencias: ["TASK-265", "TASK-273", "TASK-274", "TASK-134", "TASK-286"]
---
## Objetivo

Propuesta de reparto con sus avisos; el responsable la ajusta y confirma con un lote de reasignar --confirmar so (ADR F11-2, pieza 6). El agente nunca asigna.

## Criterios de aceptacion

- [ ] El agente no puede asignar (test)
- [ ] Solo un responsable confirma (test)
- [ ] Esperas y solapes visibles antes del gesto (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
