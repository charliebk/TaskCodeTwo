---
id: TASK-180
titulo: "publicar el check carril en CI"
tipo: fix
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: fix/task-180-publicar-el-check-carril-en-ci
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

main y develop exigen el check carril pero ningun workflow lo publica: tc2 finish y tc2 release se quedan en esperando (aviso de TASK-056).

## Criterios de aceptacion
- [ ] un workflow publica el check carril en cada PR contra develop y main
- [ ] tc2 finish de un PR con el carril verde no se queda en esperando por ese check
