---
id: TASK-185
titulo: "Columna modelo en ## Coste para medir el modelo usado"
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
creado: 2026-12-09
actualizado: 2026-12-10
dependencias: []
---
## Objetivo

Que ## Coste registre el modelo realmente usado por cada agente (columna modelo) y que tc2 metricas --acierto mida con ese modelo en lugar del anotado en el plan, como se decidio en TASK-089a (seguimiento).

## Criterios de aceptacion
- [ ] Una fila nueva de ## Coste lleva la columna modelo con el modelo del agente; las tablas antiguas sin la columna se siguen leyendo (modelo sin dato, nunca inventado)
- [ ] tc2 metricas --acierto usa el modelo de ## Coste cuando lo hay y el anotado solo cuando falta, y la salida dice de donde sale
- [ ] Tests de lectura con y sin la columna y del acierto con modelo usado distinto del anotado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T12:42:43Z | plan | automatico | persona | 0.22.0 |
