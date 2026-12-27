---
formato: 2
id: "TASK-283"
titulo: "La aprobacion del plan sella tambien los criterios"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-283-la-aprobacion-del-plan-sella-tambien-los"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-27T21:33:32Z"
  nivel: "repo"
  n: 275
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-27"
actualizado: "2026-12-27"
dependencias: ["TASK-261"]
---
## Objetivo

Seguimiento de la TASK-261 (S3): aprobacion_vigente (git/estado.rs) solo mira Plan-Blob, asi que editar los criterios tras approve no invalida la aprobacion. approve debe sellar tambien el hash de los criterios.

## Criterios de aceptacion

- [ ] approve anade un trailer con el hash de los criterios y aprobacion_vigente exige que coincida (test)
- [ ] Si los criterios cambian tras aprobar, la puerta del plan del carril rechaza (test)
- [ ] tc2 doctor avisa de commits sin anotacion de tc2 que tocan los criterios (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
