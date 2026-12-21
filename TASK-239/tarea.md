---
formato: 2
id: "TASK-239"
titulo: "doctor da ok a la status line si ya esta en la configuracion de Claude"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: "simple"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-239-doctor-da-ok-a-la-status-line-si-ya-esta"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M02", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M02", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-21T08:01:38Z"
  nivel: "carril"
  n: 9
  por_fase: {implementacion: [65, 107], rondas: [0, 0], cierre: [67, 85]}
  total: [141, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-21"
actualizado: "2026-12-21"
dependencias: []
---
## Objetivo

Que tc2 doctor deje de decir status-line pegar-a-mano cuando la status line ya esta puesta (friccion 4 de la TASK-225).

## Criterios de aceptacion

- [ ] Con la status line de tc2 en .claude/settings.json o settings.local.json, doctor da ok en ese hallazgo; sin ella sigue dando pegar-a-mano con el texto exacto.
- [ ] Un settings ilegible o ajeno no hace fallar doctor: da no-comprobado con su motivo.

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 46f2d3f8: helper buscado (inventario::json_de extraido a leer_json, distribucion::STATUS_LINE), usos buscados (status-line, pegar-a-mano, statusLine), criterios citados, 7 tests mutados
- 4D ronda 2 — ce7a4896: helper buscado (status_line_de extraido de inventario::ajustes), usos buscados (statusLine en inventario y doctor), criterios citados, 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T03:45:04Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T03:49:01Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T08:01:38Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T10:23:09Z | review | automatico | agente | 0.1.0-rc.1 |
