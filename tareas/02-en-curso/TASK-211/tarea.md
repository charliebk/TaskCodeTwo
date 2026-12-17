---
id: TASK-211
titulo: "Inventario sin perdida de TaskCode 0.16/0.2x hacia la 2.0"
tipo: feature
sprint: 9
etiquetas: [migracion, adr]
complejidad: media
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-211-inventario-sin-perdida-de-taskcode-0-16
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1034341
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-17
actualizado: 2026-12-17
dependencias: []
---
## Objetivo

Antes de sustituir TaskCode actual por TaskCodeTwo hay que saber todo lo que deja la 0.16/0.2x en un proyecto y a donde va cada dato en la 2.0, sin perder ninguno (decision de Carlos 2026-12-17: conservar y traducir; lo que la 2.0 no usa queda legible en un bloque legado). Hoy tc2 actualizar descarta revision_codex y ultimo_commit_revisado (migrar.rs), la desinstalacion borra .git/taskcode/ y BOARD, INDEX y CHANGELOG no se tratan. Inventario de tareas (frontmatter, cuerpo, revision/, planificacion/, archivadas), .taskcode/config.yml, .git/taskcode/*, logs/, ROADMAP, BOARD, INDEX, CHANGELOG, hooks y status line, con su destino. Adenda del ADR docs/adr/F1-12-actualizacion-entre-versiones.md.

## Criterios de aceptacion
- [ ] Adenda en docs/adr/F1-12-actualizacion-entre-versiones.md con una fila por dato de la 0.16/0.2x (origen, destino en la 2.0 traducido o en legado, y como se comprueba) y ninguna fila sin destino
- [ ] El inventario se contrasta con una copia de Topoplanet anterior a su migracion y con TaskCodeTwo: todo fichero y campo que aparece en ellas esta en la tabla (lista de lo encontrado en la adenda)
- [ ] Dice como se recupera lo que la migracion de Topoplanet de la TASK-069a ya descarto, a partir del commit anterior a la migracion

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T21:42:53Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T21:48:26Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T21:48:28Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T21:47:55Z | diseno | agente:a80b9f42c850c6d92,a525245b28f093a09,aee2f7009fc42c42c | 66 | 123264 | 886716 | 24295 | 44 | 1034341 | - | - |
