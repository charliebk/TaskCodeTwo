---
formato: 2
id: "TASK-264"
titulo: "Panel: tres familias de pestanas Informacion, Trabajo y Accion"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-264-panel-tres-familias-de-pestanas"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-28T11:32:00Z"
  nivel: "carril"
  n: 20
  por_fase: {implementacion: [72, 118], rondas: [0, 0], cierre: [57, 91]}
  total: [136, 184]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: ["TASK-263"]
---
## Objetivo

Separar el panel en tres familias con cabecera, color e icono propios (ADR F11-2, pieza 1). Accion se carga en diferido y no existe en modo lectura.

## Criterios de aceptacion

- [ ] Accion no aparece en el DOM ni se descarga en modo lectura (test)
- [ ] En lectura sigue el 405 a todo lo que no sea GET/HEAD (test)
- [ ] Informacion y Trabajo no tienen controles que cambien estado (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 9420f959: helper buscado (Icono.vue unifica el SVG, peticion() en tests, listado de src desde manifiesto::calcular), usos buscados (buscar() con su unico llamador servidor.rs:566), criterios 1-3 citados, 7 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T00:35:35Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T00:43:21Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-28T11:32:00Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T12:35:21Z | review | automatico | agente | 0.1.0-rc.1 |
