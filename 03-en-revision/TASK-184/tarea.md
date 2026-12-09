---
id: TASK-184
titulo: "tc2 resultado: escribir el Resultado de una tarea en la rama de estado"
tipo: feature
sprint: 0
etiquetas: [seguimiento-062b]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-184-tc2-resultado-escribir-el-resultado-de-u
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 9538878
tokens_revision: null
creado: 2026-12-08
actualizado: 2026-12-09
dependencias: []
---
## Objetivo

finish exige ## Resultado relleno pero ninguna orden de tc2 lo escribe: hoy hay que hacer commit y push a mano en tareas/ (docs/guia.md, paso 5). Una orden tc2 resultado TASK-NNN <fichero>, como plan guardar, lo escribe y publica en la rama de estado, y la guia la usa en lugar de git.

## Criterios de aceptacion
- [ ] tc2 resultado TASK-NNN <fichero> escribe la seccion ## Resultado del tarea.md en la rama de estado y la publica; con un fichero vacio o la tarea fuera de en-revision rechaza con motivo
- [ ] docs/guia.md y docs/guia.en.md usan tc2 resultado en el paso 5 y ya no citan git

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T13:45:11Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T13:47:06Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T13:47:07Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T14:21:51Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 739bec1a
- code-quality-reviewer — 739bec1a
- 4D — 739bec1a: helper buscado (plan::guardar como patron, Lanzada::tarea, Cuerpo::poner_seccion, lectura::fichero_o_uso con los TEXTOS de plan, grande_de), usos buscados (ninguna orden escribia ## Resultado; los textos de lectura se reutilizan de plan sin copiarlos), criterios citados (C1 y C2 en los doc de tests), 5 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T14:21:51Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 60 | 43220 | 9475317 | 20281 | 5 | 9538878 | - | - |
