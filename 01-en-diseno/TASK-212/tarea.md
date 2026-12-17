---
id: TASK-212
titulo: "actualizar conserva todo y demuestra que no pierde datos"
tipo: feature
sprint: 9
etiquetas: [migracion, cli]
complejidad: alta
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-212-actualizar-conserva-todo-y-demuestra-que
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2568612
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-17
actualizado: 2026-12-17
dependencias: [TASK-211]
---
## Objetivo

Implementa la tabla de la TASK-211: tc2 actualizar traduce cada dato de la 0.16/0.2x a su equivalente de la 2.0 y lo que la 2.0 no usa lo guarda legible (bloque legado en el frontmatter de formato 2 y carpeta legado/ en la rama de estado taskcodetwo/tareas), y un informe demuestra campo a campo que no se pierde nada. Reutiliza migrar/formato2.rs, migrar/adopcion.rs y migrar/criterio.rs. Para un proyecto ya migrado (Topoplanet en la TASK-069a) recupera lo descartado desde el commit anterior a la migracion.

## Criterios de aceptacion
- [ ] Los campos y ficheros que hoy se descartan (revision_codex, ultimo_commit_revisado, .git/taskcode/, BOARD, INDEX y el resto de la tabla de la TASK-211, mas docs/METRICAS.md, docs/registro-puertas.md y docs/doctor-deploy/ que puede escribir el plugin 0.2x) quedan traducidos o en legado, legibles por tc2, con test por cada uno; el CHANGELOG.md del proyecto no se toca (decision de Carlos, fila 71 de la adenda de F1-12)
- [ ] tc2 actualizar --informe compara origen y destino (recuento y hash por tarea y por campo) y termina en 0 datos perdidos o se para con motivo; quitar un campo en la conversion lo pone en rojo (mutacion)
- [ ] En un proyecto ya migrado, tc2 actualizar --desde <sha> --plan <hash> recupera a legado lo descartado desde el commit anterior a la migracion (--informe solo lee), probado con una copia de Topoplanet

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T22:44:19Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T22:51:17Z | diseno | agente:aaae6bcde5e9136a7,a469e0be8ef5b3028,aee9f98f1c47b9c22,a6874907b7541de41 | 100 | 256384 | 2275029 | 37099 | 63 | 2568612 | - | - |
