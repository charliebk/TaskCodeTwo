---
id: TASK-089c
titulo: "el acierto en el informe por version (parte c de TASK-089)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 3586760
tokens_revision: null
creado: 2026-12-08
actualizado: 2026-12-09
dependencias: [TASK-089b]
---
## Objetivo

Parte c del troceo de TASK-089 (F8-6 Medicion del acierto de skills, agentes y modelo), partes TASK-089a, TASK-089b, TASK-089c en la rama feature/task-089-f8-6-medicion-del-acierto-de-skills-agen.

Toca `metricas/informe.rs`, `metricas/mod.rs`, i18n; la mitad de `--informe` del test 3. Parte de la formula de la parte b.

## Criterios de aceptacion
- [ ] `tc2 metricas --informe X.Y.Z` incluye el bloque de acierto (linea `peor=`, tabla y JSON) calculado solo con las tareas de esa version
- [ ] Cumple lo que pide la tarea F8-6 del plan y los requisitos que cita (RF-15, RR-05, RR-17)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T01:29:04Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T01:29:53Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-09T01:29:54Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T01:51:54Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — baef8181
- code-quality-reviewer — baef8181
- 4D — baef8181: helper buscado (bloque_acierto extraido de salida_acierto y usado por las dos salidas; peor_de, medir, escapados_de de 089b; fila_vacia), usos buscados (los 3 llamadores de salida_informe en tests), criterios citados (criterio 1 en el doc-comment de los tests), 4 tests mutados (filtro de version, JSON, texto y linea: los 4 en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T01:51:54Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 30 | 17646 | 3558644 | 10440 | 0 | 3586760 | - | - |
