---
id: TASK-174
titulo: "tc2 finish comprueba la base del PR"
tipo: fix
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: fix/task-174-tc2-finish-comprueba-la-base-del-pr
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

MEN-2 de TASK-054b: finish elige el PR por rama sin comprobar que su base es la rama de integracion.

## Criterios de aceptacion
- [ ] un PR abierto desde la rama de la tarea contra otra base no se mergea y sale rechazado con motivo base-distinta
- [ ] un test cubre el rechazo
