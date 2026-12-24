---
formato: 2
id: "TASK-237"
titulo: "check carril parte c: hotfix con revision-ia y D6a, tras TASK-205 (troceo de TASK-180b)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: "alta"
carril: "riesgo-alto"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-237-check-carril-parte-c-hotfix-con-revision"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:workflow", "puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-24T15:45:41Z"
  nivel: "carril"
  n: 5
  por_fase: {implementacion: [65, 123], rondas: [0, 0], cierre: [32, 45]}
  total: [73, 168]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-24"
dependencias: ["TASK-236", "TASK-255"]
---
## Objetivo

Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte c: carril por workflow_run de revision-ia, filtro app.id, relectura antes de publicar, D6a con pull-requests: read; el lint de lista blanca F1-8 se abre solo en el perfil carril (decision de Carlos); via de escape para un hotfix bloqueado sin tocar ajustes de GitHub.

## Criterios de aceptacion

- [ ] el check carril sale en rojo en un hotfix sin revision-ia verde (test y E2E)
- [ ] el lint F1-8 acepta pull-requests: read y workflow_run solo en el perfil carril (test)
- [ ] docs/ci/carril.md describe la via de escape de un hotfix bloqueado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 2fbedc76: helper buscado (revision_de_origen de hallazgos/ronda.rs, regla de reviews de estado_puertas extraida a aprobadores_de_json, firmas_de_json, es_sha, arnes Corrida), usos buscados (estado_puertas, revision_de_origen, LECTURAS_ADMITIDAS, llamadores de carril y revision-ia), criterios citados (criterios 1-3 y fases 1-4 del plan), 45 tests mutados
- 4D ronda 2 — 60e397f6: helper buscado (arnes del router de el_router_de_revision_ia_casa_el_run_con_el_pr, arnes de calcular de el_check_carril_falla_cerrado), usos buscados (los dos jq del router que eligen PR, base-unica con la lista prs), criterios citados (H1 y H2 de la ronda 1, criterio 1), 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-24T15:24:34Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T15:45:25Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-24T15:45:41Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T17:32:41Z | review | automatico | agente | 0.1.0-rc.1 |
