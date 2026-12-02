---
id: TASK-170b
titulo: "autorrevision 4D exigida en review y Disfraz mas estricto (parte b de TASK-170)"
tipo: feature
sprint: 7
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2418635
tokens_implementacion: null
tokens_revision: null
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

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T19:51:49Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T20:00:24Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T20:00:25Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T20:00:23Z | diseno | agente:ac803c2e8bfc7eb86 | 78 | 90942 | 2300494 | 27121 | 59 | 2418635 | - | - |
