---
formato: 2
id: "TASK-271"
titulo: "Consola del agente embebida (solo si la PoC N6 da entra)"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-271-consola-del-agente-embebida-solo-si-la"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:36:42Z"
  nivel: "repo"
  n: 275
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-27"
dependencias: ["TASK-264", "TASK-269", "TASK-285"]
---
## Objetivo

panel::consola, rutas, UI y contenciones C1 a C5, con Trabajo > Actividad del agente (ADR F11-2, pieza 4). El panel es la ventana de la sesion; la verdad es la transcripcion .jsonl. Si la N6 falla, pasa a despues de la 2.0.0.

## Criterios de aceptacion

- [ ] Cada contencion C1 a C5 con su test
- [ ] --sin-consola la quita (test)
- [ ] Sin las opciones de contencion no lanza (test con claude doble)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
