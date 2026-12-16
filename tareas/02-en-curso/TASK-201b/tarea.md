---
id: TASK-201b
titulo: "medida real sobre la copia de Topoplanet (parte b de TASK-201)"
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
tokens_diseno: 991865
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-16
dependencias: [TASK-201a]
---
## Objetivo

Parte b del troceo de TASK-201 (tc2 actualizar: medida real sobre una copia de Topoplanet (parte d de TASK-064c)), partes TASK-201a, TASK-201b en la rama feature/task-201-tc2-actualizar-medida-real-sobre-una-cop.

Migrar una copia de Topoplanet con un remoto bare local, sin GitHub ni gasto, con el binario de la parte a: anotar la linea del criterio, el tiempo del split, el tiempo total de `--plan` y los procesos git del criterio, probar `--deshacer` sobre la copia y dejar el Topoplanet real intacto.

## Criterios de aceptacion
- [ ] `--simular` y `--plan <hash>` sobre `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-201\copia` con el bare local: la linea da `tareas=1193/1193 formato2=1193/1193 diferencias=0 roadmap=iguales merge-base=ninguna historia=N/N follow=N/N` (o las tareas con `--follow` ya roto en `develop`, nombradas); en rojo, la linea tal cual como hallazgo
- [ ] En `## Resultado`: tiempo del split (traza o cronometro), tiempo total de `--plan`, commits de `develop` y procesos `git` del criterio con la formula y el recuento
- [ ] La foto del Topoplanet real (status, refs, worktrees, stash) es igual antes y despues; la carpeta `task-201` se borra tras comprobarlo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T15:14:25Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T15:19:17Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T15:19:19Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T15:18:58Z | diseno | agente:afee5e6c6fc34161d | 38 | 77451 | 897854 | 16522 | 29 | 991865 | - | - |
