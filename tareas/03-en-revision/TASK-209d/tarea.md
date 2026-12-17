---
id: TASK-209d
titulo: "TASK-206 en Ci (parte d de TASK-209)"
tipo: feature
sprint: 0
etiquetas: [cli, github]
complejidad: alta
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-209-revision-local-y-cierre-sin-puertas
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1942556
tokens_implementacion: 38463844
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-17
dependencias: [TASK-209c]
---
## Objetivo

Parte d del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

Amplia el puerto para leer el check `revision-ia` de un PR mergeado (head que casa, filtro por App), lo guarda y cierra; adenda de ADR y E2E ignorado. Solo si Carlos acepta ampliar el puerto.

## Criterios de aceptacion
- [x] `finish` cierra tras un merge a mano en un repo con puertas en GitHub (check `revision-ia` del PR mergeado, con `modo` y `revisor_id` de la base de antes del merge); en GitLab rechaza con `no-soportada` sin escribir; doble y E2E `#[ignore]` en GitHub y GitLab

## Notas de partes anteriores

- De la revision de TASK-209c (MEN-2): `lote::fin` construye `Terminar` con el suelo `Ci{origen:None}`; si esta parte hace que el lote lea el modo de la base, revisarlo (hoy el lote rechaza `modo_revision: local`).

## Resultado

Implementado en 93507233 (feat) y 0bb2e653 (test); `cargo test -p tc2` y `cargo xtask verificar --perfil rapida` en verde. E2E `#[ignore]` sin ejecutar (la ejecucion real la decide Carlos).

- `config::de_commit(git, dir, rev)`; `de_base` lo usa con `origin/develop`. Tras el merge se lee la config de `<merge>^1` (modo y `revisor_id` de la base de antes del merge), tambien en `Local`.
- Puerto: operacion nueva `pr-mergeado` (`PR_MERGEADO`); por defecto en el trait `rechazada motivo=no-soportada` (GitLab). GitHub: `pr_mergeado` con el helper `prs_propios_de_rama` (lo usa tambien `verificacion_de_rama`; el filtro de repo propio pasa a `PrListaApi::propio`); filtra mergeado, rama, base y `merge_commit_sha`; uno da su numero, ninguno `sin-pr-mergeado`, varios `pr-mergeado-ambiguo prs=...`.
- `terminar/mod.rs`: `merge_de_la_rama` (git comun a los dos modos), `tras_el_merge` (modo de `^1`), `revisado_en_ci` (`pr_mergeado` + `leer_revision` sin tocarla, exige `sha == head` y verde, guarda con `revision::guardar`, ahora `pub(crate)`). Idempotente: con informe `Ci` verde del commit ya guardado cierra sin conectar. Motivos `rechazada`: `revision-ia-sin-terminar`, `revision-ia-no-verde`, `revision-ia-de-otro-commit`. Desaparecen `integrar_con_puertas` y `mergeado_sin_puertas`; hotfix pasa a `integrar_pr` con `rechazo_sin_pr` (el camino perdido era inalcanzable). `release` e `integrar_pr` sin cambios.
- Doble: `Parcial::pr_mergeado` hace panic por defecto; `Apuntes` con `pr_mergeado`, `mergeados`, `revision` y `lecturas`.
- Adenda en `docs/adr/F1-13-adaptador-de-plataforma.md`. E2E GitHub ampliado (base temporal, merge por PUT, `pr_mergeado` y `leer_revision`) y E2E GitLab `pr_mergeado_no_soportado_con_un_mr_mergeado`.
- 10 tests con mutacion y rojo observado (filtros de `pr_mergeado`, rol Persona, `mergeada_en_ci`, config de `^1`, check rojo/pendiente/otro sha, fast-forward y squash, GitLab, idempotencia).

Desviaciones: squash y rebase en `Ci` salen como `sin-pr` (sin sha de merge no se distinguen sin red); la Regla 4D en seco se aplaza en `Ci` si la rama ya esta mergeada y se exige sobre el informe recien guardado; `finish` usa `Rol::Persona` para `pr_mergeado` y `leer_revision`.

Pendiente: confirmar contra GitHub real que `merge_commit_sha` es el merge y `head.sha` la punta final (E2E sin ejecutar); tareas ya `en-revision` en `ci` que cerraban por «sin PR y rama en la base» ahora necesitan el check verde; GitLab en `ci` tras merge a mano rechaza siempre hasta leer su status (tarea aparte); MEN-2 de `lote::fin` sin tocar (el lote no lee el modo de la base en esta parte).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T11:30:46Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T11:40:33Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T11:40:34Z | start | automatico | persona | 0.22.0 |
| 2026-12-17T13:44:42Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T11:36:20Z | diseno | agente:a4eb13859e2d6edaa,a9046447058295503,abf0fa1565f537744,ad14a92d8f1146bed | 94 | 229105 | 1672514 | 40843 | 69 | 1942556 | - | - |
| 2026-12-17T13:44:42Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 20 | 88427 | 1160723 | 6915 | 4 | 1256085 | - | - |
| 2026-12-17T13:44:42Z | implementacion | agente:af9ea763d4f4dde3f | 332 | 524194 | 36545433 | 137800 | 77 | 37207759 | - | - |

## Autorrevision

- rust-wasm-reviewer — 0bb2e653
- code-quality-reviewer — 0bb2e653
- 4D — 0bb2e653: helper buscado (config::de_base, verificacion_de_rama, PrListaApi, leer_revision, revision::guardar, integrar_pr), usos buscados (integrar_con_puertas en finish y hotfix, de_base), criterios citados, 10 tests mutados
