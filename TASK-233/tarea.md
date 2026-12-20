---
formato: 2
id: "TASK-233"
titulo: "fricciones parte c: tokens por fase y tipo chore (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-233-fricciones-parte-c-tokens-por-fase-y"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-20T00:47:02Z"
  nivel: "repo"
  n: 239
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Troceo de TASK-225 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-225, seccion Troceo; lista de fricciones en el cuerpo de TASK-225. Parte c: fricciones 6 y 16.

## Criterios de aceptacion

- [ ] finish registra los tokens por fase cuando los recibe y el resumen F8-7 los muestra (test)
- [ ] tc2 new acepta --tipo chore con su carril (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
