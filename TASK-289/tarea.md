---
formato: 2
id: "TASK-289"
titulo: "finish confirmado: test del confirmador real por el binario y rechazos en la referencia"
tipo: "fix"
sprint: 0
etiquetas: ["panel", "seguridad"]
complejidad: "simple"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-289-finish-confirmado-test-del-confirmador"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-30T16:33:27Z"
  nivel: "carril+complejidad+tamano"
  n: 5
  por_fase: {implementacion: [56, 90], rondas: [0, 0], cierre: [9, 10]}
  total: [65, 143]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-29"
actualizado: "2026-12-30"
dependencias: ["TASK-258"]
---
## Objetivo

Seguimiento de la TASK-258 (H1 y observaciones de su revision): volver a fijar que finish --confirmar so lanzado por el binario usa el confirmador real (tarea con rama en el fixture, motivo del canario), documentar en la ayuda de finish los rechazos sin-punta, version-cambiada y carril-no-soportado, y rechazar el hotfix confirmado antes de pedir el gesto.

## Criterios de aceptacion

- [ ] Un test por el binario con tarea con rama da el motivo del canario en finish --confirmar so (test, comprobado por mutacion en lib.rs)
- [ ] La ayuda de finish y docs/referencia nombran los rechazos del camino confirmado
- [ ] Un hotfix con --confirmar so se rechaza sin pedir el gesto (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — bde89835: helper buscado (rechazo_de_rama, HOTFIX_CONFIRMADO reutilizados en carril_confirmado; paso usa el mismo helper), usos buscados (paso y leer(tras) de terminar_confirmado_con_tokens), criterios citados (CA del confirmador real, ayuda con los tres rechazos, hotfix antes del gesto), 8 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T13:05:03Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T13:12:02Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T16:33:27Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T17:36:13Z | review | automatico | agente | 0.1.0-rc.1 |
