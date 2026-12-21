---
formato: 2
id: "TASK-243"
titulo: "F11-3b Coste por tarea en tc2 panel --json"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "coste"]
complejidad: "simple"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-243-f11-3b-coste-por-tarea-en-tc2-panel-json"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-21T16:44:48Z"
  nivel: "repo"
  n: 252
  por_fase: {implementacion: [45, 67], rondas: [0, 43], cierre: [37, 63]}
  total: [96, 146]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-21"
actualizado: "2026-12-21"
dependencias: ["TASK-242"]
---
## Objetivo

Parte b de la TASK-131 (troceada por la regla de una hora; plan en tareas/TASK-131/planificacion/plan-final.md, seccion Troceo, Parte b): tc2 panel --json expone el coste de metricas::coste en tareas[].coste y en coste raiz, solo aditivo al contrato v1.

## Criterios de aceptacion

- [ ] tc2 panel --json da tareas[].coste por fase (modelo, tokens, usd_micro, exacto, estimado) y un coste raiz con el total, equivalente_api y fuente_tarifa (test)
- [ ] El total raiz es la suma exacta de las tareas y los campos existentes del contrato v1 no cambian (test)
- [ ] Adenda al ADR F11-1 que nombra metricas::coste como dueno de los campos nuevos

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
