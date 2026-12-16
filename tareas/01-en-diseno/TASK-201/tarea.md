---
id: TASK-201
titulo: "tc2 actualizar: medida real sobre una copia de Topoplanet (parte d de TASK-064c)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-201-tc2-actualizar-medida-real-sobre-una-cop
asignado_a: charlie.bk@gmail.com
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

Migrar una copia de Topoplanet (1193 tareas 0.16) con un remoto bare local, sin GitHub y sin gasto, y anotar las cifras del criterio y los tiempos. rama feature/task-064-f9-2-taskctl-actualizar; plan en tareas/01-en-diseno/TASK-064c/planificacion/plan-final.md (troceo decidido por Carlos el 2026-12-15).

## Criterios de aceptacion
- [ ] tc2 actualizar --simular y --plan <hash> sobre la copia en %LOCALAPPDATA%/pruebas-claude/taskcodetwo/task-064c/copia: la linea del criterio da tareas=N de N, diferencias=0, roadmap=iguales, merge-base=ninguna, historia=N/N y follow=N/N (o las tareas con --follow ya roto en develop, nombradas)
- [ ] Tiempo del split (git subtree split -P tareas <base> cronometrado), tiempo total de --plan y numero de procesos git del criterio, en ## Resultado
- [ ] Nota de TASK-064c en docs/adr/F1-12-actualizacion-entre-versiones.md, punto 4 (codigo del criterio en rojo, esperando motivo=pr, forma de --deshacer), y el parrafo del punto 9 sobre ToolsaWeb marcado como sustituido por Topoplanet
- [ ] La carpeta de la copia se borra al cerrar, tras comprobar que no queda nada sin subir; el Topoplanet real no cambia (git status y refs iguales antes y despues)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T14:20:33Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T14:26:19Z | diseno | agente:a937bc76ce53e6524 | 56 | 84055 | 1588757 | 22421 | 38 | 1695289 | - | - |
