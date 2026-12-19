---
formato: 2
id: "TASK-061c"
titulo: "orden tc2 espejo (parte c de TASK-061)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-061-f8-4-espejo-opcional-en-issues-de-github"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2220779
tokens_implementacion: 8035577
tokens_revision: 18308606
creado: "2026-12-08"
actualizado: "2026-12-08"
dependencias: ["TASK-061b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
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
| 2026-12-08T17:32:19Z | finish | automatico | persona | 0.22.0 |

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
- 4D menores — e2cfaeb7: usos buscados (ESPEJO_SIN_FRESCURA solo en espejo.rs; el test lo busca por "no escribe sin traer", que se conserva), 0 tests nuevos (solo texto y documentacion)

## Verificacion ligera

- 2026-12-08T17:07:33Z: ronda 2; commit revisado 172cdb1f230e9410c8e5f9e2e45b2ff4d49645e9; commit verificado e2cfaeb729becc780bddead7e3912f843ab5270e; ficheros: crates/tc2/src/espejo.rs, crates/tc2/src/i18n/catalogo/tablero.rs, docs/adr/F1-13-adaptador-de-plataforma.md; corregidos: MEN-2; pendientes: ninguno

## Resultado

Implementado (3aeb8f56, 3f5f54e4, e2cfaeb7):
- `tc2 espejo [--json]` (modulo `espejo.rs`): lee el estado como `board` (trae antes la rama de estado), exige el token de la persona (con el de agente, `rechazada motivo=identidad` sin llamar), lee los PR (si falla, no escribe) y escribe con `Plataforma::espejo_tablero`. Linea `espejo <resultado> issue=N [actualizado=si] [duplicados=M] commit=<12>`.
- `tablero::cuerpo_espejo`: marca, linea de fuente y texto de `board` en un bloque (valla mas larga que cualquier racha de comillas), sin hora ni inactivas, en el idioma de quien lo lanza (D1); titulo tambien del catalogo.
- Despacho en `lib.rs::orden_tablero` (match de tres ramas); `espejo` sale en la ayuda por `USO_ESPEJO`. `tablero_en` y `Leido` a `pub(crate)`.
- Helpers de test `persona_en`, `issue` e `issues_en` movidos a `tests/comun/adaptadores.rs` (los usan `plataforma.rs`, `plataforma_gitlab.rs` y `tablero.rs`).
- Tests: `c1a_crea_el_issue_con_el_tablero`, `c1b_cambio_de_estado_actualiza_el_mismo`, `c2a_no_escribe_en_la_rama_de_estado` (con agente y sin PR legibles), `c2b_edicion_en_la_plataforma_se_sobrescribe` (en ingles), `espejo_se_niega_sin_escribir` y el unitario `cuerpo_espejo_no_depende_de_la_hora`; 13 mutantes propios en rojo; verificacion completa en verde (3aeb8f56 y 3f5f54e4).

Revision:
- Ronda 1: code-quality aprobada con correcciones (3 MENORES: ramas sin test, aviso de frescura perdido al fallar, despacho sin cobertura); rust-wasm, un IMPORTANTE: sin red, `espejo` publicaba el tablero viejo del clon con codigo 0 y podia pisar uno mas nuevo (reproducido con `origin` inexistente), y un MENOR (dos mutantes vivos). Veredicto cambios-solicitados.
- Correccion (decision de la persona): sin frescura, `espejo rechazada motivo=sin-frescura remoto=... sincronizado=...` sin hablar con la plataforma y con el aviso en stderr; test `espejo_se_niega_sin_escribir` (tambien argumentos por el binario y plataforma sin configurar). Todos corregidos.
- Ronda 2 (verificacion acotada): code-quality aprobada; rust-wasm aprobada con un MENOR nuevo: el mensaje presuponia que origin no respondia, y tambien rechaza si origin ya no tiene la rama. Corregido en el texto y la adenda (e2cfaeb7).
- Sin MENORES pendientes. El brazo explicito `tablero::BOARD` en `orden_tablero` (sugerencia opcional) no se hizo: el despacho lo cubre el test por el binario.

## Duracion

- Estimada: 65 min
- Real (de la rama abierta al cierre con merge, sin pausas): 141 min
- Paso de la hora: 141 min reales frente a 65 estimados
- Cierre (finish): 1468 s, de 2026-12-08T17:07:51Z a 2026-12-08T17:32:19Z
