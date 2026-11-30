---
id: TASK-123
titulo: "Seguimiento de F3-4: menores aceptados de tc2 roadmap"
tipo: fix
sprint: 0
etiquetas: [roadmap, tests]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-123-seguimiento-de-f3-4-menores-aceptados-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 728888
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-17
actualizado: 2026-11-30
dependencias: []
---
## Objetivo

Cerrar los MENORES aceptados en TASK-031.

## Criterios de aceptacion
- [ ] restaurar_indice tiene un test que falla si se anula su llamada (crates/tc2/tests/roadmap.rs)
- [ ] Una zona manual con CRLF puro o con CR sueltos se conserva byte a byte (test)
- [ ] Dos clones con distinto origin/develop dan el mismo ROADMAP para un asignado_a heredado o --comparar lo explica (test)
- [ ] Un ROADMAP de la 0.16 con texto dentro de la marca de fin se migra o se avisa con el arreglo (test)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:42Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T03:01:57Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T03:01:59Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:31:03Z | diseno | agente:a5338c68e63629331 | 32 | 74344 | 637502 | 17010 | 23 | 728888 | - | - |
