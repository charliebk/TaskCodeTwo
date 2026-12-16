---
id: TASK-200b
titulo: "revert, congelacion y publicacion (parte b de TASK-200)"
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
tokens_diseno: 1391085
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-16
dependencias: [TASK-200a]
---
## Objetivo

Parte b del troceo de TASK-200 (tc2 actualizar --deshacer: revert por PR y congelacion (parte c de TASK-064c)), partes TASK-200a, TASK-200b en la rama feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y.

Con el merge localizado, el revert (`merge-tree --write-tree --merge-base=<M> <punta> <M^1>` y `commit-tree`) en `actualizar/deshacer`, la congelacion por fast-forward de la rama de estado con `Congelada-por:`, la publicacion de las dos con `publicar_ramas` (con la orden a repetir) y `desmontar`; sale `esperando motivo=pr rama=actualizar/deshacer`; desaparece `sin-implementar`.

## Criterios de aceptacion
- [ ] `crates/tc2/src/migrar/deshacer.rs` construye el revert sin tocar arbol de trabajo ni indice; el arbol de `actualizar/deshacer` en el bare es el de `git revert -m 1 M` sobre `origin/develop`, con `tareas/` y la config 0.16 (test `actualizar_proyecto::deshacer_revierte_y_congela_sin_borrar`)
- [ ] La rama de estado avanza por fast-forward (`estado::adelantar`) un commit con el mismo arbol y el trailer `Congelada-por:`; el remoto la tiene sin force y ninguna ref de `for-each-ref` desaparece; `actualizar/formato-2` sigue en su SHA
- [ ] Repetir `--deshacer` solo republica, sin un segundo commit de congelacion (test `deshacer::tests::repetir_solo_republica`); tras `--deshacer`, `tareas/.git` no existe y HEAD esta en `develop`
- [ ] `publicar_ramas` recibe la orden a repetir (`REF_OCUPADA`, `RAMA_REMOTA_DIVERGE`, `PUBLICACION_A_MEDIAS` con `{orden}`) y `esperando_pr` se generaliza a `pr_pendiente`; desaparece `sin-implementar`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T11:43:28Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T11:49:12Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T11:49:13Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T11:48:46Z | diseno | agente:a16f3a52294ccae8d | 48 | 79537 | 1288320 | 23180 | 28 | 1391085 | - | - |
