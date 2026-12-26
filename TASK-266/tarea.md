---
formato: 2
id: "TASK-266"
titulo: "Cerrojo de confirmacion por usuario"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-266-cerrojo-de-confirmacion-por-usuario"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:36:09Z"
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
dependencias: []
---
## Objetivo

confirmacion.lock pasa de por clon a por usuario, para que dos clones no intercalen dialogos de Hello (ADR F11-2, pieza 2).

## Criterios de aceptacion

- [ ] Dos clones a la vez: el segundo sale confirmacion-ocupada sin dialogo (test)
- [ ] El cerrojo se libera al terminar o morir el hijo (test)
- [ ] Un cerrojo huerfano de un proceso muerto no bloquea (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
