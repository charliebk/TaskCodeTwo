---
id: TASK-069a
titulo: "Topoplanet migrado de verdad (parte a de TASK-069)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-069-f9-7-piloto-topoplanet-actualizado
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2562435
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-16
dependencias: [TASK-064c]
---
## Objetivo

Parte a del troceo de TASK-069 (F9-7 Piloto: Topoplanet actualizado y 10 tareas con la 2.0), partes TASK-069a, TASK-069b, TASK-069c en la rama feature/task-069-f9-7-piloto-topoplanet-actualizado.

Dejar Topoplanet en la 2.0 sin perder tareas, dependencias, hitos ni historial (C1): foto y binario; P1; tarea de Topoplanet de lectores en doble forma cerrada con la 0.16 (P2); `--simular` con inventario como guardian y con `--config`; `--plan` real autorizado (P3) y PR mergeado por Carlos con CI verde (P4); `tc2 doctor`, recuento independiente, panel y foto final con el stash igual; nota en el ADR F1-12; P5 deja puertas e identidades listas; `--deshacer` como salida.

Objetivo de la tarea entera:

> Piloto unico de la 2.0: Topoplanet (C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet) actualizado con `taskctl actualizar` y 10 tareas suyas trabajadas con la 2.0. Decision de Carlos del 2026-11-28: Topoplanet sustituye a OpenDockTrading y a ToolsaWeb como pilotos (F9-8 ToolsaWeb descartada el 2026-12-01 en TASK-171, sin fusionar nada aqui).
>
> Tarea F9-7 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F9-2, F9-6.

## Criterios de aceptacion

- [ ] Topoplanet tiene una tarea 0.16 cerrada que hace que el panel y `comprobar fichas` lean las dos formas (`tareas/0N-x/TASK-NNN/` y `tareas/TASK-NNN/`) y que el CI monte `taskcodetwo/tareas`, con un test que cuenta lo mismo en las dos (mutacion: sin la rama de la carpeta fija, rojo)
- [ ] `tc2 actualizar --plan <hash>` sobre el Topoplanet real (tras `--simular` con inventario: `huecos-bloqueantes=0`) da `tareas=N/N formato2=N/N diferencias=0 roadmap=iguales merge-base=ninguna historia=N/N follow=N/N`, y el PR de `actualizar/formato-2` lo mergea Carlos con merge commit y CI verde
- [ ] Tras el merge: `tc2 doctor` da `formato: 2`, el recuento de `git ls-tree origin/taskcodetwo/tareas` casa con el de las carpetas 0.16 del primer padre, el panel cuenta las mismas tareas y el stash de Carlos sigue igual
- [ ] Nota en el ADR F1-12 (RR-13 ejecutado sobre Topoplanet real en GitHub) y puertas e identidades de la 2.0 listas en Topoplanet (P5)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T16:16:12Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T16:26:39Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T16:26:40Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T16:23:45Z | diseno | agente:a8f8dba9004e58ec1 | 80 | 106029 | 2426988 | 29338 | 60 | 2562435 | - | - |
