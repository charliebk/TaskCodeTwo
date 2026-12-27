---
formato: 2
id: "TASK-277"
titulo: "Entradas de proyecto existente y migracion desde la lanzadora"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-277-entradas-de-proyecto-existente-y"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:37:20Z"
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
dependencias: ["TASK-265", "TASK-272", "TASK-276", "TASK-284"]
---
## Objetivo

Asistentes de tres pasos sobre tc2 init y tc2 actualizar (ADR F11-2, entradas b y c): inventario sin escribir, lista local o publicado y gesto solo para lo publicable.

## Criterios de aceptacion

- [ ] Ningun efecto publicado sin su gesto propio (test)
- [ ] Migracion a medias pintada (test)
- [ ] Local y publicado separados en el paso 2 (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
