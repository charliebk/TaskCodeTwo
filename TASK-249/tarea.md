---
formato: 2
id: "TASK-249"
titulo: "Aviso del hook y adenda F1-8 de quien confia (parte b de TASK-247)"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "simple"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-249-aviso-del-hook-y-adenda-f1-8-de-quien"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-22T16:15:53Z"
  nivel: "repo"
  n: 258
  por_fase: {implementacion: [45, 70], rondas: [0, 43], cierre: [37, 66]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-22"
actualizado: "2026-12-22"
dependencias: ["TASK-248"]
---
## Objetivo

Parte b de TASK-247: verificar --hook con confianza=cambiado avisa de pedir la confianza a la persona y el ADR F1-8 recoge quien puede volver a confiar y sus limites

## Criterios de aceptacion

- [ ] tc2 verificar --hook con confianza=cambiado escribe en stderr un aviso propio que pide acudir a la persona en su terminal, sin bloquear (codigo 0)
- [ ] El ADR F1-8 recoge quien puede volver a confiar, con alternativas, motivo y las vias que siguen abiertas (freno al reflejo, no garantia)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
