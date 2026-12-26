---
formato: 2
id: "TASK-267"
titulo: "Decisiones estructuradas del plan (decisiones.yml y respuestas.yml)"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-267-decisiones-estructuradas-del-plan"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:36:16Z"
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
dependencias: ["TASK-265", "TASK-261"]
---
## Objetivo

decisiones.yml y respuestas.yml, approve --elecciones/--troceo y troceo materializado en la transaccion (ADR F11-2, adenda F1-9). Puertas nuevas en puerta_de y campo decisiones[] del contrato.

## Criterios de aceptacion

- [ ] Un gesto firma id, version y hash de respuestas (test)
- [ ] El troceo aprobado da de alta las partes (test)
- [ ] Puertas eleccion, troceo, ronda-extra e hito en puerta_de (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
