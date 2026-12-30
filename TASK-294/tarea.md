---
formato: 2
id: "TASK-294"
titulo: "Rellenar los tokens de las tareas cerradas sin coste desde el 2026-12-19"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-294-rellenar-los-tokens-de-las-tareas"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-30T21:39:16Z"
  nivel: "repo"
  n: 293
  por_fase: {implementacion: [45, 75], rondas: [0, 36], cierre: [36, 63]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2026-12-30"
dependencias: ["TASK-262"]
---
## Objetivo

Seguimiento de la TASK-262 (D9): 58 tareas cerradas por tc2 desde el 2026-12-19 tienen los tres tokens a null. Con la lectura de subagentes por tarea de la TASK-262 (agentes_de_tarea), rellenar sus filas agente:, tokens por fase y ## Modelos desde las transcripciones de Claude Code antes de que se borren (cleanupPeriodDays, 30 dias por defecto).

## Criterios de aceptacion

- [ ] Orden o modo explicito que rellena tareas terminadas sin coste, idempotente y sin tocar las que ya tienen tokens (test)
- [ ] Relleno aplicado en TaskCodeTwo con el recuento antes y despues documentado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
