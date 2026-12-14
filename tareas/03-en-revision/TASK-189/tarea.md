---
id: TASK-189
titulo: "Hooks del proyecto en tc2 guardar y en los push de codigo"
tipo: feature
sprint: 0
etiquetas: [seguridad, git]
complejidad: simple
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-189-hooks-del-proyecto-en-tc2-guardar-y-en-l
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 3188889
tokens_revision: 13712484
creado: 2026-12-13
actualizado: 2026-12-14
dependencias: []
---
## Objetivo

Desde TASK-067a ningun git de tc2 ejecuta hooks (core.hooksPath=/dev/null), tampoco en tc2 guardar ni en el push de la rama de la tarea: un pre-commit de lint o el pre-push de Git LFS del proyecto ya no corren ahi. Decidir con la persona si esas operaciones de codigo, que equivalen a su propio git, recuperan los hooks y como, sin reabrir el hueco de F9-5 en las operaciones de estado.

## Criterios de aceptacion
- [ ] Decision de la persona documentada: hooks en guardar y push de codigo si o no, con motivo
- [ ] Si se recuperan, solo en esas operaciones; tests/seguridad.rs sigue en verde y un test prueba el pre-push de LFS o equivalente

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-14T00:34:07Z | plan | automatico | persona | 0.22.0 |
| 2026-12-14T00:34:08Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-14T00:34:10Z | start | automatico | persona | 0.22.0 |
| 2026-12-14T00:46:38Z | review | automatico | persona | 0.22.0 |
| 2026-12-14T00:59:54Z | review | automatico | persona | 0.22.0 |
| 2026-12-14T01:12:32Z | review | automatico | persona | 0.22.0 |
| 2026-12-14T01:22:45Z | review | automatico | persona | 0.22.0 |

## Autorrevision
- rust-wasm-reviewer — 1829f0ee
- code-quality-reviewer — 1829f0ee
- 4D — 1829f0ee: helper buscado (Git::comando ya decide el -c; guardia nuevo, sin equivalente previo; Fixture, remoto_y_clon, crear_rama_y_worktree, SIN_ESPERA de git_push.rs), usos buscados (git::push en pausa, reanudar y revision::publicar con derivado; publicar en push, actualizar-rama y tag: tag sin guardia; guardar y guardar_todo), criterios citados (1: decision en plan y adenda; 2: hooks solo en commit/push, seguridad.rs verde, pre-push probado), 3 tests mutados (sin guardia en guardar: rojo integracion; sin guardia en push: rojo integracion; guardia que ignora de_agente: rojos los dos)
- rust-wasm-reviewer — 51bc0121
- code-quality-reviewer — 51bc0121
- 4D ronda 1 — 51bc0121: helper buscado (que_hacer_al_publicar e informe_publicacion reutilizados; otro_clon y subir_a_develop de comun), usos buscados (que_hacer_al_publicar solo en informe_publicacion; MOTIVO_HOOK_LOCAL en intento_push y que_hacer), criterios citados (2; IMP-1/IMP-2 y MENORES de la ronda 1), 3 tests mutados (sin guardia en actualizar-rama: rojo integracion; sin hook-local: rojo integracion; Drop a false: rojo unitario)
- rust-wasm-reviewer — dc273512
- code-quality-reviewer — dc273512
- 4D ronda 2 — dc273512: usos buscados (con_hooks quitado, sin otros usos; push_con_traza solo en intento_push; correr sigue en el resto de remoto.rs), 1 test mutado (sin la rama de la traza: rojo git_push con un hook que escribe fatal:)
- rust-wasm-reviewer — aad52465
- code-quality-reviewer — aad52465
- 4D ronda 3 — aad52465: usos buscados (pre_push_fallido solo en push_con_traza; orden de ramas de intento_push revisado), 2 tests mutados (sin filtro por sid: rojo el unitario de la traza; sin la rama de la traza: rojo git_push)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-14T00:46:38Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 32 | 19287 | 3157767 | 11803 | 9 | 3188889 | - | - |
| 2026-12-14T00:59:53Z | revision | agente:a9ba2a48bd442bf38 | 46 | 129320 | 2279264 | 14447 | 14 | 2423077 | 1 | rust-wasm-reviewer |
| 2026-12-14T00:59:53Z | revision | agente:a7e100c5534b7ac4e | 36 | 111375 | 1574643 | 13750 | 10 | 1699804 | 1 | code-quality-reviewer |
| 2026-12-14T01:12:30Z | revision | agente:af3a35c8081b6ca44 | 66 | 136040 | 3469900 | 25088 | 5 | 3631094 | 2 | rust-wasm-reviewer |
| 2026-12-14T01:12:30Z | revision | agente:acc6c2bda2ce432ee | 36 | 128247 | 1725930 | 24203 | 2 | 1878416 | 2 | code-quality-reviewer |
| 2026-12-14T01:22:35Z | revision | agente:a9635d889486150cd | 44 | 146756 | 2468595 | 39881 | 3 | 2655276 | 3 | rust-wasm-reviewer |
| 2026-12-14T01:22:35Z | revision | agente:a8a010fe3c9556657 | 30 | 110846 | 1290107 | 23834 | 4 | 1424817 | 3 | code-quality-reviewer |

## Rondas extra
- Ronda 3: automatico por la regla de la cadena de Carlos (lo recomendado sin preguntar); IMP-1 de rust en la ronda 2 (pre-push que escribe fatal: caia en sinred), corregido con la traza trace2.
- Ronda 4: automatico por la regla de la cadena de Carlos; IMP-3 de calidad y R3-1 de rust en la ronda 3 (traza sin filtrar por sid), corregidos.
