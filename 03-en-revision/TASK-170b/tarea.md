---
id: TASK-170b
titulo: "autorrevision 4D exigida en review y Disfraz mas estricto (parte b de TASK-170)"
tipo: feature
sprint: 7
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2418635
tokens_implementacion: 13913793
tokens_revision: 3052210
creado: 2026-12-02
actualizado: 2026-12-02
dependencias: [TASK-170a]
---
## Objetivo

Parte b del troceo de TASK-170 (F7-5 Regla 4D preventiva en todo el ciclo del plugin), partes TASK-170a, TASK-170b, TASK-170c en la rama feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl.

Entrega: `Revisar::aplicar` lee `- 4D — <sha>: ... N tests mutados` (sha de la rama, N leido, N=0 valido), solo para tareas aprobadas con la version nueva; la ficha Disfraz suma tests que no comprueban, comentarios que prometen y stubs; `validar_uno` rechaza duplicacion o disfraz por debajo de IMPORTANTE.

## Criterios de aceptacion
- [ ] `review` sin la linea, o con un sha que no es de la rama, rechaza con su motivo
- [ ] una tarea aprobada con una version anterior no se bloquea
- [ ] una duplicacion declarada MENOR se rechaza con un motivo nuevo en `MOTIVOS`
- [ ] adenda a la ADR F1-9 escrita
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Autorrevision

- rust-wasm-reviewer — 5f2e4ad0
- code-quality-reviewer — 5f2e4ad0
- 4D — 5f2e4ad0: helper buscado (commit_de + es_ancestro sacados de commit_disponible a git::contiene, usado por ciclo y review; Cuerpo::seccion y transiciones; distribucion::comparar y hex_minuscula publico; Regla4d::ficha().severidad_minima; md() y estado::prueba); usos buscados (todas las fixtures con fila approve: ninguna >= 2.0.0; regla_4d_desconocida_se_rechaza ajustado; docs/ci/revision-ia.md con el motivo); criterios citados (C1 a C7 de la parte b); 13 tests mutados, los 13 en rojo
- Divergencias: el lector exige literalmente «tests mutados» («1 test mutado» da Err); caso disfraz CRITICO anadido para que la mutacion == muera; motivo nuevo tambien en docs/ci/revision-ia.md. Verificacion: tests afectados y clippy (recorte); la suite completa la pasa finish.

- rust-wasm-reviewer — 821c56d1
- code-quality-reviewer — 821c56d1
- 4D ronda 1 — 821c56d1: usos buscados (las 143 lineas 4D reales de tareas/*/*/tarea.md pasadas por el lector; adenda de F1-9); 3 tests mutados (sin singular, sin menores, sin guarda del signo), los 3 en rojo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T19:51:49Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T20:00:24Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T20:00:25Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T20:17:07Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T20:31:38Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T20:00:23Z | diseno | agente:ac803c2e8bfc7eb86 | 78 | 90942 | 2300494 | 27121 | 59 | 2418635 | - | - |
| 2026-12-02T20:17:07Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 10 | 15215 | 4126258 | 3720 | 0 | 4145203 | - | - |
| 2026-12-02T20:17:07Z | implementacion | agente:a24c651d3cc363c31 | 140 | 182816 | 9547233 | 38401 | 11 | 9768590 | - | - |
| 2026-12-02T20:25:39Z | revision | agente:a5784fda4b10f38f5 | 36 | 133530 | 2000378 | 14345 | 2 | 2148289 | 1 | rust-wasm-reviewer |
| 2026-12-02T20:25:39Z | revision | agente:a666dd97c0d19b4a3 | 18 | 111170 | 786868 | 5865 | 2 | 903921 | 1 | code-quality-reviewer |
