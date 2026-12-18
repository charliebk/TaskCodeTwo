---
id: TASK-216
titulo: "actualizar --informe tiene en cuenta las recuperaciones del legado"
tipo: feature
sprint: 9
etiquetas: [migracion, cli]
complejidad: media
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-216-actualizar-informe-tiene-en-cuenta-las-r
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 888952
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
| 2026-12-18T15:09:27Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T15:09:28Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T15:08:59Z | diseno | agente:a516b64670dc77f14,a19a4024d89a82bd9,a4fd383df637f33aa | 50 | 127828 | 739644 | 21430 | 29 | 888952 | - | - |
