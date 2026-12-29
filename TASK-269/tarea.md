---
formato: 2
id: "TASK-269"
titulo: "PoC minima de la consola del agente"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-269-poc-minima-de-la-consola-del-agente"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T01:40:50Z"
  nivel: "carril+complejidad+tamano"
  n: 7
  por_fase: {implementacion: [60, 96], rondas: [0, 0], cierre: [45, 60]}
  total: [130, 163]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-29"
dependencias: ["TASK-263"]
---
## Objetivo

Medir en Windows las seis condiciones de salida de la consola (ADR F11-2, pieza 4). Deja el veredicto entra o no entra como adenda de F11-2.

## Criterios de aceptacion

- [ ] Informe con evidencia ejecutada de las condiciones 1 a 6
- [ ] Veredicto escrito como adenda en F11-2
- [ ] Restos de la PoC borrados

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — c6c53341: helper buscado (tc2 identidad como sonda, SSH_HEREDADAS, transcripcion::ruta_de_sesion, claude purge), usos buscados (accion.rs quitada, servidor.rs host/origin), criterios citados, 0 tests mutados (sin codigo: PoC con controles positivos y negativos)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T23:10:34Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T23:19:22Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T01:40:50Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T01:50:45Z | review | automatico | agente | 0.1.0-rc.1 |
