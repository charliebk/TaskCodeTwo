---
formato: 2
id: "TASK-300"
titulo: "T-E confirmacion remota: finish --confirmar github"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-300-t-e-confirmacion-remota-finish-confirmar"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-30T23:03:49Z"
  nivel: "repo"
  n: 293
  por_fase: {implementacion: [45, 75], rondas: [0, 36], cierre: [36, 63]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2026-12-30"
dependencias: ["TASK-299", "TASK-298"]
---
## Objetivo

ADR F11-3 (TASK-295), D6: finish --confirmar github con verbo=finish y version=<punta>, de una sola tarea, comprobando D4 y la punta en el punto de uso.

## Criterios de aceptacion

- [ ] finish remoto integra con review valida y rechaza version-cambiada con la punta movida (tests)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
