---
id: TASK-208
titulo: "el lote se repite sin fin si una correccion no deja commit"
tipo: fix
sprint: 0
etiquetas: [cli]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-208-el-lote-se-repite-sin-fin-si-una-correcc
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1017115
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-17
dependencias: []
---
## Objetivo

En el lote real de TASK-091b (ejecucion 1) el agente guardo una correccion identica: tc2 guardar dio sin-cambios y tc2 lote volvio a pedir delegar=correccion unas 35 veces seguidas hasta un corte de red. El lote (o auto) debe detectar una correccion sin commit nuevo y parar o apartar la tarea en vez de repetir la fase sin fin.

## Criterios de aceptacion
- [ ] si tras delegar=correccion la rama de la tarea sigue en el mismo sha, la siguiente llamada de tc2 lote no vuelve a delegar la misma correccion sin fin: para o aparta la tarea con un motivo propio; test con dobles en lote.rs y mutacion

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T17:36:37Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T17:41:24Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T17:41:25Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T17:39:40Z | diseno | agente:a7d0183b463718808 | 38 | 80100 | 926954 | 10023 | 22 | 1017115 | - | - |
