---
id: TASK-212d
titulo: "recuperación (parte d de TASK-212)"
tipo: feature
sprint: 9
etiquetas: [migracion, cli]
complejidad: alta
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-212-actualizar-conserva-todo-y-demuestra-que
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2675657
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-17
actualizado: 2026-12-18
dependencias: [TASK-212c]
---
## Objetivo

Parte d del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

`RecuperarLegado` por `transaccion`, con fusión, relectura, cerrojo y aborto si la ref cambió. Tests: los de C3.

El ensayo en la copia de Topoplanet (1200 tareas, 2400 claves) sale a una tarea propia por decision de Carlos (2026-12-18): `taskctl trocear` no admite trocear una parte.

## Criterios de aceptacion
- [ ] En un proyecto ya migrado, `tc2 actualizar --desde <sha> --plan <hash>` anade bajo `legado:` solo las claves que faltan (fusion sobre el bloque leido, relectura antes del commit, un commit en `taskcodetwo/tareas` sin `--force`, aborto si la ref cambio) sin tocar el cuerpo posterior; repetirlo da 0 claves nuevas, con test de git real
- [ ] Con una base equivocada (sin tareas 0.16, o que no es la base de esa migracion) se para con motivo y no escribe, con test

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T11:50:32Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T11:59:52Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T11:59:54Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T11:57:29Z | diseno | agente:a0329ab84b3a6a926,ac063e188bdb5976d,aa1005c902adefc44,a8f1cee184cfef59f | 102 | 290208 | 2334149 | 51198 | 70 | 2675657 | - | - |
