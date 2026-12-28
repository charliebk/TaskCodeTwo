---
formato: 2
id: "TASK-273"
titulo: "Reparto en cadenas por persona (modulo reparto)"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-273-reparto-en-cadenas-por-persona-modulo"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "diluvio:854/750"]}
estimacion:
  calculada: "2026-12-28T15:46:39Z"
  nivel: "carril+complejidad+tamano"
  n: 5
  por_fase: {implementacion: [53, 60], rondas: [0, 0], cierre: [9, 45]}
  total: [69, 141]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: ["TASK-263"]
---
## Objetivo

zonas en el plan, modulo puro reparto con reparto::proponer, tc2 next --personas N y campo reparto del contrato con esperas[] y solapes[] (ADR F11-2, pieza 6).

## Criterios de aceptacion

- [ ] Esperas cruzadas y solapes por zonas (test)
- [ ] Sin zonas avisa de que choca con todas (test)
- [ ] Misma salida en next --personas N y en el contrato (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — da49e75e: helper buscado (solape, glob::compilar, Estimacion::leer, con_avisos), usos buscados (texto de uso de next en tests), criterios citados, 7 tests mutados
- 4D ronda 2 — 4185767a: helper buscado (fin de dependencias en proponer), usos buscados (aserciones del reparto en tests), criterios citados, 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T14:24:57Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T14:35:06Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-28T15:46:39Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T17:40:30Z | review | automatico | agente | 0.1.0-rc.1 |
