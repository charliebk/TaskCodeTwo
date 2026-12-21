---
formato: 2
id: "TASK-244"
titulo: "F11-9a Bandeja Pendiente de ti en tc2 panel --json"
tipo: "feature"
sprint: 11
etiquetas: ["panel"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-244-f11-9a-bandeja-pendiente-de-ti-en-tc2"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-21T19:36:07Z"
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
dependencias: ["TASK-240"]
---
## Objetivo

Parte a de la TASK-223 (troceada por la regla de una hora; plan en tareas/TASK-223/planificacion/plan-final.md, seccion Troceo, Parte a): la bandeja de tareas que esperan a la persona (puertas approve y merge-pr), solo lectura.

## Criterios de aceptacion

- [ ] tc2 panel --json trae pendiente_de_ti con exactamente las tareas en puerta approve y merge-pr de la rama de estado (test)
- [ ] La bandeja reutiliza auto::fase::Paso::Puerta, sin un segundo clasificador (Regla 4D)
- [ ] El contrato v1 solo crece de forma aditiva: no cambia ni quita campos existentes (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
