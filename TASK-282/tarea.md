---
formato: 2
id: "TASK-282"
titulo: "Orden para quitar la ultima ronda extra"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-282-orden-para-quitar-la-ultima-ronda-extra"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-27T21:33:26Z"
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

Seguimiento de la TASK-261 (S2): deshacer una ronda extra autorizada por error sin git revert a mano en la rama de estado. Exige lo mismo que anadirla: persona por TTY o --confirmar so.

## Criterios de aceptacion

- [ ] tc2 ronda-extra TASK-NNN --quitar borra la ultima linea y rondas_extra baja en 1 (test)
- [ ] Sin persona se rechaza con identidad rol=persona y no se escribe nada (test)
- [ ] Sin rondas extra se rechaza con motivo=sin-rondas-extra (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
