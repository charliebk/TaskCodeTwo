---
formato: 2
id: "TASK-281"
titulo: "Los lectores de rondas extra solo cuentan lo que escribe tc2 ronda-extra"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-281-los-lectores-de-rondas-extra-solo"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-27T21:33:17Z"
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
dependencias: ["TASK-261"]
---
## Objetivo

Seguimiento de la TASK-261 (S1): tope_efectivo (hallazgos/ronda.rs) cuenta cualquier linea de ## Rondas extra sin mirar quien la escribio. Que solo cuente las lineas de commits anotados por tc2 ronda-extra, sin bajar el tope de las secciones anteriores a un corte.

## Criterios de aceptacion

- [ ] Una linea anadida con un commit sin la anotacion ronda-extra no sube el tope (test)
- [ ] Las secciones anteriores al corte y los fixtures corpus-016 mantienen su cuenta (test)
- [ ] tc2 doctor avisa de commits sin anotacion de tc2 que tocan ## Rondas extra (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
