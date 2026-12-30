---
formato: 2
id: "TASK-301"
titulo: "T-F confirmacion remota: enlace pendiente en la bandeja del panel"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-301-t-f-confirmacion-remota-enlace-pendiente"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-30T23:04:03Z"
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
dependencias: ["TASK-299"]
---
## Objetivo

ADR F11-3 (TASK-295): el panel muestra en la bandeja las confirmaciones remotas pendientes con su enlace al PR (opcional).

## Criterios de aceptacion

- [ ] La bandeja lista la confirmacion pendiente con su enlace (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
