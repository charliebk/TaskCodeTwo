---
formato: 2
id: "TASK-265"
titulo: "Confirmar so en todas las ordenes de persona"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-265-confirmar-so-en-todas-las-ordenes-de"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:36:01Z"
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
dependencias: ["TASK-264", "TASK-258", "TASK-259"]
---
## Objetivo

Desafio con verbo y camino Hello para approve --pedir-cambios, reasignar, liberar, dependencias, confiar, init y actualizar --plan (ADR F11-2). fetch y comparacion de la version remota antes del gesto.

## Criterios de aceptacion

- [ ] Cada orden rechaza sin firma valida (test)
- [ ] Version remota distinta da version-cambiada antes del gesto (test)
- [ ] El desafio nombra el verbo (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
