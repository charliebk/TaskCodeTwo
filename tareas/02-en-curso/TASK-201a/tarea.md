---
id: TASK-201a
titulo: "claves del criterio en verde y notas del ADR F1-12 (parte a de TASK-201)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-201-tc2-actualizar-medida-real-sobre-una-cop
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1695289
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-16
dependencias: [TASK-200b]
---
## Objetivo

Parte a del troceo de TASK-201 (tc2 actualizar: medida real sobre una copia de Topoplanet (parte d de TASK-064c)), partes TASK-201a, TASK-201b en la rama feature/task-201-tc2-actualizar-medida-real-sobre-una-cop.

`aplicar::criterio` devuelve el `Criterio` y `migracion_pr` anade sus claves a la linea `esperando motivo=pr` del verde (sin cambiar reintento ni `--deshacer`); el ADR F1-12 recoge en el punto 4 la salida real de `--plan` y `--deshacer` tras TASK-064c, 199 y 200, y en el punto 9 marca ToolsaWeb como sustituido por Topoplanet.

Objetivo de la tarea entera:

> Migrar una copia de Topoplanet (1193 tareas 0.16) con un remoto bare local, sin GitHub y sin gasto, y anotar las cifras del criterio y los tiempos. rama feature/task-064-f9-2-taskctl-actualizar; plan en tareas/01-en-diseno/TASK-064c/planificacion/plan-final.md (troceo decidido por Carlos el 2026-12-15).

## Criterios de aceptacion

- [ ] Con el criterio en verde, `tc2 actualizar --plan <hash>` sale `esperando motivo=pr` (7) con `tareas= formato2= diferencias= roadmap= merge-base= historia= follow=` detras de `base=`; la linea de reintento (`Previo::Terminada`) y la de `--deshacer` no cambian
- [ ] Nota en `docs/adr/F1-12-actualizacion-entre-versiones.md`, punto 4 («Nota de TASK-064c, TASK-199 y TASK-200»): criterio en rojo = `rechazada motivo=criterio vuelta-atras=hecha` (3) y no el codigo 6; en verde, `completa: true` antes del primer push, las dos ramas publicadas (estado primero), `esperando motivo=pr` (7) con plan, rama, base, claves del criterio y ordenes `gh`/`glab`; reintento por `--plan` (`reintento=si`); desaparece `sin-aplicar`; `--deshacer` (exige `completa`, revert con `merge-tree`/`commit-tree` en `actualizar/deshacer` con `Deshace:`, congela con `Congelada-por:` por fast-forward, publica sin borrar ni forzar, `esperando motivo=pr rama=actualizar/deshacer` (7), rechazos `sin-migracion`, `sin-merge`, `conflicto`, `deshacer-existente`, `estado-diverge`); sustituye a las notas de TASK-187c/187d sobre el ensayo y al «Codigo 6»; cada afirmacion con su `fichero:linea`
- [ ] Punto 9, parrafo de ToolsaWeb marcado como sustituido por Topoplanet (piloto unico, adenda de TASK-171), sin borrar el texto original

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T14:20:33Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T14:27:03Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T14:27:04Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T14:26:19Z | diseno | agente:a937bc76ce53e6524 | 56 | 84055 | 1588757 | 22421 | 38 | 1695289 | - | - |
