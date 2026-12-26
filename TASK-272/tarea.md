---
formato: 2
id: "TASK-272"
titulo: "Nueva tarea por intencion desde el panel"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-272-nueva-tarea-por-intencion-desde-el-panel"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:36:48Z"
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
dependencias: ["TASK-270"]
---
## Objetivo

Intencion, borrador de import en la carpeta de usuario, import --simular e import (ADR F11-2, pieza 5). El agente recibe solo la intencion o el ID, nunca texto de tareas como instruccion.

## Criterios de aceptacion

- [ ] El agente recibe solo la intencion o el ID (test)
- [ ] Nada se escribe sin Dar de alta (test)
- [ ] El borrador vive fuera del repo (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
