---
formato: 2
id: "TASK-268"
titulo: "Bandeja de decisiones en Accion"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-268-bandeja-de-decisiones-en-accion"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:36:22Z"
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
dependencias: ["TASK-265", "TASK-266", "TASK-267"]
---
## Objetivo

Bandeja con el contador del contrato, dialogos_esperados, aviso de sensor facial y antiguedad del ultimo fetch (ADR F11-2, pieza 2). Absorbe la TASK-260 reescrita como aviso.

## Criterios de aceptacion

- [ ] Cada tipo de decision lanza su hijo --confirmar so (test con los dobles de la TASK-245)
- [ ] Con sensor facial avisa y ensena dialogos_esperados (test)
- [ ] Lote solo en approve y elegir, con tope 5 (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
