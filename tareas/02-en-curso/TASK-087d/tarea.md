---
id: TASK-087d
titulo: "Presupuesto (parte d de TASK-087)"
tipo: feature
sprint: 4
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1780973
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-01
actualizado: 2026-12-01
dependencias: [TASK-087c]
---
## Objetivo

Parte d del troceo de TASK-087 (F4-8 Fallos, presupuesto, reanudacion e informe del lote), partes TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e en la rama feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in.

Presupuesto de tokens y de tiempo del lote, comprobado antes de reservar cada tarea con lo gastado segun `metricas::fila`.

## Criterios de aceptacion
- [ ] `--presupuesto-tokens` y `--presupuesto-tiempo` quedan en `lanzado`; ampliarlos con `--reanudar` deja un evento `presupuesto`, y un diario viejo se sigue leyendo
- [ ] Antes de reservar, si lo gastado mas una tarea tipica pasa el presupuesto, el lote para con `presupuesto-de-lote` sin apartar nada
- [ ] Lo gastado sale de `metricas::fila` sobre las tareas del lote y del tiempo desde `lanzado`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T12:23:52Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T12:30:22Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T12:30:24Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T12:30:21Z | diseno | agente:aeaf727353661dd80 | 48 | 107066 | 1650576 | 23283 | 33 | 1780973 | - | - |
