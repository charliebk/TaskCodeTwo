---
formato: 2
id: "TASK-258"
titulo: "finish por POST del panel con una tarea y la punta de la rama exigida"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-258-finish-por-post-del-panel-con-una-tarea"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T16:32:00Z"
  nivel: "carril+complejidad+tamano"
  n: 8
  por_fase: {implementacion: [57, 96], rondas: [0, 0], cierre: [27, 60]}
  total: [99, 163]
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

## Autorrevision

- 4D — 109a841a: helper buscado (version_de_la_rama, merge_de_la_rama, motivo version-cambiada, Verbo::orden, Fijo.durante, Apunta), usos buscados (paso/integrar en terminar, post_trabajo, dialogos en trabajo.rs, aprobar.rs), criterios citados (F11-1 decision 1 adenda TASK-246, N2/N5), 9 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T15:49:10Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T15:57:40Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T16:32:00Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T17:45:06Z | review | automatico | agente | 0.1.0-rc.1 |
