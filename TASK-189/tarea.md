---
formato: 2
id: "TASK-189"
titulo: "Hooks del proyecto en tc2 guardar y en los push de codigo"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad", "git"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-189-hooks-del-proyecto-en-tc2-guardar-y-en-l"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 3188889
tokens_revision: 17748932
creado: "2026-12-13"
actualizado: "2026-12-14"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Desde TASK-067a ningun git de tc2 ejecuta hooks (core.hooksPath=/dev/null), tampoco en tc2 guardar ni en el push de la rama de la tarea: un pre-commit de lint o el pre-push de Git LFS del proyecto ya no corren ahi. Decidir con la persona si esas operaciones de codigo, que equivalen a su propio git, recuperan los hooks y como, sin reabrir el hueco de F9-5 en las operaciones de estado.

## Criterios de aceptacion
- [x] Decision de la persona documentada: hooks en guardar y push de codigo si o no, con motivo
- [x] Si se recuperan, solo en esas operaciones; tests/seguridad.rs sigue en verde y un test prueba el pre-push de LFS o equivalente

## Resultado

- **Decision de Carlos** (2026-12-13): los hooks del proyecto vuelven, solo
  en `tc2 guardar` (tambien el guardado de `pausa`) y en el push de la rama
  de la tarea (`pausa`, `reanudar`, publicacion de `actualizar-rama`).
  Documentada en el plan y en la adenda TASK-189 de F1-8.
- **Implementado**: guardia `Git::hooks_de_la_persona` en `git/puerto.rs`;
  mientras vive, solo `commit` y `push` van sin `core.hooksPath`. Un puerto
  `derivado` (entorno del agente, con su token: `review`, `lote`) nunca
  ejecuta hooks. Un pre-push que falla da `denegada motivo=hook-local` en un
  intento, leido de la traza trace2 de git (`Git::push_con_traza`), filtrada
  por el `sid` del git del push; texto de que hacer propio y adenda en F1-4.
- **Tests**: unitarios `los_hooks_de_la_persona_solo_en_commit_y_push` y
  `el_pre_push_fallido_se_lee_solo_del_git_del_push`; integracion
  `tests/git_push.rs::guardar_y_push_corren_los_hooks_del_proyecto`
  (pre-commit, pre-push, actualizar-rama, agente sin hooks, post-checkout
  sin correr, pre-push que falla escribiendo `fatal:` y lanzando un git).
  `tests/seguridad.rs` en verde.
- **Revision**: 4 rondas (2 extra por la regla de la cadena). Ronda 1:
  pre-push fallido tomado por falta de red (3 ejecuciones del hook), guardia
  de actualizar-rama sin test, `Tag` y anidado sin cubrir. Ronda 2: la
  heuristica por texto fallaba si el hook escribia `fatal:` -> traza trace2.
  Ronda 3 (CRITICO de rust, IMPORTANTE de calidad): la traza no filtraba los
  git anidados del hook -> filtro por `sid`. Ronda 4 aprobada por los dos.
- **Aceptado**: MEN-3 de calidad (tilde en el catalogo: el catalogo entero
  va sin tildes). Notas sin tabla: que el primer evento de la traza sea del
  git del push es practica de git, no contrato; si la carpeta de la traza no
  se crea, el fallo se clasifica como antes (en la adenda).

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
| 2026-12-14T01:55:12Z | finish | automatico | persona | 0.22.0 |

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
| 2026-12-14T01:30:07Z | revision | agente:a1aeddef3f62a7143 | 44 | 134228 | 2462016 | 41657 | 6 | 2637945 | 4 | rust-wasm-reviewer |
| 2026-12-14T01:30:07Z | revision | agente:adbc54a8a9b0fe095 | 26 | 108629 | 1264006 | 25842 | 8 | 1398503 | 4 | code-quality-reviewer |

## Rondas extra
- Ronda 3: automatico por la regla de la cadena de Carlos (lo recomendado sin preguntar); IMP-1 de rust en la ronda 2 (pre-push que escribe fatal: caia en sinred), corregido con la traza trace2.
- Ronda 4: automatico por la regla de la cadena de Carlos; IMP-3 de calidad y R3-1 de rust en la ronda 3 (traza sin filtrar por sid), corregidos.

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 81 min
- Paso de la hora: 81 min reales frente a 55 estimados
- Cierre (finish): 1490 s, de 2026-12-14T01:30:22Z a 2026-12-14T01:55:12Z
