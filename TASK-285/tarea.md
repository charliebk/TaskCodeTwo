---
formato: 2
id: "TASK-285"
titulo: "finish exige persona siempre"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-285-finish-exige-persona-siempre"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-27T21:46:42Z"
  nivel: "repo"
  n: 275
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-27"
actualizado: "2026-12-27"
dependencias: ["TASK-263"]
---
## Objetivo

Cerrar el seguimiento de la adenda TASK-245 de F11-1: tc2 finish exige la identidad persona por cualquier camino, no solo en el confirmado. Es bloqueante de la consola del agente embebida (contencion C1 del ADR F11-2).

## Criterios de aceptacion

- [ ] finish lanzado sin TTY y sin --confirmar so se rechaza con identidad rol=persona (test)
- [ ] finish de la persona por terminal sigue igual (test)
- [ ] finish --confirmar so sin cambios (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
