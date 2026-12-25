---
formato: 2
id: "TASK-260"
titulo: "Rechazar lotes de mas de una tarea con Windows Hello facial"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "seguridad"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-260-rechazar-lotes-de-mas-de-una-tarea-con"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-25T21:52:13Z"
  nivel: "repo"
  n: 273
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-25"
actualizado: "2026-12-25"
dependencias: ["TASK-246", "TASK-257"]
---
## Objetivo

Seguimiento de las TASK-246 y TASK-257: con un sensor facial de Windows Hello activo, el lote convierte la presencia en N aprobaciones; rechazar lotes de mas de una tarea en ese caso o pedirlo como decision de Carlos.

## Criterios de aceptacion

- [ ] Con sensor facial detectado, un lote de mas de una tarea se rechaza con motivo propio (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
