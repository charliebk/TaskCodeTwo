---
formato: 2
id: "TASK-299"
titulo: "T-C confirmacion remota: approve --confirmar github, pedir y recoger"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-299-t-c-confirmacion-remota-approve"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-30T23:03:35Z"
  nivel: "repo"
  n: 293
  por_fase: {implementacion: [45, 75], rondas: [0, 36], cierre: [36, 63]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2026-12-30"
dependencias: ["TASK-296", "TASK-297", "TASK-298"]
---
## Objetivo

ADR F11-3 (TASK-295), D1-D3, D10, D11: tc2 approve --confirmar github (tambien en lote) crea con la App la rama base tc2/confirmaciones y el PR de confirmacion con S, pide la review a la persona y devuelve pendiente url=; relanzar recoge, verifica D4 en lectura y escribe el commit de estado con los fijos Confirmacion*, y cierra el PR. Opt-in con confirmacion.remota: github. Incluye las medidas P1 y P4 del ADR (PR sin cambios de ficheros; la App no puede aprobar su PR).

## Criterios de aceptacion

- [ ] Pedir crea S igual al desafio y pide la review; recoger sin review da pendiente; con review escribe un solo commit y cierra el PR (tests con dobles)
- [ ] P1 y P4 medidas en charliebk/TaskCodeTwo y anotadas en el ADR F11-3

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
