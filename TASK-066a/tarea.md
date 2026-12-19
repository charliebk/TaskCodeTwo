---
formato: 2
id: "TASK-066a"
titulo: "helpers comunes (parte a de TASK-066)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2474015
tokens_implementacion: 3198124
tokens_revision: 11837836
creado: "2026-11-14"
actualizado: "2026-12-12"
dependencias: ["TASK-033", "TASK-054a", "TASK-054b", "TASK-055a", "TASK-055b", "TASK-055c", "TASK-056a", "TASK-056b", "TASK-056c", "TASK-057a", "TASK-057b", "TASK-076", "TASK-077", "TASK-081", "TASK-082"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-066 (F9-4 Suite E2E del flujo con dos personas a la vez), partes TASK-066a, TASK-066b, TASK-066c, TASK-066d en la rama feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona.

Extrae `comun::a_la_vez` (barrera de N hilos) y `Fixture::equipo` (un clon identificado por persona), migrando los sitios que hoy los repiten. Antes, grep de todos los `Barrier::new` de `crates/tc2/tests/` y nota de cuales se migran o se excluyen y por que.

Objetivo de la tarea entera:

> Suite E2E del flujo con **tres** personas a la vez: altas simultáneas, toma de la misma tarea, tareas que tocan los mismos ficheros, una tarea abandonada y reasignada (RR-12)
>
> Tarea F9-4 del plan (docs/plan/PLAN-TASKCODE-2.md), ampliada el 2026-11-14 de dos a tres personas. Dependencias en el plan: F7-*, F3-6, F2-4b, F2-13, F3-10, F3-11.
>
> Contexto (Carlos, 2026-11-14, RR-12 reforzado): el trabajo con varias personas debe estar garantizado: todos saben qué tarea tiene cada uno y no se pueden pisar ni los nombres ni las tareas. Además de lo ya previsto (IDs por push atómico, toma atómica en start, roadmap con quién lleva cada tarea, status), se cierran los huecos: nombres de rama y títulos únicos, identidad real de la plataforma (no texto libre), liberar y reasignar tareas abandonadas, aviso de solape de ficheros entre tareas en curso y estado siempre fresco con hora de sincronización. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5 ter.

## Criterios de aceptacion

- [x] `comun::a_la_vez` existe y `alta.rs`, `importar.rs` y `toma.rs` lo usan en vez de su propio `Barrier::new` (grep en `crates/tc2/tests/` sin copias sueltas salvo las excluidas con motivo)
- [x] `Fixture::equipo` devuelve el clon de ana mas un clon identificado por cada persona pedida (la parte b lo llama con beto y carla) y lo usan `toma.rs` C1 y `solape.rs::escena` (criterio reformulado por MEN-1 de la ronda 1)
- [x] `cargo test -p tc2 --test alta --test importar --test toma --test solape` en verde sin cambiar ninguna asercion

## Autorrevision
- rust-wasm-reviewer — 4b3ec0d3
- 4D — 4b3ec0d3: helper buscado (no habia barrera comun ni «clon + identidad» en `comun`); usos buscados con grep de `Barrier::new` (4 sitios: `alta.rs` x2, `importar.rs`, `toma.rs`; todos migrados a `comun::a_la_vez`, ninguno excluido; `estado_concurrencia.rs` usa barrera de fichero entre procesos y no entra) y de `clon_github` seguido de `identificar` (10 sitios en `ciclo.rs` x4, `estimacion.rs`, `liberar.rs` x4 via `clon_de_beto`, `solape.rs`, `toma.rs`; todos migrados a `Fixture::clon_de`/`Fixture::equipo`); criterios citados: los tres de la parte a; 2 mutaciones (quitar la identidad en `clon_de` y perder un resultado en `a_la_vez`) ponen rojo `toma::c1_dos_clones_a_la_vez_solo_uno_la_toma`.
- Desviacion acotada del plan: `Fixture::equipo` es generico en el numero de personas (`[(id, login); N]`) en vez de fijar ana, beto y carla, porque `toma.rs` C1 y `solape.rs::escena` usan dos personas (luis en solape); la parte b lo llama con beto y carla.
- `cargo test -p tc2 --test alta --test importar --test toma --test solape --test ciclo --test estimacion --test liberar`: 104 tests en verde, sin cambiar ninguna asercion; `cargo clippy -p tc2 --tests -- -D warnings` limpio.

## Resultado
- Implementado (4b3ec0d3): `comun::a_la_vez` (hilos con ambito soltados por una barrera, resultados en orden), `Fixture::clon_de` (clon con `origin` en GitHub e identidad) y `Fixture::equipo` (preparar + un clon identificado por persona, generico en N). Migrados los 4 sitios con `Barrier::new` (`alta.rs` x2, `importar.rs`, `toma.rs`) y los 10 de «clon + identidad» (`ciclo.rs` x4, `estimacion.rs`, `liberar.rs` x4 con la retirada de `clon_de_beto`, `solape.rs`, `toma.rs`). Sin cambios en `src/` ni en ninguna asercion.
- Evidencia: `cargo test -p tc2 --test alta --test importar --test toma --test solape --test ciclo --test estimacion --test liberar` 104 en verde (implementador y revisor); clippy `-D warnings` limpio; mutaciones en `clon_de` y `a_la_vez` ponen rojo `toma::c1_dos_clones_a_la_vez_solo_uno_la_toma`.
- Revision ronda 1 (rust-wasm-reviewer): aprobada con correcciones, 0 CRITICO, 0 IMPORTANTE, 2 MENOR. MEN-1 (el criterio decia «tres clones» y `equipo` es generico) corregido reformulando el criterio. MEN-2 (quitar la barrera de `a_la_vez` no pone rojo ningun test) aceptado: perdida de red heredada; TASK-066b exige evidencia de carrera (reintento o rechazo de CAS observado) y la cubre.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T19:54:59Z | plan | automatico | persona | 0.22.0 |
| 2026-12-12T20:03:43Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-12T20:03:49Z | start | automatico | persona | 0.22.0 |
| 2026-12-12T20:19:22Z | review | automatico | persona | 0.22.0 |
| 2026-12-12T20:59:42Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-12T20:02:53Z | diseno | agente:a056ae1ca49c5d1e5,a9eff784a695a6837,a197cba61ed291841,ae1fd07872df98fc7,a41dfb59ebcfa5e7a | 114 | 281925 | 2148959 | 43017 | 85 | 2474015 | - | - |
| 2026-12-12T20:19:22Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 42 | 38099 | 3144178 | 15805 | 6 | 3198124 | - | - |
| 2026-12-12T20:35:31Z | revision | agente:ae06f45838dedc963 | 196 | 162318 | 11653593 | 21729 | 10 | 11837836 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-12-12T20:35:59Z: ronda 1; commit revisado 604259b2fd8b88ba0f7740259ed15fbee5152d8d; commit verificado 2588d0706c9a2fcbc2efd5d5a6e9c040cd6c3aa4; ficheros: ninguno; corregidos: ninguno; pendientes: ninguno

## Duracion

- Estimada: 35 min
- Real (de la rama abierta al cierre con merge, sin pausas): 56 min
- Cierre (finish): 1405 s, de 2026-12-12T20:36:17Z a 2026-12-12T20:59:42Z
