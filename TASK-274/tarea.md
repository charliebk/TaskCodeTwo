---
formato: 2
id: "TASK-274"
titulo: "Campo papel en personas.yml (solo esquema)"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-274-campo-papel-en-personas-yml-solo-esquema"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-28T20:37:51Z"
  nivel: "carril+complejidad+tamano"
  n: 6
  por_fase: {implementacion: [57, 96], rondas: [0, 0], cierre: [27, 59]}
  total: [105, 163]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: ["TASK-263"]
---
## Objetivo

papel: responsable o miembro, con al menos un responsable (ADR F11-2, pieza 8). CODEOWNERS de .taskcode/ solo para responsables, y doctor lo comprueba.

## Criterios de aceptacion

- [ ] Lista sin responsable rechazada (test)
- [ ] doctor avisa de CODEOWNERS sin responsables (test)
- [ ] Lista sin papel se lee con un valor por defecto documentado (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — ee6965ea: helper buscado (Personas::leer, personas_de_base, leer_blobs, glob::compilar, Hallazgo/legado), usos buscados (aserciones de doctor y personas en tests), criterios citados, 19 tests mutados
- 4D ronda 1 — 7bc5d394: helper buscado (Personas::por_login reutilizado), usos buscados (login_de, secciones), criterios citados, 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T18:51:11Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T19:01:36Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-28T20:37:51Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T21:58:53Z | review | automatico | agente | 0.1.0-rc.1 |
