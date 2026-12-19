---
formato: 2
id: "TASK-224"
titulo: "Agentes de rol y revisoras propios de tc2, sin depender del plugin legado"
tipo: "fix"
sprint: 0
etiquetas: ["plugin"]
complejidad: null
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-224-agentes-de-rol-y-revisoras-propios-de"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:carril"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:carril"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:.gitattributes", "desviacion:docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md", "diluvio:1044/550"]}
estimacion:
  calculada: "2026-12-19T19:57:21Z"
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
dependencias: []
---
## Objetivo

Que tc2 plan y tc2 auto nombren agentes y skills que instala el propio plugin de tc2, no los de taskcode-plugin (TaskCode 0.23): hoy tc2 avisa no-instalado:taskcode-plugin:brainstorm-* y no-instalado:taskcodetwo:code-quality-reviewer, y con el plugin legado apagado (como en este repo) una sesion nueva no tiene con que planificar ni revisar. Hallazgo 11 del uso real (TASK-221).

## Criterios de aceptacion

- [ ] tc2 plan en este repo no da avisos no-instalado con solo el plugin de tc2 instalado
- [ ] tc2 auto da revisoras no vacia para un cambio de .taskcode/config.yml en carril riesgo-alto
- [ ] Una sesion nueva con el plugin legado apagado puede lanzar todos los roles y revisoras que nombran las peticiones

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 1842c124: helper buscado, usos buscados, criterios citados, 7 tests mutados
- 4D ronda 2 — d8d0ef76: helper buscado, usos buscados, criterios citados, 1 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T19:52:47Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T19:57:07Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-19T19:57:21Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T21:26:37Z | review | automatico | agente | 0.1.0-rc.1 |
