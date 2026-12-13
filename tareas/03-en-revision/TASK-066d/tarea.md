---
id: TASK-066d
titulo: "variantes reales `#[ignore]` (parte d de TASK-066)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1966733
tokens_implementacion: 8900331
tokens_revision: 1335340
creado: 2026-12-12
actualizado: 2026-12-13
dependencias: [TASK-066c]
---
## Objetivo

Parte d del troceo de TASK-066 (F9-4 Suite E2E del flujo con dos personas a la vez), partes TASK-066a, TASK-066b, TASK-066c, TASK-066d en la rama feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona.

Pruebas contra GitHub real (parte a del plan; la parte b, GitLab y el limite de F2-13, es TASK-188 por decision de Carlos el 2026-12-13): tres pushes simultaneos a la rama de estado e identidad real, con sufijo unico y limpieza al arrancar.

## Criterios de aceptacion
- [x] `cargo test -p tc2 --test plataforma_e2e -- --ignored equipo_real_contra_github`: tres `new` simultaneos a la rama de estado de GitHub acaban con 3 IDs distintos publicados y la carrera observada (registro del hook con mas de 3 pushes y algun reintento)
- [x] Identidad real en GitHub: el `asignado_a` publicado tras `start` lleva el id y login de `GET /user` del token de persona; la fila `start` dice `decidido_por` `agente` y el commit de estado es del bot de la App 5832411
- [x] Los E2E refactorizados de GitHub (`persona_aprueba_pr_del_agente`, `review_abre_el_pr_del_agente_contra_develop`) siguen en verde con red, y la suite local sin `--ignored` en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T03:39:34Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T03:46:26Z | approve | automatico | persona | 0.22.0 |
| 2026-12-13T03:46:28Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T04:34:43Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T03:45:17Z | diseno | agente:a1a36e1e4a4195251 | 52 | 112128 | 1830021 | 24532 | 35 | 1966733 | - | - |
| 2026-12-13T04:34:43Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 78 | 54919 | 8816293 | 29041 | 11 | 8900331 | - | - |
| 2026-12-13T04:41:16Z | revision | agente:a06c1959cc9738730 | 28 | 106081 | 1221101 | 8130 | 5 | 1335340 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 0da3a0e5
- 4D — 0da3a0e5: helper buscado (`clonar` sale de `preparar_rama`; `agente_app` de las dos copias de `plataforma_e2e.rs`; `hasta_no_agotada` del bucle de `equipo.rs`), usos buscados (`persona_aprueba_pr_del_agente`, `review_abre_el_pr_del_agente_contra_develop`, `fase_altas`), criterios citados (tres altas simultaneas, identidad real, E2E refactorizados), 2 tests mutados contra GitHub real (rechazo sin reintento: rojo con `denegada`; agente como persona: rojo en la fila `start`)

## Verificacion ligera

- 2026-12-13T04:41:25Z: ronda 1; commit revisado 9cffbd2812a1b00bc4a8e560ddc39ac2b3bb0995; commit verificado b5aa0d0f6bc21ec7e28118cacae9bb6eee4163bf; ficheros: crates/tc2/tests/comun/mod.rs; corregidos: ninguno; pendientes: ninguno
