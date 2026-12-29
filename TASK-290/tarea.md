---
formato: 2
id: "TASK-290"
titulo: "Trailers del lote: claves reservadas en el sello y tests del agrupado"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "simple"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-290-trailers-del-lote-claves-reservadas-en"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-29T19:48:49Z"
  nivel: "repo"
  n: 285
  por_fase: {implementacion: [45, 74], rondas: [0, 36], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-29"
actualizado: "2026-12-29"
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

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
