---
id: TASK-173
titulo: "tc2 finish encola en la merge queue"
tipo: feature
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-173-tc2-finish-encola-en-la-merge-queue
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 7121537
tokens_revision: 1968519
creado: 2026-12-02
actualizado: 2026-12-09
dependencias: []
---
## Objetivo

Carlos eligio merge-pr por la API en TASK-054; encolar en la merge queue de GitHub queda como opcion aparte.

## Criterios de aceptacion
- [ ] con la merge queue activa en la rama base, tc2 finish encola el PR en vez de mergearlo por la API
- [ ] sin merge queue, tc2 finish sigue mergeando por la API como hoy

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T17:19:51Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T17:21:10Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T17:21:11Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T17:53:55Z | review | automatico | persona | 0.22.0 |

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
