---
id: TASK-216
titulo: "actualizar --informe tiene en cuenta las recuperaciones del legado"
tipo: feature
sprint: 9
etiquetas: [migracion, cli]
complejidad: media
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-216-actualizar-informe-tiene-en-cuenta-las-r
asignado_a: charlie.bk@gmail.com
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
dependencias: [TASK-212d]
---
## Objetivo

Seguimiento de TASK-212d por decision de Carlos (2026-12-18): --informe compara con el commit de la migracion y, tras una recuperacion del legado, seguiria contando como perdidas las claves recuperadas.

## Criterios de aceptacion
- [ ] Tras tc2 actualizar --desde <sha> --plan en un proyecto ya migrado, tc2 actualizar --informe --desde <sha> da perdidos=0 contando las claves anadidas por la recuperacion, y sigue dando perdidas si la recuperacion no se hizo, con test de git real

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T15:05:13Z | plan | automatico | persona | 0.22.0 |
