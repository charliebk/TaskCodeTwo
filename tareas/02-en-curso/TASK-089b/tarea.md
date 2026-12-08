---
id: TASK-089b
titulo: "formula pura y `tc2 metricas --acierto` (parte b de TASK-089)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-08
actualizado: 2026-12-08
dependencias: [TASK-089a]
---
## Objetivo

Parte b del troceo de TASK-089 (F8-6 Medicion del acierto de skills, agentes y modelo), partes TASK-089a, TASK-089b, TASK-089c en la rama feature/task-089-f8-6-medicion-del-acierto-de-skills-agen.

Toca `metricas/acierto.rs` (nuevo), `metricas/mod.rs`, `i18n/catalogo/metricas.rs`; tests 1, 2, 6 y la mitad de `--acierto` del 3. Parte de los datos de la parte a.

## Criterios de aceptacion
- [ ] `tc2 metricas --acierto` da, por cada `(dimension, rol, estrato)`, que skill, agente, modelo o revisora rinde peor para su coste con la formula del plan, o `sin-datos-suficientes` / `sin-contraste` / `sin-diferencia-clara`, en tabla y con `--json`
- [ ] Pesos 5/3/1, `N_MIN = 3` y `UMBRAL_CLARO = 1.5` estan fijados por el test `acierto::formula_fija_pesos_y_umbrales`, y el resultado no depende del orden de las tareas
- [ ] La salida avisa de que el modelo medido es el anotado, no el usado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T23:22:18Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T23:23:32Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T23:23:33Z | start | automatico | persona | 0.22.0 |
