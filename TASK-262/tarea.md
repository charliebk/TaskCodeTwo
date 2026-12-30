---
formato: 2
id: "TASK-262"
titulo: "Diagnosticar el hueco de tokens de las tareas cerradas desde el 2026-12-19"
tipo: "fix"
sprint: 11
etiquetas: []
complejidad: null
carril: "fix"
estado: "en-diseno"
motivo: null
plan_aprobado: true
rama: "fix/task-262-diagnosticar-el-hueco-de-tokens-de-las"
asignado_a: null
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:token"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T00:59:32Z"
  nivel: "repo"
  n: 274
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 154]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-30"
dependencias: []
---
## Objetivo

La TASK-213 midio 38 de 276 tareas terminadas de TaskCodeTwo con tokens null desde el 2026-12-19 (y usd_micro null en todas por falta de tarifa o modelo). Averiguar la causa y corregir el registro de coste para que el dashboard no se aplane.

## Criterios de aceptacion

- [ ] Causa documentada con evidencia y corregida, o motivo para no corregir
- [ ] Las tareas cerradas tras el arreglo registran tokens de todas sus fases (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T21:27:30Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T21:39:47Z | approve | automatico | persona | 0.1.0-rc.1 |
