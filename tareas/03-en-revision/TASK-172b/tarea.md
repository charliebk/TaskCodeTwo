---
id: TASK-172b
titulo: "coste al parar (parte b de TASK-172)"
tipo: feature
sprint: 3
etiquetas: []
complejidad: media
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-172-f3-14-parar-una-tarea-guardando-todos-su
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2190611
tokens_implementacion: 21664378
tokens_revision: null
creado: 2026-12-01
actualizado: 2026-12-01
dependencias: [TASK-172a]
---
## Objetivo

Parte b del troceo de TASK-172 (F3-14 Parar una tarea guardando todos sus datos), partes TASK-172a, TASK-172b en la rama feature/task-172-f3-14-parar-una-tarea-guardando-todos-su.

Objetivo: operacion `RegistrarCoste` en la transaccion, con su fuente, y `pausa` la compone.

## Criterios de aceptacion
- [ ] Parar registra el coste acumulado en `## Coste` y `reanudar` lo muestra (test)
- [ ] Repetir la pausa o volver a ejecutar la pendiente no duplica el coste (test)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T18:29:16Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T18:55:11Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T18:55:12Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T19:23:25Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T18:55:10Z | diseno | agente:a0f31fe73d8fa5ef4,a4cf20d5d034909d5,a9ca6be219600a43b | 82 | 194429 | 1961457 | 34643 | 63 | 2190611 | - | - |
| 2026-12-01T19:23:24Z | implementacion | agente:a82bdfc0ac234748d | 156 | 302829 | 16938406 | 96701 | 8 | 17338092 | - | - |
| 2026-12-01T19:23:25Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 12 | 10708 | 4312128 | 3438 | 0 | 4326286 | - | - |

## Autorrevision

- rust-wasm-reviewer — 77eb3cd6
- 4D — 77eb3cd6: helper buscado (anadir_transicion extraido a anadir_fila, tabla_md::tabla, Fila::tokens_total, FASES_TOKENS), usos buscados (lector de ## Coste unico en Cuerpo::costes y real.rs migrado; Pausar ampliada sin operacion nueva), criterios citados (C1, C2), 5 tests mutados
