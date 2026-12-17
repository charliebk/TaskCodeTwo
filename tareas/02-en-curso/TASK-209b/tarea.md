---
id: TASK-209b
titulo: "auto sin parada (parte b de TASK-209)"
tipo: feature
sprint: 0
etiquetas: [cli, github]
complejidad: alta
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-209-revision-local-y-cierre-sin-puertas
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2025135
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-17
dependencias: [TASK-209a]
---
## Objetivo

Parte b del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

`auto::tras_review` delega la revision local en `Local` (variante nueva de `Delegado`, `auto/fase.rs:13`) y trata el informe local como `ok`/`fallo`; skill `auto` al dia.

## Criterios de aceptacion
- [ ] `tc2 auto` no se para con `sin-revisor` en `Local`; `sin_revisor_para` renombrado, invariante intacto

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T01:25:25Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T04:14:23Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T04:14:24Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T01:31:23Z | diseno | agente:a2109604ec6935fee,ad9a61785af7908b6,a92e25a6e2affdb96,a376d0407334ec45a | 100 | 222580 | 1766870 | 35585 | 71 | 2025135 | - | - |
