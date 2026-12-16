---
id: TASK-209b
titulo: "auto sin parada (parte b de TASK-209)"
tipo: feature
sprint: 0
etiquetas: [cli, github]
complejidad: alta
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: feature/task-209-revision-local-y-cierre-sin-puertas
asignado_a: null
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-16
dependencias: [TASK-209a]
---
## Objetivo

Parte b del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

`auto::tras_review` delega la revision local en `Local` (variante nueva de `Delegado`, `auto/fase.rs:13`) y trata el informe local como `ok`/`fallo`; skill `auto` al dia.

## Criterios de aceptacion
- [ ] `tc2 auto` no se para con `sin-revisor` en `Local`; `sin_revisor_para` renombrado, invariante intacto
