---
id: TASK-058a
titulo: "nucleo metricas, fuente de la 0.16 y orden (parte a de TASK-058)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2375428
tokens_implementacion: 23040476
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-01
dependencias: [TASK-042, TASK-051]
---
## Objetivo

Parte a del troceo de TASK-058 (F8-1 metricas: tiempo por fase, rondas, hallazgos, tokens y minutos), partes TASK-058a, TASK-058b, TASK-058c en la rama feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal.

Esta tarea (60 min): `fila` y `por_version`, fuente de la 0.16, orden `tc2 metricas`. Reproduce la tabla de EFECTO.

Objetivo de la tarea entera:

> `metricas`: tiempo por fase, rondas, hallazgos, tokens y minutos de CI repetidos, por tarea, versión y repo
>
> Tarea F8-1 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F5-2, F6-5.

## Criterios de aceptacion

- [ ] `tc2 metricas --por-version --hasta 2026-11-13` sobre ToolsaWeb y OpenDockTrading reproduce n, mediana plan→finish, rondas medias y tokens medios de la tabla de docs/auditoria/EFECTO-016-2026-11-13.md (diferencias anotadas con su causa)
- [ ] Paridad exacta por fila y por version con `taskctl metricas --json --por-version` sobre un fixture sintetico
- [ ] API publica sin E/S `metricas::{fila, por_version, Fila, GrupoVersion}` para TASK-087 y F8-7

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T01:48:17Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T07:27:25Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T07:27:26Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T07:49:16Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T01:54:50Z | diseno | agente:a98e5b1d5784aa986 | 52 | 150643 | 2206377 | 18356 | 47 | 2375428 | - | - |
| 2026-12-01T07:49:05Z | implementacion | agente:a5623b399b0151e06 | 184 | 306692 | 20587486 | 82022 | 14 | 20976384 | - | - |
| 2026-12-01T07:49:16Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 14 | 12420 | 2047619 | 4039 | 1 | 2064092 | - | - |

## Autorrevision

- rust-wasm-reviewer — 51401e4f
- code-quality-reviewer — 51401e4f
- 4D — 51401e4f: helper buscado (ventanas_pausa, tramo, mediana, tabla_md, transiciones), usos buscados (sin_pausas solo en metricas::fila; texto_fecha en lector unico de transiciones), criterios citados (parte a: C1 evidencia, C2 paridad, C3 API), 2 tests mutados (primer finish, tramo)
