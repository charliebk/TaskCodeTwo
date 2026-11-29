---
id: TASK-125
titulo: "Seguimiento de F3-10: quitar la copia vieja de la regla de actividad"
tipo: fix
sprint: 0
etiquetas: [tablero]
complejidad: simple
modelo_sugerido: sonnet
estado: terminada
plan_aprobado: true
rama: fix/task-125-seguimiento-de-f3-10-quitar-la-copia-vie
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 160923
tokens_implementacion: 3392978
tokens_revision: 1224273
creado: 2026-11-18
actualizado: 2026-11-18
dependencias: []
---
## Objetivo

Quitar situacion::actividad, que quedo sin usos fuera de sus tests tras TASK-081 (la regla D2a vive en ciclo::liberar::actividad_conocida) y cuyo comentario dice que una fecha futura cuenta como de hoy.

## Criterios de aceptacion
- [x] situacion::actividad no existe o delega en ciclo::liberar::actividad_conocida, y no queda ningun comentario que diga que una fecha futura cuenta como de hoy
- [x] Los tests de situacion, tablero y liberar siguen en verde

