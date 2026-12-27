---
formato: 2
id: "TASK-284"
titulo: "Ordenes tc2 hito del hito de decisiones (F1-18)"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-284-ordenes-tc2-hito-del-hito-de-decisiones"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-27T21:46:36Z"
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
dependencias: ["TASK-265"]
---
## Objetivo

Construir tc2 hito proponer, tc2 hito abrir --desde <propuesta> y tc2 hito no-necesario segun la D4a de F1-18, con firma de persona por TTY o --confirmar so. Son las ordenes que lanzan los recorridos (b) y (c) del ADR F11-2; approve --hito (F4-3) no se toca.

## Criterios de aceptacion

- [ ] hito abrir --desde crea las tareas y el registro hito-decisiones.yml firmado (test)
- [ ] hito no-necesario deja el estado no-necesario firmado (test)
- [ ] Lanzadas por el agente se rechazan con requiere-persona (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
