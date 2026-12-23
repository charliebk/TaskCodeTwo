---
formato: 2
id: "TASK-134"
titulo: "F11-6 Pestana Planificacion: tareas por persona y predecesoras"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "vue", "planificacion"]
complejidad: "alta"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-134-f11-6-pestana-planificacion-tareas-por-p"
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
actualizado: "2026-12-23"
dependencias: ["TASK-130", "TASK-122", "TASK-213", "TASK-241"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Vista de planificacion del equipo: que lleva cada persona, que viene despues y de que depende. Usa el grafo completo de TASK-122 (tc2 roadmap --grafo).

Tarea F11-6 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

Reformulacion de Carlos (2026-12-17): antes de construir esta pestana, la TASK-213 estudia y prototipa el dashboard con datos reales; la eleccion de Carlos reescribe estos criterios.

## Criterios de aceptacion
- [ ] Vista por persona con sus tareas en curso y las siguientes en el orden de tc2 next
- [ ] Cada tarea muestra sus predecesoras y sucesoras y avisa si espera a una tarea de otra persona
- [ ] Grafo de dependencias con el mismo nucleo que tc2 roadmap --grafo y resaltado del camino de una tarea
- [ ] Las tareas sin asignar aparecen aparte
