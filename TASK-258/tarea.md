---
formato: 2
id: "TASK-258"
titulo: "finish por POST del panel con una tarea y la punta de la rama exigida"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "en-diseno"
motivo: null
plan_aprobado: true
rama: "feature/task-258-finish-por-post-del-panel-con-una-tarea"
asignado_a: null
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-25T21:51:56Z"
  nivel: "repo"
  n: 273
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-25"
actualizado: "2026-12-29"
dependencias: ["TASK-246"]
---
## Objetivo

Seguimiento de la TASK-246: permitir finish desde el panel por POST solo con N=1, comprobando antes de integrar que la punta de la rama es la confirmada en el desafio (hoy terminar_confirmado no la revalida y sin rama vale '-').

## Criterios de aceptacion

- [ ] finish por POST con N mayor que 1 se rechaza (test)
- [ ] Si la punta de la rama cambia tras el gesto, finish se rechaza sin integrar (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T15:49:10Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T15:57:40Z | approve | automatico | persona | 0.1.0-rc.1 |
