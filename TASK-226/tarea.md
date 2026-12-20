---
formato: 2
id: "TASK-226"
titulo: "F9-3 parte a: registro de pasos, FORMATO_ACTUAL y planificacion de la cadena 2.x (troceo de TASK-065)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-226-f9-3-parte-a-registro-de-pasos-formato"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-20T00:45:15Z"
  nivel: "repo"
  n: 239
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: ["TASK-064c"]
---
## Objetivo

Primera parte de TASK-065 (F9-3), troceada por decision de Carlos (2026-12-19). Registro ordenado de pasos N a N+1 sobre el formato de la config, constante config::FORMATO_ACTUAL y planificacion de la cadena con --simular, sin escribir. Plan de referencia: el plan-final de TASK-065, seccion Parte a.

## Criterios de aceptacion

- [ ] Un proyecto en formato N planifica todos los pasos intermedios en orden hasta FORMATO_ACTUAL y un hueco en la tabla es error (test)
- [ ] --simular informa de los pasos sin escribir nada y da el mismo hash en dos llamadas (test)
- [ ] En la version actual dice nada que hacer y no escribe (test)
- [ ] Un formato mayor que FORMATO_ACTUAL sigue rechazandose sin tocar nada y un proyecto 0.16 sigue la ruta 0.16 a 2.0 (test de regresion)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
