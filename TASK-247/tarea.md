---
formato: 2
id: "TASK-247"
titulo: "tc2 confiar exige a la persona o el hook muestra cambiado"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-247-tc2-confiar-exige-a-la-persona-o-el-hook"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-22T07:22:23Z"
  nivel: "repo"
  n: 256
  por_fase: {implementacion: [45, 70], rondas: [0, 43], cierre: [37, 64]}
  total: [98, 149]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-22"
actualizado: "2026-12-22"
dependencias: ["TASK-197"]
---
## Objetivo

Cerrar el hueco de que un agente vuelva a confiar verificacion.comando por su cuenta (riesgo 1 del brainstorm de TASK-197): confianza::orden no pide identidad de persona y el hook traga cambiado con codigo 0

## Criterios de aceptacion

- [ ] tc2 confiar sin la identidad de la persona (TC2_TOKEN_PERSONA o la que decida el ADR) sale en rojo y no escribe el almacen
- [ ] tc2 verificar --hook con confianza=cambiado lo hace visible (aviso en stderr con el motivo) sin bloquear el commit
- [ ] El ADR F1-8 recoge quien puede volver a confiar, con alternativas y motivo

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
