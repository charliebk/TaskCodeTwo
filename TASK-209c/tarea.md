---
formato: 2
id: "TASK-209c"
titulo: "finish con la rama ya mergeada (parte c de TASK-209)"
tipo: "feature"
sprint: 0
etiquetas: ["cli", "github"]
complejidad: "alta"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-209-revision-local-y-cierre-sin-puertas"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1758585
tokens_implementacion: 23959596
tokens_revision: 6804553
creado: "2026-12-16"
actualizado: "2026-12-17"
dependencias: ["TASK-209b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

`terminar::integrar` comprueba el ancestro antes del modelo de puertas, da `esperando` en `Local` con PR abierto y separa los dos `arreglo=` de la Regla 4D.

## Criterios de aceptacion
- [x] `finish` cierra en `Local` con la rama mergeada, sin `puertas-sin-origen` y sin conectar
- [x] `release` sin `revisor_id` sigue en `puertas-sin-origen`; `regla-4d-sin-informe` distingue `Local` de `Ci`
- [x] De la revision de TASK-209a: la puerta de la Regla 4D de `finish` no acepta un informe con `origen: local` cuando la base esta en `modo_revision: ci`; y hay tests que fijan el rechazo de evidencia incompleta al leer el check de CI (`aceptados_de_check`) y el `no-casa` por `ronda_de_titulo` de `leer_salida_veredicto`.

## Resultado

Implementado en d7d6db1f (feat) y bbb25780 (test); `cargo xtask verificar --perfil rapida` en verde.

- `revision/guardar.rs`: predicado unico `admitido(modo, origen)` (match exhaustivo; en `Ci` solo `ci`, en `Local` los dos); `informes_de_ultima_ronda(.., modo)` filtra por el JSON antes del `max` de ronda; `md_del_commit(.., sha, modo)` reutiliza `informe_del_commit`.
- `ciclo::Terminar`: `con_modo` y `con_merge(sha)`; suelo `Ci{origen: None}` (lote y reconstruccion). En `Local` con el commit mergeado, la Regla 4D se exige en el informe de ese commit; texto propio `REGLA_4D_SIN_INFORME_LOCAL`, mismo `motivo=`.
- `terminar::paso` lee el `Modo` una vez tras `git::traer` (ilegible, suelo `Ci`); `en_seco` y `arreglo_4d` dan `tc2 review TASK-NNN --informe <dir>` en `Local` y `tc2 review TASK-NNN` en `Ci`.
- `terminar::integrar(.., modo)`: en `Ci`, `integrar_con_puertas` (el de antes); en `Local`, `mergeado_sin_puertas`: sin conectar, punta de `origin/<rama>` (si falta, `rama-sin-origen`); si es ancestro de la base y hay merge de primer padre con ella como segundo padre, cierra; si es ancestro sin ese merge, `sin-merge-de-la-rama` (cubre la rama sin commits propios); sin mergear, conecta solo para `prs_abiertos`: con PR, `esperando pr=`; sin el, `rama-sin-mergear` (cubre squash/rebase, con arreglo en el texto). `integrar_pr` sin cambios: `release` sigue en `puertas-sin-origen`.
- Tests de la revision de TASK-209a: `aceptados_de_check_rechaza_la_evidencia_incompleta` y `salida_sin_ronda_en_el_titulo_no_casa`.
- 12 mutaciones con rojo observado (filtro por origen, filtro tras el `max`, `Local` sin locales, ronda alta en vez del commit, `Local` por puertas, PR ignorado, ancestro sin merge propio, rama ausente como `Error`, `arreglo=` fijo, `integrar_pr` sin modelo, `evidencia_completa`, `ronda_de_titulo`); con `Apuntes` se asevera `modelos` y `merges` vacios, y `Nada` donde no se debe conectar.

Desviaciones: «no es la propia base» se exige como merge de primer padre cuyo segundo padre es la punta de la rama (un fast-forward se rechaza con `sin-merge-de-la-rama`); squash/rebase no se distingue de «sin mergear y sin PR» sin consultar la plataforma (`rama-sin-mergear`); `arreglo=` por modo tambien en `regla-4d-sin-seccion`.

Pendiente: hotfix en `Local` sigue en `puertas-sin-origen` (209d/209e); el en seco previo en `Local` mira la ronda mas alta, no el commit mergeado (rechazo prematuro posible si solo el de mayor ronda carece de seccion 4D); `git::traer` sin `--prune`; `docs/guia.md` sin el modo sin puertas en `finish`.

Revision ronda 1 (rust-wasm-reviewer): aprobada con correcciones, sin CRITICO ni IMPORTANTE; fmt, clippy y `cargo test --locked -p tc2` (1378) en verde y 8 mutantes en rojo. MENORES aceptados sin corregir (ciclo corto): MEN-1 rechazo prematuro del en seco previo en `Local` (falso negativo, ya declarado); MEN-2 `lote::fin` construye `Terminar` con el suelo `Ci` (hoy inalcanzable: el lote rechaza el modo local; se anota en TASK-209d); MEN-3 `git::traer` sin `--prune` (sin cierre falso).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T06:41:43Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T08:54:07Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T08:54:08Z | start | automatico | persona | 0.22.0 |
| 2026-12-17T10:07:24Z | review | automatico | persona | 0.22.0 |
| 2026-12-17T11:30:28Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T06:46:46Z | diseno | agente:a371a37b691089cd6,a9e65af83d17738a7,a9c6179885a774af8,a2bec9e9948187034 | 88 | 220187 | 1503757 | 34553 | 65 | 1758585 | - | - |
| 2026-12-17T10:07:24Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 16 | 19121 | 1074134 | 4982 | 0 | 1098253 | - | - |
| 2026-12-17T10:07:24Z | implementacion | agente:a73de52c4df2fcf64 | 216 | 1163072 | 21615517 | 82538 | 64 | 22861343 | - | - |
| 2026-12-17T10:55:16Z | revision | agente:a42a761d18309d271 | 102 | 160007 | 6624628 | 19816 | 14 | 6804553 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — bbb25780
- code-quality-reviewer — bbb25780
- 4D — bbb25780: helper buscado (informe_del_commit, git::es_ancestro, git::merge_con_segundo_padre, git::commit_de, revision::modo, OPCION_INFORME), usos buscados (informes_de_ultima_ronda, integrar, Terminar::nueva), criterios citados, 12 tests mutados

## Duracion

- Estimada: 110 min
- Real (de la rama abierta al cierre con merge, sin pausas): 156 min
- Paso de la hora: 156 min reales frente a 110 estimados
- Cierre (finish): 2103 s, de 2026-12-17T10:55:25Z a 2026-12-17T11:30:28Z
