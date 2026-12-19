---
formato: 2
id: "TASK-135"
titulo: "F11-7 Proyeccion de fechas por persona con el ritmo medido"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "planificacion", "metricas"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-135-f11-7-proyeccion-de-fechas-por-persona-c"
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
actualizado: "2026-11-18"
dependencias: ["TASK-134"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Estimacion de cuando acabara cada tarea y cada hito con el ritmo real de cada persona.

Tarea F11-7 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

## Criterios de aceptacion
- [ ] Fecha estimada de cada tarea pendiente segun el ritmo de su persona (ultimos 7 y 28 dias) y la complejidad
- [ ] Fecha estimada de cierre de cada hito
- [ ] Sin datos de ritmo lo dice en lugar de inventar una fecha (test)
