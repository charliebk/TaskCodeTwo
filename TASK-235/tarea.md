---
formato: 2
id: "TASK-235"
titulo: "check carril parte a: puerta del plan aprobado en tc2 carril (troceo de TASK-180b)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-235-check-carril-parte-a-puerta-del-plan"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-20T00:47:22Z"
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
dependencias: ["TASK-180a"]
---
## Objetivo

Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte a: busqueda del approve en git/estado.rs, --base/--rama/--firma en tc2 carril, puerta con cuenta_como_aprobacion y Plan-Blob; hotfix y riesgo alto salen en rojo con motivo hasta la parte c.

## Criterios de aceptacion

- [ ] el check carril sale en rojo en funcionalidad o riesgo alto sin la aprobacion del plan (test de fixture)
- [ ] con las puertas cumplidas el check carril sale en verde (test de fixture)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
