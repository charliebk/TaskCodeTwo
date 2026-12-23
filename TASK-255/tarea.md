---
formato: 2
id: "TASK-255"
titulo: "carril con workflow_run sin pull_request_target y E2E sin la politica 33943 (parte b de TASK-205)"
tipo: "fix"
sprint: 0
etiquetas: ["ci", "seguridad"]
complejidad: "media"
carril: "riesgo-alto"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-255-carril-con-workflow-run-sin-pull-request"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:workflow", "puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/init.rs", "desviacion:crates/tc2/src/i18n/catalogo/seleccion.rs", "desviacion:docs/adr/F1-10-carriles-y-modo-automatico.md", "desviacion:docs/adr/F1-8-seguridad-modelo-de-amenazas.md"]}
estimacion:
  calculada: "2026-12-23T16:54:47Z"
  nivel: "repo"
  n: 265
  por_fase: {implementacion: [45, 70], rondas: [0, 41], cierre: [37, 64]}
  total: [98, 149]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: ["TASK-254"]
---
## Objetivo

Parte b del troceo de TASK-205. GitHub bloquea por defecto pull_request_target en repos publicos (startup_failure del run 49640734884, TASK-195b): el check carril no se publica y init --aplicar-puertas sale puertas-sin-origen. El llamador de carril pasa a workflow_run de verificacion (como revision-ia), con perfil propio en el lint, adenda a F1-8 D2 y E2E real. Carlos autorizo borrar la politica de Actions 33943 (2026-12-23); orden: llamador nuevo en la rama por defecto, run verde, borrar la politica, run sin ella.

## Criterios de aceptacion

- [ ] carril se publica en un repo publico sin politica de Actions especial (workflow_run de verificacion), con evidencia de un run real en el repo E2E tras borrar la politica 33943
- [ ] docs/ci/carril.md y la guia de init dicen el llamador nuevo (forks sin carril como limite; varias bases para un SHA falla cerrado) y tc2 init --aplicar-puertas sale ok en el E2E sobre develop integrado con merge commit, sin fast-forward
- [ ] perfil LLAMADOR_CARRIL en xtask/src/workflows.rs: solo checks write, sin secrets, sin checkout del head ni head_branch en run, con tests negativos y test del bloque de docs/ci/carril.md; adenda a F1-8 D2

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — bfadc918: helper buscado (Perfil, lint_con, LLAMADOR_REVISION, sin_head, DATOS_DEL_EVENTO, generador de la referencia), usos buscados (menciones de carril en pull_request_target en docs/ADR, QUE_INIT y QUE_CARRIL del catalogo), criterios citados (C1 llamador workflow_run y E2E sin 33943, C2 docs e init, C3 perfil LLAMADOR_CARRIL con negativos), 6 tests mutados
- 4D ronda 2 — a5197c0f: helper buscado (run_del_paso, bash; extraccion de bloques de la guia unificada en bloque_de_la_guia y usada por los llamadores de carril y revision-ia), usos buscados (2 tests de llamador), criterios citados (plan ronda 2: D1 motivo-rojo, N1-N5, rojo por motivo), 16 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T12:53:37Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T12:56:28Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T12:56:42Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T13:53:03Z | replanificar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T13:53:10Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T16:54:00Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T16:54:47Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T18:56:27Z | review | automatico | agente | 0.1.0-rc.1 |
