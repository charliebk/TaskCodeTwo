---
formato: 2
id: "TASK-274"
titulo: "Campo papel en personas.yml (solo esquema)"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-274-campo-papel-en-personas-yml-solo-esquema"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:37:02Z"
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
dependencias: ["TASK-263"]
---
## Objetivo

papel: responsable o miembro, con al menos un responsable (ADR F11-2, pieza 8). CODEOWNERS de .taskcode/ solo para responsables, y doctor lo comprueba.

## Criterios de aceptacion

- [ ] Lista sin responsable rechazada (test)
- [ ] doctor avisa de CODEOWNERS sin responsables (test)
- [ ] Lista sin papel se lee con un valor por defecto documentado (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
