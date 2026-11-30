---
id: TASK-126
titulo: "Seguimiento de F3-13: historia=sin-log en new e import y generador de la paridad"
tipo: fix
sprint: 0
etiquetas: [estimacion]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-126-seguimiento-de-f3-13-historia-sin-log-en
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1256440
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-18
actualizado: 2026-11-30
dependencias: []
---
## Objetivo

Cerrar lo que quedo fuera de los ficheros citados en la revision de TASK-083.

## Criterios de aceptacion
- [ ] tc2 new y tc2 import anaden historia=sin-log a su salida cuando el git log de develop falla (test)
- [ ] El script que genera tests/fixtures/estimacion/paridad-poc-f1-17.json vive en el repo junto al fixture y regenerarlo da el mismo fichero

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:48Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T05:51:34Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T05:51:36Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T20:19:07Z | diseno | agente:a0e9fc4904d0cab57 | 58 | 75702 | 1161667 | 19013 | 40 | 1256440 | - | - |
