---
id: TASK-185b
titulo: "`metricas --acierto` con el modelo usado (parte b de TASK-185)"
tipo: feature
sprint: 0
etiquetas: [metricas, coste]
complejidad: media
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-185-columna-modelo-en-coste-para-medir-el-mo
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 664486
tokens_implementacion: 3682153
tokens_revision: 1673803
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
| 2026-12-10T14:31:17Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T14:31:18Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T15:08:55Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T14:31:16Z | diseno | agente:a81060f432d492532,a5f30cdbf02dc536a,aef874a56ae672ecb | 42 | 127962 | 518632 | 17850 | 35 | 664486 | - | - |
| 2026-12-10T15:08:55Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 40 | 32636 | 3635263 | 14214 | 0 | 3682153 | - | - |
| 2026-12-10T15:35:11Z | revision | agente:ad2eaf20fa3f09759 | 34 | 108443 | 1555838 | 9488 | 5 | 1673803 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 7ab0aa0b
- 4D — 7ab0aa0b: helper buscado (Cuerpo::modelos, costes, ids_de_sesion; el troceo de fuentes de fuentes_de_coste se extrae a fuentes_de y se reutiliza), usos buscados (Eleccion, Grupo y la nota NOTA_ACIERTO en src y tests), criterios citados (TASK-185b y plan: grupo mixto, procedencia contada, sin columnas nuevas), 7 tests mutados
- 4D menores — d6cb0724: helper buscado (fuentes_de y modelo_usado_en, sin helpers nuevos), usos buscados (lectores de fuente_modelo y de modelo_usado_en), criterios citados (MEN-1 y MEN-2 de la ronda 1), 2 tests mutados

## Verificacion ligera

- 2026-12-10T15:35:12Z: ronda 1; commit revisado a17ea6fa2e43486b518af2aec6b1ce1203f98764; commit verificado d6cb07247bf6aff33ab5c0f8628436dcd8b56220; ficheros: crates/tc2/src/metricas/mod.rs, crates/tc2/src/tarea/modelos.rs; corregidos: MEN-1, MEN-2; pendientes: ninguno
