---
id: TASK-212c
titulo: "informe (120 min) (parte c de TASK-212)"
tipo: feature
sprint: 9
etiquetas: [migracion, cli]
complejidad: alta
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-212-actualizar-conserva-todo-y-demuestra-que
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2760394
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-17
actualizado: 2026-12-18
dependencias: [TASK-212b]
---
## Objetivo

Parte c del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

Las capas `campos` y `ficheros`, y `Modo::Informe { desde }` en solo lectura, con parada con motivo. Tests: los de C2 y el tercero de C1 completo.

## Criterios de aceptacion
- [ ] `tc2 actualizar --informe` solo lee y compara, por tarea, campo y fichero, el origen con lo escrito en la rama de estado (leido con git, no recalculado), y termina en `perdidos=0` mostrando los recuentos del origen, o sale distinto de 0 con cada `TASK-NNN#campo` perdido
- [ ] Con el interruptor de prueba que suelta un campo, o uno que altera un valor, `--informe` da `perdidos=1` dentro de la suite; con una base sin tareas ni config plana se para con motivo, con test

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T09:36:03Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T09:44:07Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T09:44:08Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T09:43:18Z | diseno | agente:a2e2f8ffe8e0ba4bc,a3222810a1c431e48,a93a765c110c30e1b,a4fb1ad63741696ca | 110 | 287693 | 2423254 | 49337 | 84 | 2760394 | - | - |
