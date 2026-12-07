---
id: TASK-176
titulo: "avisos de desviacion y diluvio de la Regla 4D"
tipo: feature
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: feature/task-176-avisos-de-desviacion-y-diluvio-de-la-reg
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

Parte 4 de TASK-170, apartada por Carlos: desviacion y diluvio solo como aviso, sin bloquear.

## Criterios de aceptacion
- [ ] tc2 review avisa, sin bloquear, de un diff que se desvia del plan aprobado
- [ ] tc2 review avisa, sin bloquear, de un diff que pasa del umbral de diluvio
- [ ] ningun aviso cambia el codigo de salida
