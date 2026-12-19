---
formato: 2
id: "TASK-136"
titulo: "F11-8 Pruebas E2E del panel y paridad con el panel de Topoplanet"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "e2e"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-136-f11-8-pruebas-e2e-del-panel-y-paridad-co"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-11-18"
actualizado: "2026-12-17"
dependencias: ["TASK-133", "TASK-134", "TASK-135"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cierra el hito con pruebas de punta a punta de las dos pestanas.

Tarea F11-8 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

## Criterios de aceptacion
- [ ] Suite E2E que abre las dos pestanas sobre un proyecto de pruebas con dos personas y dependencias cruzadas
- [ ] Con una copia de Topoplanet, mismas cifras que su panel (herramientas/panel)
- [ ] Pasa en Windows, macOS y Linux en la CI
- [ ] Dos proyectos con su panel en paralelo en la misma maquina, cada uno con sus datos y sin choque de puerto
