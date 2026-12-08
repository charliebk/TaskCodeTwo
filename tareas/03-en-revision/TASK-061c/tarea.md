---
id: TASK-061c
titulo: "orden tc2 espejo (parte c de TASK-061)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-061-f8-4-espejo-opcional-en-issues-de-github
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2220779
tokens_implementacion: 8035577
tokens_revision: 18308606
creado: 2026-12-08
actualizado: 2026-12-08
dependencias: [TASK-061b]
---
## Objetivo

Parte c del troceo de TASK-061 (F8-4 Espejo opcional en issues de GitHub o GitLab), partes TASK-061a, TASK-061b, TASK-061c en la rama feature/task-061-f8-4-espejo-opcional-en-issues-de-github.

`espejo.rs`, `cuerpo_espejo` en `tablero.rs`, `tablero_en` y `Leido` a `pub(crate)`, despacho en `lib.rs::orden_tablero`, textos i18n. Depende solo de la parte a.

## Criterios de aceptacion
- [x] `tc2 espejo --json` con persona da `espejo ok issue=N commit=<12>` y un único `crear` con la marca y cada ID de `board --json`; repetir sin cambios da `sin-cambios` y tras un cambio de estado `actualizado=si` (tests `c1a_crea_el_issue_con_el_tablero`, `c1b_cambio_de_estado_actualiza_el_mismo`)
- [x] `tc2 espejo` no cambia la rama de estado (local ni `origin`) ni `tareas/`, y sobrescribe un issue editado en la plataforma sin llevar lo leído al estado (tests `c2a_no_escribe_en_la_rama_de_estado`, `c2b_edicion_en_la_plataforma_se_sobrescribe`)
- [x] `cuerpo_espejo` da los mismos bytes con y sin hora de sincronización e inactivas (test `cuerpo_espejo_no_depende_de_la_hora`); `cargo test` y `cargo clippy -- -D warnings` en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T14:58:35Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T15:10:55Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T15:10:56Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T15:53:29Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T16:59:48Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T15:07:54Z | diseno | agente:ae8c92ffb39021f8e | 64 | 106989 | 2090763 | 22963 | 42 | 2220779 | - | - |
| 2026-12-08T15:53:29Z | implementacion | sesion:f763db95-cdcd-4fb1-bf24-798fd92b9e5b | 86 | 176428 | 7828717 | 30346 | 15 | 8035577 | - | - |
| 2026-12-08T16:10:45Z | revision | agente:a67c857859c5d05ca | 92 | 137483 | 5325421 | 17509 | 9 | 5480505 | 1 | rust-wasm-reviewer |
| 2026-12-08T16:10:45Z | revision | agente:a5f64296ebd73e31b | 150 | 152495 | 7708313 | 28731 | 12 | 7889689 | 1 | code-quality-reviewer |
| 2026-12-08T17:06:29Z | revision | agente:a37aee05ec1c0d2af | 38 | 114331 | 1735703 | 17588 | 1 | 1867660 | 2 | rust-wasm-reviewer |
| 2026-12-08T17:06:29Z | revision | agente:a78720a391ae8b777 | 60 | 128965 | 2923591 | 18136 | 7 | 3070752 | 2 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 3aeb8f56
- code-quality-reviewer — 3aeb8f56
- 4D — 3aeb8f56: helper buscado (tablero_en, board_de, conectar_produccion, espejo_tablero, con_estado; persona_en/issue/issues_en movidos a tests/comun sin tercera copia), usos buscados (github_persona de plataforma_gitlab.rs reusa persona_en), criterios citados (C1a, C1b, C2a, C2b, C3, D1, D2), 8 tests mutados
- rust-wasm-reviewer — 3f5f54e4
- code-quality-reviewer — 3f5f54e4
- 4D ronda 2 — 3f5f54e4: usos buscados (frescura.aviso y anotar en espejo.rs; despacho espejo::NOMBRE en lib.rs), 5 tests mutados (escribir sin frescura, aceptar argumentos, no configurada como identidad, sin aviso en stderr, despacho a board: todos rojos)

## Verificacion ligera

- 2026-12-08T17:07:33Z: ronda 2; commit revisado 172cdb1f230e9410c8e5f9e2e45b2ff4d49645e9; commit verificado e2cfaeb729becc780bddead7e3912f843ab5270e; ficheros: crates/tc2/src/espejo.rs, crates/tc2/src/i18n/catalogo/tablero.rs, docs/adr/F1-13-adaptador-de-plataforma.md; corregidos: MEN-2; pendientes: ninguno
