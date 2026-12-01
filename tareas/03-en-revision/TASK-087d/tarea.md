---
id: TASK-087d
titulo: "Presupuesto (parte d de TASK-087)"
tipo: feature
sprint: 4
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1780973
tokens_implementacion: 11832775
tokens_revision: 3228493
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
| 2026-12-01T12:56:58Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T13:17:06Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T12:30:21Z | diseno | agente:aeaf727353661dd80 | 48 | 107066 | 1650576 | 23283 | 33 | 1780973 | - | - |
| 2026-12-01T12:56:55Z | implementacion | agente:a9df638ccacf3f5a3 | 106 | 212415 | 8728958 | 51667 | 8 | 8993146 | - | - |
| 2026-12-01T12:56:58Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 12 | 12536 | 2824380 | 2701 | 1 | 2839629 | - | - |
| 2026-12-01T13:12:16Z | revision | agente:a466a567f2df17c6a | 50 | 147901 | 3063009 | 17533 | 6 | 3228493 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 4227ef22
- 4D — 4227ef22: helper buscado (metricas::fila, estimacion::mediana, fecha::segundos_de, patron rev() de pr_final), usos buscados (Evento::con_presupuesto en Lanzar y en la ampliacion; Lanzar::nuevo sin cambiar), criterios citados (C1-C3), 4 tests mutados
- rust-wasm-reviewer — a87b1f79
- 4D ronda 1 — a87b1f79: usos buscados (ampliar solo en paso), 1 test mutado (limite solo del pedido, rojo)
