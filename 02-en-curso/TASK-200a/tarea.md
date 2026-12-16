---
id: TASK-200a
titulo: "opcion --deshacer, rechazos y extracciones (parte a de TASK-200)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1319559
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-16
dependencias: [TASK-199]
---
## Objetivo

Parte a del troceo de TASK-200 (tc2 actualizar --deshacer: revert por PR y congelacion (parte c de TASK-064c)), partes TASK-200a, TASK-200b en la rama feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y.

`desmontar` sale de `vuelta_atras` y `abrir_clon` de `preparar_aplicacion` (extracciones puras); `leer_opciones` acepta `--deshacer`, excluyente con `--simular` y `--plan`; sin marcador con `completa: true` (`sin-migracion`) o sin el merge en `develop` (`sin-merge`) sale `rechazada` sin tocar nada; con todo valido, `rechazada motivo=sin-implementar` (transitorio, lo quita la parte b).

Objetivo de la tarea entera:

> Tras el merge del PR, tc2 actualizar --deshacer deja el revert del merge en la rama actualizar/deshacer, publicada, con la orden para abrir su PR, y un commit de congelacion publicado en la rama de estado, sin forzar ni borrar (F1-5). rama feature/task-064-f9-2-taskctl-actualizar; plan en tareas/01-en-diseno/TASK-064c/planificacion/plan-final.md (troceo decidido por Carlos el 2026-12-15).

## Criterios de aceptacion

- [ ] `leer_opciones` (migrar.rs) acepta `--deshacer`, excluyente con `--simular`, `--plan` y `--config` (test `migrar::tests::deshacer_excluyente`)
- [ ] Sin marcador o con `completa: false` sale `rechazada motivo=sin-migracion` y refs, `status` y marcador quedan igual (test `deshacer::tests::sin_marcador_completo_no_toca_nada`)
- [ ] Con el verde publicado y un squash en `develop` (sin segundo padre `m.formato2`) sale `rechazada motivo=sin-merge` y `for-each-ref` queda igual en el clon y en el bare (test `actualizar_proyecto::deshacer_sin_merge_no_toca_nada`)
- [ ] Quitar el worktree y volver a la rama previa sale de `vuelta_atras` a `desmontar(g, principal, m)` y la apertura del clon a `abrir_clon`, sin cambio de comportamiento (tests de vuelta atras existentes en verde)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T09:30:26Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T09:50:24Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T09:50:25Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T09:35:13Z | diseno | agente:abadf7907c676060d | 44 | 87686 | 1211537 | 20292 | 25 | 1319559 | - | - |
