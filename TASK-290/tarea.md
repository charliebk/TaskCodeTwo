---
formato: 2
id: "TASK-290"
titulo: "Trailers del lote: claves reservadas en el sello y tests del agrupado"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "simple"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-290-trailers-del-lote-claves-reservadas-en"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-30T18:15:43Z"
  nivel: "carril+complejidad+tamano"
  n: 6
  por_fase: {implementacion: [55, 90], rondas: [0, 0], cierre: [9, 24]}
  total: [71, 143]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-29"
actualizado: "2026-12-30"
dependencias: ["TASK-259"]
---
## Objetivo

Seguimiento de la TASK-259 (H1-H3 de su revision): fijo_valido rechaza claves reservadas del sello (Plan-Blob, Operacion y las de trailers) para que el punto de firma cumpla lo que promete el ADR, y tests que fijen el instante mas nuevo del lote y la deduplicacion por k en lotes_a_avisar.

## Criterios de aceptacion

- [ ] Un fijo con clave Plan-Blob u Operacion se rechaza con trailer-invalido sin commit-tree (test)
- [ ] lotes_a_avisar toma el instante del commit mas nuevo del lote (test que mata el mutante min)
- [ ] Una k repetida en un lote no cuenta dos veces (test que mata el mutante de la deduplicacion)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — e877df4c: helper buscado (fijo_valido ampliado, sin segundo predicado; PLAN_BLOB y ANOTACION reutilizadas, ANOTACION reexportada), usos buscados (unica llamada en construir_commit_sellado y el test existente), criterios citados (claves reservadas, instante mas nuevo, k repetida), 12 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T17:59:50Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T18:04:36Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T18:15:43Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T19:18:52Z | review | automatico | agente | 0.1.0-rc.1 |
