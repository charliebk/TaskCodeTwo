---
formato: 2
id: "TASK-229"
titulo: "doctor parte b: aviso del worktree de estado con cambios sin guardar (troceo de TASK-210)"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "doctor"]
complejidad: "media"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-229-doctor-parte-b-aviso-del-worktree-de"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M03", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/estado/sin_guardar.rs"]}
estimacion:
  calculada: "2026-12-20T09:04:11Z"
  nivel: "repo"
  n: 243
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 60]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Troceo de TASK-210 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-210, seccion Troceo. Parte 210b: criterios 2 y 3 de TASK-210. Decision de Carlos: el aviso sale tambien en status y board, no solo en doctor.

## Criterios de aceptacion

- [ ] tc2 doctor, tc2 status y tc2 board avisan con un arreglo no destructivo cuando el worktree de estado tiene cambios sin guardar, p. ej. un fichero borrado (test)
- [ ] docs/guia.md y docs/guia.en.md avisan de no cambiar el principal a un commit anterior a la migracion con tareas/ montado, con el test de referencia.rs ajustado si aplica

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 3e8602da: helper buscado, usos buscados, criterios citados, 5 tests mutados
- 4D ronda 2 — d3008594: helper buscado, usos buscados, criterios citados, 6 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:48:37Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:05:35Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T09:04:11Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T10:08:56Z | review | automatico | agente | 0.1.0-rc.1 |
