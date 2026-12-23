---
formato: 2
id: "TASK-237"
titulo: "check carril parte c: hotfix con revision-ia y D6a, tras TASK-205 (troceo de TASK-180b)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: "alta"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-237-check-carril-parte-c-hotfix-con-revision"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-20T00:47:40Z"
  nivel: "repo"
  n: 239
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-23"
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

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
