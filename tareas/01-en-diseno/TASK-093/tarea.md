---
id: TASK-093
titulo: "F9-10 Desinstalacion limpia de TaskCode 0.16"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-093-f9-10-desinstalacion-limpia-de-taskcode
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1751488
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-18
dependencias: [TASK-013, TASK-064c, TASK-212d]
---
## Objetivo

Desinstalación limpia de TaskCode 0.16 en la máquina y en los proyectos (plugin, status line, hooks, ficheros de estado bajo `.git`, caché del marketplace; `logs/` es del proyecto y no se borra, fila 78 de la adenda TASK-211 de F1-12), tras actualizar o sin hacerlo, con `--simular` (RR-16)

Tarea F9-10 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F9-2, F1-12.

Contexto (Carlos, 2026-11-14, RR-16): hace falta un comando para desinstalar de forma limpia tanto TaskCode (0.16) como TaskCodeTwo, sin dejar rastro en la máquina ni en los proyectos (plugin, CLI, status line, hooks, ficheros de estado, logs, caché del marketplace) y sin perder tareas ni historial salvo confirmación explícita de la persona.

Reformulacion de Carlos (2026-12-17): sustitucion limpia de TaskCode actual sin perder ningun dato. La desinstalacion solo procede con el informe sin perdida de la TASK-212 en verde y no borra nada que no este traducido o en legado.

## Criterios de aceptacion
- [ ] En una máquina y un proyecto con la 0.16 no queda rastro de ella
- [ ] las tareas y su historial se conservan
- [ ] Se niega a desinstalar si el informe sin perdida de `tc2 actualizar --informe` (TASK-212) no esta en verde, con test
- [ ] `--simular` lista cada cosa que borraria y donde quedo su dato (traducido o legado), con test

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T16:49:30Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T16:54:33Z | diseno | agente:ae6767c038236aa13 | 52 | 95151 | 1635713 | 20572 | 36 | 1751488 | - | - |
