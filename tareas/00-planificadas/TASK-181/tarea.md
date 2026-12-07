---
id: TASK-181
titulo: "helper comun del parseo del id de tarea en las ordenes"
tipo: fix
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: fix/task-181-helper-comun-del-parseo-del-id-de-tarea
asignado_a: null
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-02
actualizado: 2026-12-02
dependencias: []
---
## Objetivo

MEN-3 de TASK-054b: review, auto, toma, ciclo y finish repiten el parseo del argumento [id].

## Criterios de aceptacion
- [ ] un unico helper parsea el [id] y lo usan review, auto, toma, ciclo y finish
- [ ] los tests de cada orden siguen en verde sin cambiar su comportamiento
