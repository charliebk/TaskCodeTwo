---
formato: 2
id: "TASK-287"
titulo: "tc2 criterios con tarea.md en CRLF y test de la seccion en singular"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-287-tc2-criterios-con-tarea-md-en-crlf-y"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-28T00:33:38Z"
  nivel: "repo"
  n: 276
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 154]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-28"
actualizado: "2026-12-28"
dependencias: ["TASK-261"]
---
## Objetivo

MENOR H1-H3 de la revision de la TASK-261: con un tarea.md en CRLF y un objetivo de dos lineas, tc2 criterios rechaza con caracter-de-control porque valida el objetivo ya escrito; la seccion reescrita queda en LF; y ningun test cubre ## Ronda extra junto a ## Rondas extra.

## Criterios de aceptacion

- [ ] criterios acepta un tarea.md CRLF con objetivo de varias lineas y valida solo los criterios nuevos (test)
- [ ] La seccion de criterios reescrita conserva CRLF (test)
- [ ] Un tarea.md con ## Ronda extra y ## Rondas extra anade en la plural y mata el mutante de la condicion (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
