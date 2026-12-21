---
formato: 2
id: "TASK-239"
titulo: "doctor da ok a la status line si ya esta en la configuracion de Claude"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: "simple"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-239-doctor-da-ok-a-la-status-line-si-ya-esta"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-21T02:41:38Z"
  nivel: "repo"
  n: 249
  por_fase: {implementacion: [45, 67], rondas: [0, 43], cierre: [37, 61]}
  total: [96, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-21"
actualizado: "2026-12-21"
dependencias: []
---
## Objetivo

Que tc2 doctor deje de decir status-line pegar-a-mano cuando la status line ya esta puesta (friccion 4 de la TASK-225).

## Criterios de aceptacion

- [ ] Con la status line de tc2 en .claude/settings.json o settings.local.json, doctor da ok en ese hallazgo; sin ella sigue dando pegar-a-mano con el texto exacto.
- [ ] Un settings ilegible o ajeno no hace fallar doctor: da no-comprobado con su motivo.

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
