---
formato: 2
id: "TASK-248"
titulo: "Confiar exige a la persona (parte a de TASK-247)"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-248-confiar-exige-a-la-persona-parte-a-de"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-22T16:15:42Z"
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
dependencias: []
---
## Objetivo

Parte a de TASK-247: tc2 confiar solo lo lanza la persona (Quien::Persona, como approve), sin escribir el almacen si no

## Criterios de aceptacion

- [ ] tc2 confiar sin la identidad de la persona (sin terminal o sin TC2_TOKEN_PERSONA valido) sale en rojo con motivo=identidad rol=persona y no escribe el almacen

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
