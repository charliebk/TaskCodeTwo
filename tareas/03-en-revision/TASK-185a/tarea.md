---
id: TASK-185a
titulo: "`## Modelos` y la orden `tc2 modelos` (parte a de TASK-185)"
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
tokens_diseno: null
tokens_implementacion: 12631935
tokens_revision: null
creado: 2026-12-09
actualizado: 2026-12-10
dependencias: []
---
## Objetivo

Parte a del troceo de TASK-185 (Columna modelo en ## Coste para medir el modelo usado), partes TASK-185a, TASK-185b en la rama feature/task-185-columna-modelo-en-coste-para-medir-el-mo.

Lectura y escritura de la seccion (puro), la orden que la rellena desde las transcripciones, el catalogo y las referencias. Cubre el criterio 1 y los tests de lectura con y sin la seccion del criterio 3. Unos 55 min.

Objetivo de la tarea entera:

> Que ## Coste registre el modelo realmente usado por cada agente (columna modelo) y que tc2 metricas --acierto mida con ese modelo en lugar del anotado en el plan, como se decidio en TASK-089a (seguimiento).

## Criterios de aceptacion

- [ ] `## Modelos` (`| fuente | modelo |`) se lee por cabecera y se escribe sin reescribir filas; sin seccion o sin fila, el modelo queda sin dato, nunca inventado
- [ ] `tc2 modelos TASK-NNN` anota el modelo de cada fuente de `## Coste` (agente o sesion) desde su transcripcion, nombra las que no encuentra y es idempotente
- [ ] Tests de lectura con y sin la seccion y de la orden con transcripciones sinteticas

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T12:42:43Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T12:43:59Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T12:44:01Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T13:33:24Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 0380bfc8
- code-quality-reviewer — 0380bfc8
- 4D — 0380bfc8: helper buscado (tabla_md, anadir_fila, ids_de_sesion de coste.rs, ruta_de_sesion, id_unico; el parseo de lineas de asistente de sumar_uso se comparte con modelo_de), usos buscados (lectores de ## Coste y de transcripciones), criterios citados (TASK-185a y decision de Carlos de seccion aparte), 7 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T13:33:24Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 80 | 57576 | 12543838 | 30441 | 4 | 12631935 | - | - |
