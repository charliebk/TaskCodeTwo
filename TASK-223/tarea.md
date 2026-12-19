---
formato: 2
id: "TASK-223"
titulo: "Panel de trabajo: aprobar y cerrar desde el panel, una a una o por lotes"
tipo: "feature"
sprint: 0
etiquetas: ["panel"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-223-panel-de-trabajo-aprobar-y-cerrar-desde"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-19T19:31:26Z"
  nivel: "repo"
  n: 237
  por_fase: {implementacion: [45, 65], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-19"
actualizado: "2026-12-19"
dependencias: ["TASK-129"]
---
## Objetivo

Que la persona apruebe planes y cierre tareas (merge del PR y finish) con un boton en su panel local, sin escribir en la terminal y sin perder RR-04: el panel lo arranca la persona en su maquina, en un puerto libre, con su identidad, y cada accion exige una confirmacion personal que el agente no puede imitar (p. ej. Windows Hello). Incluye una bandeja Pendiente de ti con seleccion multiple para aprobar o cerrar un lote de tareas con una sola confirmacion, de modo que las secuencias automaticas solo paren en las dos puertas humanas, agrupadas. Decision de Carlos 2026-12-19; el ADR de la TASK-129 debe recogerla.

## Criterios de aceptacion

- [ ] El panel muestra la bandeja Pendiente de ti con las tareas en approve y en merge-pr leidas de la rama de estado
- [ ] Aprobar y Cerrar ejecutan approve y finish con la identidad de la persona; con la identidad de agente o sin confirmacion personal se rechazan (test)
- [ ] Una peticion HTTP local hecha sin la confirmacion personal (como la haria un agente con curl) no aprueba ni cierra nada (test)
- [ ] Aprobar o cerrar un lote de N tareas pide una sola confirmacion y deja N commits de approve o finish

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
