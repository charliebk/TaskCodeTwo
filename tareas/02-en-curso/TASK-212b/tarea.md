---
id: TASK-212b
titulo: "plan e historia (120 min) (parte b de TASK-212)"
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
tokens_diseno: 3640675
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-17
actualizado: 2026-12-18
dependencias: [TASK-212a]
---
## Objetivo

Parte b del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

Una acción de legado por fichero, con su hash; `legado/**` en el commit de formato 2 (`construir_commit_de_entradas`); la copia de `.git/taskcode/` hasheada en la misma lectura. Test: el tercero de C1, sin la parte de `--informe`.

## Criterios de aceptacion
- [ ] `tc2 actualizar` deja en `legado/` de la rama `taskcodetwo/tareas`, en el mismo commit de formato 2, `.taskcode/config.yml` byte a byte (comentarios incluidos), `docs/BOARD.md`, `docs/INDEX.md`, `docs/METRICAS.md`, `docs/registro-puertas.md`, `docs/doctor-deploy/**`, `.taskcode/doctor-deploy.yml` y `.git/taskcode/**` del clon, con test de git real; quitar una ruta de la lista lo pone en rojo
- [ ] El plan lista una accion de legado por fichero con su hash, y `CHANGELOG.md` del proyecto queda con el mismo hash, con test

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T00:47:32Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T00:59:46Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T00:59:48Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T00:54:42Z | diseno | agente:ac84eab14e1d968fa,ad25e7e68c39d79a5,a1cf9a2f374a06928,ad9955c7d688f0d33 | 124 | 335869 | 3254018 | 50664 | 92 | 3640675 | - | - |
