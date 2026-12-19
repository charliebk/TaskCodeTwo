---
formato: 2
id: "TASK-173"
titulo: "tc2 finish encola en la merge queue"
tipo: "feature"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-173-tc2-finish-encola-en-la-merge-queue"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 7121537
tokens_revision: 1968519
creado: "2026-12-02"
actualizado: "2026-12-09"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Carlos eligio merge-pr por la API en TASK-054; encolar en la merge queue de GitHub queda como opcion aparte.

## Criterios de aceptacion
- [x] con la merge queue activa en la rama base, tc2 finish encola el PR en vez de mergearlo por la API
- [x] sin merge queue, tc2 finish sigue mergeando por la API como hoy

## Resultado

Hecho: `merge-pr` de GitHub (y por tanto `finish` y `release`, que lo llaman por `terminar::integrar_pr`) mira las reglas de la rama base; con una regla `merge_queue` no mergea por la API: lee el PR por GraphQL (`isInMergeQueue`) y, si no esta ya en la cola, lo encola con `enqueuePullRequest` y el head evaluado como `expectedHeadOid`. Sale `esperando motivo=en-cola` con la posicion; `finish` queda esperando sin escribir el estado y, cuando la cola mergea, el siguiente `finish` cierra por la rama sin PR. Sin cola (sin la regla, 404 o aviso de plan) mergea por la API como antes. Los `integrar-en-lote` no miran la cola. Los `errors` de GraphQL dan `rechazada motivo=cola-rechazada` sin copiar el texto de GitHub.

Decisiones de Carlos (2026-12-09): entera, sin trocear; basta el mock HTTP, sin E2E con cola real (solo repos de organizacion o Enterprise la tienen).

Revision, ronda 1 (rust-wasm-reviewer, aprobada con correcciones; consulta y mutacion contrastadas con la documentacion de GitHub): MEN-2, cinco ramas sin test, corregido con `cola_ramas_de_lote_plan_y_fallos` (cinco mutantes muertos). MEN-1 aceptado sin corregir: en GitHub Enterprise Server la ruta GraphQL quedaria `/api/v3/graphql` en vez de `/api/graphql`; arreglarlo pide cambiar como compone la URL el cliente HTTP y no hay GHES con que probarlo.

Limites conocidos: si la cola mergea con squash, la rama no queda en `origin/<base>` y el `finish` siguiente daria `sin-pr`; GitLab (merge trains) queda fuera. Antes de la verificacion, la guarda de literales fallo por la palabra externo en un comentario (corregido).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T17:19:51Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T17:21:10Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T17:21:11Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T17:53:55Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T18:29:53Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 006db177
- code-quality-reviewer — 006db177
- 4D — 006db177: helper buscado (Endpoint::ReglasRama y ReglaApi de estado-puertas, es_aviso_de_plan, con.pedir/parsear/traducir/invalida, merge_fallido, la espera de terminar::integrar_pr y la rama sin PR de finish; no habia cliente GraphQL), usos buscados (merge_con lo usan merge-pr e integrar-en-lote: la cola solo sin lote; finish y release heredan por integrar_pr), criterios citados (C1 y C2 en los doc de tests), 3 tests mutados (7 mutantes, uno sobrevivia y se reforzo el test)
- rust-wasm-reviewer — 6c477d0b
- code-quality-reviewer — 6c477d0b
- 4D — 6c477d0b: la verificacion rapida fallo en i18n::guarda por la palabra externo en un comentario de github.rs; cambiado el comentario, sin tests nuevos, 0 tests mutados
- rust-wasm-reviewer — da9eb2fe
- 4D menores — da9eb2fe: usos buscados (las ramas de cola_activa, graphql y encolar en github.rs; la guarda de lote en merge_con), 1 test mutado (5 mutantes muertos)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T17:53:55Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 48 | 32677 | 7072464 | 16348 | 0 | 7121537 | - | - |
| 2026-12-09T18:06:32Z | revision | agente:a28cf64468c539039 | 42 | 114783 | 1842825 | 10869 | 6 | 1968519 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-12-09T18:06:35Z: ronda 1; commit revisado 9b12aa1d39989810397f7b2f63e789c6bf8ced58; commit verificado da9eb2fe4e5f12c582feb22bcde61e6708e89e0e; ficheros: crates/tc2/tests/plataforma.rs; corregidos: MEN-2; pendientes: ninguno

## Duracion

- Estimada: 90 min
- Real (de la rama abierta al cierre con merge, sin pausas): 69 min
- Paso de la hora: 69 min reales frente a 90 estimados
- Cierre (finish): 1380 s, de 2026-12-09T18:06:53Z a 2026-12-09T18:29:53Z
