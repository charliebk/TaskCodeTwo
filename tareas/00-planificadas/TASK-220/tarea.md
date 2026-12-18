---
id: TASK-220
titulo: "Quitar de tc2 la migracion desde TaskCode"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: feature/task-220-quitar-de-tc2-la-migracion-desde-taskcod
asignado_a: null
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-18
actualizado: 2026-12-18
dependencias: [TASK-093b]
---
## Objetivo

Decision de Carlos (2026-12-18): cuando todos sus proyectos esten migrados y TaskCode quitado de la maquina (TASK-093b), la migracion desde TaskCode deja de tener uso y se borra de tc2.

## Criterios de aceptacion
- [ ] tc2 ya no tiene actualizar desde TaskCode ni desinstalar --taskcode; sus tests, fixtures y textos se borran sin dejar codigo muerto
- [ ] cargo xtask verificar en verde y sin referencias a TaskCode legacy fuera del historial y de los ADR
