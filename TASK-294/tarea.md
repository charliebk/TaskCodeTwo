---
formato: 2
id: "TASK-294"
titulo: "Rellenar los tokens de las tareas cerradas sin coste desde el 2026-12-19"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-294-rellenar-los-tokens-de-las-tareas"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:token"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2027-01-01T22:05:37Z"
  nivel: "carril+complejidad+tamano"
  n: 5
  por_fase: {implementacion: [60, 64], rondas: [0, 0], cierre: [17, 52]}
  total: [77, 117]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2027-01-01"
dependencias: ["TASK-262"]
---
## Objetivo

Seguimiento de la TASK-262 (D9): 58 tareas cerradas por tc2 desde el 2026-12-19 tienen los tres tokens a null. Con la lectura de subagentes por tarea de la TASK-262 (agentes_de_tarea), rellenar sus filas agente:, tokens por fase y ## Modelos desde las transcripciones de Claude Code antes de que se borren (cleanupPeriodDays, 30 dias por defecto).

## Criterios de aceptacion

- [ ] Orden o modo explicito que rellena tareas terminadas sin coste, idempotente y sin tocar las que ya tienen tokens (test)
- [ ] Relleno aplicado en TaskCodeTwo con el recuento antes y despues documentado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 53bb408b: helper buscado (agentes_de_tarea, anotar_agentes, tokens_por_fase, subagente de tests movido a comun), usos buscados (finish, modelos), criterios citados (D1-D8), 6 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2027-01-01T20:41:46Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2027-01-01T20:53:54Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2027-01-01T22:05:37Z | start | automatico | agente | 0.1.0-rc.1 |
| 2027-01-01T23:12:30Z | review | automatico | agente | 0.1.0-rc.1 |
