---
formato: 2
id: "TASK-289"
titulo: "finish confirmado: test del confirmador real por el binario y rechazos en la referencia"
tipo: "fix"
sprint: 0
etiquetas: ["panel", "seguridad"]
complejidad: "simple"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-289-finish-confirmado-test-del-confirmador"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-29T17:57:48Z"
  nivel: "repo"
  n: 284
  por_fase: {implementacion: [45, 74], rondas: [0, 37], cierre: [37, 64]}
  total: [99, 154]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-29"
actualizado: "2026-12-29"
dependencias: ["TASK-258"]
---
## Objetivo

Seguimiento de la TASK-258 (H1 y observaciones de su revision): volver a fijar que finish --confirmar so lanzado por el binario usa el confirmador real (tarea con rama en el fixture, motivo del canario), documentar en la ayuda de finish los rechazos sin-punta, version-cambiada y carril-no-soportado, y rechazar el hotfix confirmado antes de pedir el gesto.

## Criterios de aceptacion

- [ ] Un test por el binario con tarea con rama da el motivo del canario en finish --confirmar so (test, comprobado por mutacion en lib.rs)
- [ ] La ayuda de finish y docs/referencia nombran los rechazos del camino confirmado
- [ ] Un hotfix con --confirmar so se rechaza sin pedir el gesto (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
