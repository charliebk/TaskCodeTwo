---
formato: 2
id: "TASK-205"
titulo: "carril sin pull_request_target (bloqueado por defecto en repos publicos)"
tipo: "fix"
sprint: 0
etiquetas: ["ci", "seguridad"]
complejidad: "media"
carril: "fix"
estado: "descartada"
motivo: "Troceada en TASK-254 (a, segundo padre en github.rs) y TASK-255 (b, llamador workflow_run, docs, adenda F1-8 y E2E sin la politica 33943), segun la seccion Troceo de su plan; decision por defecto con lo recomendado (2026-12-23)"
plan_aprobado: false
rama: "fix/task-205-carril-sin-pull-request-target-bloqueado"
asignado_a: null
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-15"
actualizado: "2026-12-23"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

GitHub bloquea por defecto pull_request_target en repos publicos (startup_failure del run 49640734884 del E2E, TASK-195b): el check carril que exige puertas.rs no se publica y tc2 init --aplicar-puertas se rechaza con puertas-sin-origen en cualquier repo publico. Hoy el E2E funciona con una politica de Actions creada a mano (id 33943).

Segundo fallo del mismo camino (TASK-195b): `preparar_puertas` (`plataforma/github.rs`) lee los check-runs de la cabeza de `develop`; tras mergear un PR con merge commit esa cabeza no tiene checks (no corre CI en el merge), asi que `init --aplicar-puertas` sigue en `puertas-sin-origen`. En el E2E se esquivo con un fast-forward de develop al head del PR #37.

## Criterios de aceptacion
- [ ] carril se publica en un repo publico sin politica de Actions especial (por ejemplo con pull_request y workflow_run, como revision-ia), con evidencia de un run real en el repo E2E tras borrar la politica 33943
- [ ] docs/ci/carril.md y la guia de init dicen el llamador nuevo y tc2 init --aplicar-puertas sale ok en el E2E
- [ ] tc2 init --aplicar-puertas reconoce los checks de un develop integrado con merge commit (por ejemplo, leyendo el segundo padre o el PR mergeado), con test

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T10:04:19Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T10:11:47Z | descartar | automatico | agente | 0.1.0-rc.1 |
