---
id: TASK-124
titulo: "Seguimiento de F3-5: menores aceptados de tc2 board y status"
tipo: fix
sprint: 0
etiquetas: [tablero, tests]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-124-seguimiento-de-f3-5-menores-aceptados-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1048755
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-17
actualizado: 2026-11-30
dependencias: []
---
## Objetivo

Cerrar los MENORES aceptados en TASK-032.

## Criterios de aceptacion
- [ ] La linea Ilegibles: pasa por sanear y sanear filtra U+2060..2064, U+00AD y U+061C (test en tablero.rs)
- [ ] Con varios PR en la misma rama se prefiere uno que no es borrador; respuesta invalida de prs_abiertos con texto propio (tests)
- [ ] El test de C3a distingue el orden de listas (estado con al menos dos listas)
- [ ] El texto de board y status sin --json sale en el idioma de la persona sin cambiar el --json (test)
- [ ] La adenda de F1-4 dice que solo board escribe avisos en stderr

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:44Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T04:20:48Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T04:20:50Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:31:05Z | diseno | agente:a22bd339eefc9f053 | 38 | 76464 | 956584 | 15669 | 29 | 1048755 | - | - |
