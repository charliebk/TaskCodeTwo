---
formato: 2
id: "TASK-261"
titulo: "Orden de tc2 para reescribir criterios de una tarea con permiso de la persona"
tipo: "feature"
sprint: 11
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-261-orden-de-tc2-para-reescribir-criterios"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T00:59:25Z"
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

Friccion de la TASK-213 (hallazgo 44): tc2 no tiene orden para cambiar los criterios de aceptacion de una tarea planificada y tareas/ no se edita a mano; la eleccion de vistas de Carlos solo se puede aplicar al planificar las TASK-133, 134 y 135. Tambien la ronda extra de la TASK-245 se escribio a mano (hallazgo 43).

## Criterios de aceptacion

- [ ] Una orden de tc2 reescribe los criterios de una tarea no empezada, con commit firmado y rol persona o decision anotada (test)
- [ ] Una orden de tc2 anota una ronda extra en ## Rondas extra con quien la autoriza (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
