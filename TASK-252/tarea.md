---
formato: 2
id: "TASK-252"
titulo: "operacion CambiarDependencias en la rama de estado (parte b de TASK-250)"
tipo: "feature"
sprint: 0
etiquetas: ["cli"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-252-operacion-cambiardependencias-en-la-rama"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-23T01:21:47Z"
  nivel: "repo"
  n: 261
  por_fase: {implementacion: [45, 70], rondas: [0, 43], cierre: [37, 64]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: ["TASK-251"]
---
## Objetivo

Operacion de estado que cambia las dependencias de una tarea planificada o en diseno, con todas las validaciones sobre el estado fresco dentro de aplicar, para la orden tc2 dependencias (TASK-252).

## Criterios de aceptacion

- [ ] CambiarDependencias quita y pone dependencias de una tarea planificada o en diseno con plan sin aprobar en un solo commit de la rama de estado que reescribe solo dependencias y actualizado del tarea.md y actualiza el ROADMAP; si no cambia nada da sin-cambios sin commit
- [ ] Rechaza con motivo y sin escribir: tarea en curso, terminada o descartada, plan ya aprobado, dependencia inexistente o con forma invalida y cambio que crea un ciclo que pasa por la tarea (autodependencia incluida); un ciclo ajeno no la bloquea y poner una descartada solo avisa

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
