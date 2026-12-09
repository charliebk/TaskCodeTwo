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
tokens_revision: 5072209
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
| 2026-12-09T14:56:20Z | revision | agente:a5ff23c9b26b3cdc4 | 26 | 98365 | 1077892 | 7078 | 3 | 1183361 | 1 | rust-wasm-reviewer |
| 2026-12-09T14:56:20Z | revision | agente:a840edd2276aa909f | 80 | 339732 | 3535579 | 13457 | 9 | 3888848 | 1 | code-quality-reviewer |
- rust-wasm-reviewer — 20679a7e
- code-quality-reviewer — 20679a7e
- 4D menores — 20679a7e: usos buscados (resultado.md solo en las dos guias y su test), 1 test mutado

## Verificacion ligera

- 2026-12-09T14:57:37Z: ronda 1; commit revisado d6cc83534abb9ad26a672255d065bf69d00e07fc; commit verificado 20679a7ed1cb2e88a423f810a9daebaa16c9af1a; ficheros: crates/tc2/tests/referencia.rs, docs/guia.en.md, docs/guia.md; corregidos: MEN-1, MEN-1b, MEN-2; pendientes: ninguno
