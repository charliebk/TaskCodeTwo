---
formato: 2
id: "TASK-285"
titulo: "finish exige persona siempre"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-285-finish-exige-persona-siempre"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:identidad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T12:03:39Z"
  nivel: "carril"
  n: 16
  por_fase: {implementacion: [90, 107], rondas: [0, 0], cierre: [58, 85]}
  total: [141, 180]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-27"
actualizado: "2026-12-29"
dependencias: ["TASK-263"]
---
## Objetivo

Cerrar el seguimiento de la adenda TASK-245 de F11-1: tc2 finish exige la identidad persona por cualquier camino, no solo en el confirmado. Es bloqueante de la consola del agente embebida (contencion C1 del ADR F11-2).

## Criterios de aceptacion

- [ ] finish lanzado sin TTY y sin --confirmar so se rechaza con identidad rol=persona (test)
- [ ] finish de la persona por terminal sigue igual (test)
- [ ] finish --confirmar so sin cambios (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 7f1b85c9: helper buscado (identidad::exigir_persona, comun::terminar::lanzar_como, tarea_en), usos buscados (lanzar en tests/terminar.rs y equipo.rs), criterios citados (N19, RR-04, F11-2 C1), 4 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T01:53:52Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T02:04:41Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T12:03:39Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T13:08:36Z | review | automatico | agente | 0.1.0-rc.1 |
