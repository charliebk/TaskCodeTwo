---
id: TASK-200
titulo: "tc2 actualizar --deshacer: revert por PR y congelacion (parte c de TASK-064c)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y
asignado_a: charlie.bk@gmail.com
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

Tras el merge del PR, tc2 actualizar --deshacer deja el revert del merge en la rama actualizar/deshacer, publicada, con la orden para abrir su PR, y un commit de congelacion publicado en la rama de estado, sin forzar ni borrar (F1-5). rama feature/task-064-f9-2-taskctl-actualizar; plan en tareas/01-en-diseno/TASK-064c/planificacion/plan-final.md (troceo decidido por Carlos el 2026-12-15).

## Criterios de aceptacion
- [ ] leer_opciones (migrar.rs) acepta --deshacer, excluyente con --simular y --plan; sin marcador con completa: true o sin el merge en develop sale rechazada con su motivo y no toca nada (test deshacer::tests::sin_marcador_completo_no_toca_nada)
- [ ] crates/tc2/src/migrar/deshacer.rs construye el revert con merge-tree --write-tree y commit-tree, sin tocar arbol de trabajo ni indice; el arbol de actualizar/deshacer es la punta de develop con el cambio de actualizar/formato-2 deshecho (test en crates/tc2/tests/actualizar_proyecto.rs)
- [ ] La rama de estado avanza por fast-forward (estado::adelantar) un commit con el mismo arbol y el trailer Congelada-por:; el remoto la tiene sin force y for-each-ref antes y despues solo anade refs
- [ ] Quitar el worktree y volver a la rama previa sale de vuelta_atras a desmontar(g, principal, m), compartida por vuelta_atras y --deshacer

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T09:30:26Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T09:35:13Z | diseno | agente:abadf7907c676060d | 44 | 87686 | 1211537 | 20292 | 25 | 1319559 | - | - |
