---
formato: 2
id: "TASK-232"
titulo: "fricciones parte b: rondas locales y linea 4D de la autorrevision (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-232-fricciones-parte-b-rondas-locales-y"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M03", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/hallazgos.rs", "desviacion:crates/tc2/src/i18n/catalogo/revision.rs", "desviacion:crates/tc2/src/lib.rs", "diluvio:786/750"]}
estimacion:
  calculada: "2026-12-20T17:13:27Z"
  nivel: "carril"
  n: 5
  por_fase: {implementacion: [65, 89], rondas: [0, 0], cierre: [63, 81]}
  total: [141, 141]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Troceo de TASK-225 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-225, seccion Troceo; lista de fricciones en el cuerpo de TASK-225. Parte b: fricciones 13 y 15.

## Criterios de aceptacion

- [ ] tc2 autorrevision acepta una linea 4D con detalle y, si la rechaza, dice que formato espera (test)
- [ ] En modo local, la segunda revision guarda ronda=2 y los abiertos de la ronda anterior se pasan al revisor sin CI (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 6228fe69: helper buscado (leer_linea_4d ampliada en su sitio, informes_de_la_tarea extraida de informes_de_ultima_ronda, ronda::decidir reutilizada), usos buscados (linea_4d, autorrevision_4d, informes_de_ultima_ronda, quitar_hermano_json), criterios citados (1, 2, R2-M1 de la 231), 6 tests mutados
- 4D ronda 2 — 38804a43: helper buscado (git::es_ancestro reutilizado como oraculo de anterior_local, sin segundo desempate), usos buscados (llamadas a anterior_local en orden.rs y revision/mod.rs), criterios citados (H1, H2, H3, H4), 5 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:09Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:17:29Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T17:13:27Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T19:10:39Z | review | automatico | agente | 0.1.0-rc.1 |
