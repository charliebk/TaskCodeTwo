---
formato: 2
id: "TASK-238"
titulo: "la CI reconoce las ramas chore de las tareas"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: "simple"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-238-la-ci-reconoce-las-ramas-chore-de-las"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-20T22:24:32Z"
  nivel: "repo"
  n: 247
  por_fase: {implementacion: [45, 66], rondas: [0, 43], cierre: [37, 61]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: ["TASK-233"]
---
## Objetivo

Que carril.yml y revision-ia.yml casen las ramas chore/task-NNN-* del tipo chore que añadio la TASK-233, sacado de ella porque tocar .github sube el carril a riesgo-alto.

## Criterios de aceptacion

- [ ] Los regex de rama de tarea de .github/workflows/carril.yml y revision-ia.yml (dos sitios) y docs/ci/carril.md incluyen chore.
- [ ] Un test de lint en crates/tc2/tests/carril.rs comprueba que esos regex cubren todos los TIPOS salvo release; quitar chore de un regex lo pone en rojo.

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
