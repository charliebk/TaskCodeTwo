---
id: TASK-182
titulo: "helper de test para convertir listas de str en Vec de String"
tipo: fix
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: fix/task-182-helper-de-test-para-convertir-listas-de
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

MEN-3 de TASK-057a: los tests repiten la conversion de &[&str] a Vec<String>.

## Criterios de aceptacion
- [ ] un helper de test en un modulo comun sustituye todas las conversiones repetidas
- [ ] ningun test cambia de resultado
