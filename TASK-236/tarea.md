---
formato: 2
id: "TASK-236"
titulo: "check carril parte b: paso calcular, concurrency y E2E antes de la 205 (troceo de TASK-180b)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: "media"
carril: "riesgo-alto"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-236-check-carril-parte-b-paso-calcular"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:puerta"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:puerta"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:puerta", "puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-24T10:33:37Z"
  nivel: "repo"
  n: 268
  por_fase: {implementacion: [45, 70], rondas: [0, 41], cierre: [37, 64]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
tokens_operaciones_git: 112
creado: "2026-12-20"
actualizado: "2026-12-24"
dependencias: ["TASK-235"]
---
## Objetivo

Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte b: paso nuevo en calcular con contents: read, concurrency por head-sha y limite del verde viejo en docs/ci/carril.md; E2E con la politica 33943 intacta.

## Criterios de aceptacion

- [ ] carril.yml calcula la puerta con contents: read y concurrency por head-sha, documentado en docs/ci/carril.md
- [ ] E2E: con la politica 33943 intacta, el check carril da rojo sin plan aprobado y verde con el

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Retomada

- commit: 5fd337f9b90acb7764165ead5dbc44fd7be7728a
- nota: Aparcada: el plan toca .github/workflows/carril.yml (carril minimo riesgo-alto, declarado fix); hay que replanificar con --carril riesgo-alto (tc2 replanificar de la TASK-234, no en el binario instalado 071dcbdc) y el E2E necesita el approve firmado y el token gh de Carlos.

## Autorrevision

- 4D — 9a2c19f2: helper buscado (arnes de el_check_carril_falla_cerrado, commit_api, patron de Ronda anterior de revision-ia.yml), usos buscados (regex rama-tarea de TASK-238, lint_carril, lint F1-8), criterios citados (C1 del plan ronda 2, modos 1-7 de riesgos), 24 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:37Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T03:45:15Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T08:00:57Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T08:01:28Z | pausa | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T02:47:37Z | replanificar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T02:47:52Z | reanudar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T02:48:01Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T03:02:25Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T10:32:54Z | replanificar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T10:33:20Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-24T10:33:37Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T11:49:56Z | review | automatico | agente | 0.1.0-rc.1 |
