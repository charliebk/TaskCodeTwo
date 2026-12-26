---
formato: 2
id: "TASK-262"
titulo: "Diagnosticar el hueco de tokens de las tareas cerradas desde el 2026-12-19"
tipo: "fix"
sprint: 11
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-262-diagnosticar-el-hueco-de-tokens-de-las"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T00:59:32Z"
  nivel: "repo"
  n: 274
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 154]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-26"
dependencias: []
---
## Objetivo

La TASK-213 midio 38 de 276 tareas terminadas de TaskCodeTwo con tokens null desde el 2026-12-19 (y usd_micro null en todas por falta de tarifa o modelo). Averiguar la causa y corregir el registro de coste para que el dashboard no se aplane.

## Criterios de aceptacion

- [ ] Causa documentada con evidencia y corregida, o motivo para no corregir
- [ ] Las tareas cerradas tras el arreglo registran tokens de todas sus fases (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
