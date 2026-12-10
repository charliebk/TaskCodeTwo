---
id: TASK-185b
titulo: "`metricas --acierto` con el modelo usado (parte b de TASK-185)"
tipo: feature
sprint: 0
etiquetas: [metricas, coste]
complejidad: media
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-185-columna-modelo-en-coste-para-medir-el-mo
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-10
actualizado: 2026-12-10
dependencias: [TASK-185a]
---
## Objetivo

Parte b del troceo de TASK-185 (Columna modelo en ## Coste para medir el modelo usado), partes TASK-185a, TASK-185b en la rama feature/task-185-columna-modelo-en-coste-para-medir-el-mo.

El modelo de cada rol sale de `## Modelos` y, si falta, del anotado, con su fuente en la salida. Cubre el criterio 2 y el test de acierto con un modelo usado distinto del anotado. Unos 45 min.

## Criterios de aceptacion
- [ ] `tc2 metricas --acierto` usa el modelo de `## Modelos` cuando lo hay y el anotado solo cuando falta, y la salida dice de donde sale
- [ ] Test del acierto con un modelo usado distinto del anotado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T14:27:40Z | plan | automatico | persona | 0.22.0 |
