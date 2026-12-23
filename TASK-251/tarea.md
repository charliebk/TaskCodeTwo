---
formato: 2
id: "TASK-251"
titulo: "grafo comparte el detector de ciclos (parte a de TASK-250)"
tipo: "feature"
sprint: 0
etiquetas: ["cli"]
complejidad: "simple"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-251-grafo-comparte-el-detector-de-ciclos"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M04", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-23T01:23:10Z"
  nivel: "carril"
  n: 11
  por_fase: {implementacion: [74, 135], rondas: [0, 0], cierre: [60, 91]}
  total: [169, 225]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: []
---
## Objetivo

Mover el detector de ciclos privado de importar/fichero.rs a grafo.rs, con una forma que devuelva solo el ciclo que pasa por una tarea dada, para que la orden tc2 dependencias (TASK-250b) lo reutilice sin duplicarlo.

## Criterios de aceptacion

- [ ] grafo.rs expone el detector de ciclos (todo el grafo y con raiz en una tarea) e importar lo usa; el detector privado de importar/fichero.rs desaparece
- [ ] Los tests de import con ciclos siguen en verde sin cambiar sus expectativas, y hay tests del detector con raiz: ciclo que pasa por la raiz, ciclo ajeno que no cuenta y autodependencia

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 8a85db12: helper buscado (ciclo privado de importar movido a grafo, ciclo_por nuevo), usos buscados (ciclo( solo en importar/fichero.rs), criterios citados C1 y C2, 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T01:22:14Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T01:22:47Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T01:23:10Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T02:16:26Z | review | automatico | agente | 0.1.0-rc.1 |
