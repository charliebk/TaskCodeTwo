---
id: TASK-133
titulo: "F11-5 Pestana Dashboard: progreso, produccion diaria, coste y persona de cada tarea"
tipo: feature
sprint: 11
etiquetas: [panel, vue, dashboard]
complejidad: media
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: feature/task-133-f11-5-pestana-dashboard-progreso-producc
asignado_a: null
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-18
actualizado: 2026-12-17
dependencias: [TASK-131, TASK-132, TASK-213]
---
## Objetivo

Lleva a TaskCodeTwo el panel de Topoplanet (herramientas/panel de C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet) con los mismos bloques y estadisticas, y le anade la persona que hizo cada tarea.

Tarea F11-5 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

Reformulacion de Carlos (2026-12-17): antes de construir esta pestana, la TASK-213 estudia y prototipa el dashboard con datos reales; la eleccion de Carlos reescribe estos criterios.

## Criterios de aceptacion
- [ ] Tarjetas como en Topoplanet: avance, terminadas de total, pendientes, coste total, coste medio por tarea terminada, tokens con desglose diseno/implementacion/revision, ritmo de 7 dias y dias restantes
- [ ] Tareas por estado con lo que esta en marcha, lo siguiente listo y las bloqueadas
- [ ] Por hito en el orden del roadmap: terminadas, progreso, coste, horas plan, horas estimadas, lo que falta y real frente a estimada
- [ ] Tareas y coste por dia, coste por tarea con la persona que la hizo y tokens por fase (ordenable), horas estimadas y reales con su desviacion, y avisos de lectura
- [ ] Filtro por persona y por hito que afecta a toda la pestana
- [ ] Sobre una copia de Topoplanet reproduce las cifras de su panel (test)
