---
formato: 2
id: "TASK-234"
titulo: "fricciones parte d: devolver al plan, rama heredada y avisos falsos de review (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-234-fricciones-parte-d-devolver-al-plan-rama"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-20T00:47:07Z"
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

Troceo de TASK-225 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-225, seccion Troceo; lista de fricciones en el cuerpo de TASK-225. Parte d: fricciones 1, 2, 3 (tc2 identidad sin personas.yml, decision de Carlos: entra aqui) y 7; cierra la tabla de la lista entera.

## Criterios de aceptacion

- [ ] Hay una orden idempotente para devolver una tarea al plan que rechaza con cambios sin commit (test)
- [ ] tc2 identidad funciona sin personas.yml (test)
- [ ] Cada friccion de la lista de TASK-225 queda corregida o con su motivo de no hacerlo en el Resultado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
