---
id: TASK-054b
titulo: "orden finish (parte b de TASK-054)"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-054-f7-1-finish-merge-en-develop-por-la-cola
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1466719
tokens_implementacion: 13911701
tokens_revision: 1972383
creado: 2026-12-01
actualizado: 2026-12-02
dependencias: [TASK-054a]
---
## Objetivo

Parte b del troceo de TASK-054 (F7-1 finish: merge en develop por la cola cuando pasan las puertas), partes TASK-054a, TASK-054b en la rama feature/task-054-f7-1-finish-merge-en-develop-por-la-cola.

`terminar/mod.rs`, brazo en `lib.rs`, extraccion de la guarda de `review`, `con_worktree` en `pub(crate)`, convergencia al repetir. Tests T1, T2, T4 y T5. Depende de la parte a.


**Suposiciones no verificadas:** que GitHub rechaza el merge REST cuando `develop` exige cola; como usa `gitlab::estado_puertas` (`gitlab.rs:681+`) `modelo.checks`; que la guarda de `review` se extrae sin cambiar su salida (lo confirman `tests/revision.rs`); si la documentacion del plugin lista las ordenes de `tc2` y hay que anadir `finish`.

## Criterios de aceptacion
- [ ] Con `estado-puertas` en `rechazada` (check en rojo) `tc2 finish TASK-NNN` sale `rechazada`, no llama a `merge-pr` y la tarea sigue `en-revision` (test T1)
- [ ] Con `estado-puertas` en `esperando` (falta aprobacion u otro check) `tc2 finish` sale `esperando`, sin `merge-pr` ni escritura (test T2)
- [ ] En verde, `merge-pr` recibe el `sha` evaluado; la tarea queda `terminada` con `ROADMAP.md` en el mismo commit, el worktree quitado, la rama conservada en `origin` y `develop` al dia (test T4 en `crates/tc2/tests/terminar.rs`)
- [ ] Repetir `tc2 finish` tras un merge ya hecho converge a `sin-cambios` sin volver a mergear (test T5)
- [ ] `cargo xtask verificar` (perfil rapida) en verde

## Autorrevision

- rust-wasm-reviewer — c584b799
- 4D — c584b799: helper buscado (git::traer, es_ancestro, actualizar_principal; estado::leer, tarea_de, con_dueno, como_orden; roadmap::transaccion_con_roadmap; ciclo::con_worktree y Terminar; config::de_base; puertas::modelo_de_base; revision::Entorno; con_plataforma y de_una_tarea; dobles Doble y Parcial, Fixture); usos buscados (guarda rama/base de review extraida a revision::rama_y_base y usada por review y finish; CONFIG_REVISOR movido a tests/comun y usado por revision.rs y terminar.rs; sin metodos nuevos en Plataforma ni Entorno propio); criterios citados (CA1 rechazada, CA2 esperando, CA3 verde, CA4 convergencia, MEN-1 de 054a); 13 tests mutados, los 13 en rojo
- Divergencias con el plan: rama_y_base recibe el texto del carril (&'static Texto) y un con_lote en vez de un Mensaje; dentro_de sigue privado (finish no lo usa); T1b dentro de T1 y T5 detras de T4 para no montar mas repos reales; T5 con una plataforma que hace panic en cualquier llamada (con prs_abiertos vacio la mutacion del atajo sobrevivia por es_ancestro); la tarea ya terminada pasa por la transaccion, que contesta sin-cambios sin escribir.

- rust-wasm-reviewer — 984a65f7
- 4D ronda 2 — 984a65f7: helper buscado (Apuntes, Nada, en_revision, CONFIG_REVISOR, subir_a_develop de tests/comun y del propio fichero); usos buscados (sin codigo de produccion nuevo); criterios citados (IMP-1 y MEN-1 de la ronda 1); 3 tests mutados (es_ancestro siempre verdadero, motivo sin-pr, motivo puertas-sin-origen), los 3 en rojo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T00:31:31Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T00:37:33Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T00:37:34Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T01:23:03Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T01:36:31Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T00:37:24Z | diseno | agente:af5fa65dba740be2e | 52 | 76152 | 1372778 | 17737 | 35 | 1466719 | - | - |
| 2026-12-02T01:23:03Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 20 | 23779 | 2671723 | 5477 | 1 | 2700999 | - | - |
| 2026-12-02T01:23:03Z | implementacion | agente:a8585fd3aab042a99 | 172 | 196639 | 10968990 | 44901 | 5 | 11210702 | - | - |
| 2026-12-02T01:33:06Z | revision | agente:a9bc0d50f62ae5cb0 | 32 | 139590 | 1815999 | 16762 | 4 | 1972383 | 1 | rust-wasm-reviewer |
