---
formato: 2
id: "TASK-091a"
titulo: "ampliar lote.rs a 10 tareas (parte a de TASK-091)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 521892
tokens_implementacion: 6670068
tokens_revision: 4326863
creado: "2026-11-14"
actualizado: "2026-12-15"
dependencias: ["TASK-188", "TASK-087a", "TASK-087b", "TASK-087c", "TASK-087d", "TASK-087e", "TASK-196b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-091 (F9-4b Prueba nocturna de un lote de 10 tareas), partes TASK-091a, TASK-091b en la rama feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t.

`crates/tc2/tests/lote.rs` con dobles: 10 tareas con una en rojo, una con CRITICO y una dependiente; mutacion de la puerta forzada a verde; diario con motivo y dependientes; muerte tras merge y `--reanudar` sin repetir. 45 min, sin red ni gasto.

Objetivo de la tarea entera:

> Prueba nocturna: lote de 10 tareas reales desatendido en un repo de pruebas (RR-18)
>
> Tarea F9-4b del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F4-8, F9-4.
>
> Contexto (Carlos, 2026-11-14, RR-18, imprescindible): hoy se hace por instrucción al agente («arrancar consecutivamente TASK-xxx a TASK-yyy, sin trocear y aceptando las recomendaciones en todas las preguntas») en ToolsaWeb, OpenDockTrading y TaskCode, para listas de documentación o programación que no necesitan revisión humana hasta el final, o para dejar trabajo por la noche. Diseño propuesto (P13 del plan): rama `lote/<nombre>` desde develop; cada tarea pasa sus puertas automáticas y se integra en la rama del lote (la siguiente ve el código de la anterior); al final un único PR del lote contra develop que aprueba la persona. Solo carriles permitidos; una tarea en rojo o con un CRÍTICO/IMPORTANTE sin resolver se aparta con sus dependientes y el lote sigue; nunca se integra nada en rojo. Presupuesto de tiempo y tokens; `--reanudar` sin repetir; informe de la mañana (terminadas, apartadas y por qué, hallazgos sin corregir, tokens, tiempo). Lo ejecuta el CLI de forma determinista, no el agente. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5 bis.

## Criterios de aceptacion

- [x] lote.rs lleva un lote de 10 tareas con una en rojo, una con CRITICO y una dependiente: integra las demas, aparta esas tres con su motivo en el diario y nunca integra en rojo (mutacion de la puerta forzada a verde: rojo)
- [x] lote.rs mata el lote tras un merge y antes de `integrada`; `tc2 lote --reanudar` reconcilia sin repetir la integracion

## Resultado

**Implementado** (96ed6c56, solo `crates/tc2/tests/lote.rs`; `lote/` sin tocar, como pedia el plan):
- C1: `lote_de_diez_aparta_rojo_critico_y_dependiente`. 10 tareas; el doble de la CI da siempre rojo a TASK-003 (IMPORTANTE) y a TASK-006 (CRITICO), y TASK-007 depende de TASK-003. Asevera: integradas en orden 001, 002, 004, 005, 008, 009 y 010 (doble y trailers `Tarea:` del primer padre de `lote/noche`); un unico PR contra `develop`; en el diario `apartada` de 003 y 006 con `tope-con-bloqueantes` y de 007 con `depende-de-apartada`, y ninguna `integrada` de las tres. El doble gana `rojas` por tarea e `informe_con(.., critico)` (titulo `criticos=1`); el `informe` de tres parametros sobro y se borro en b5a69b42 (IMP-1 de la revision). **El CRITICO no ejerce un camino propio** (MEN-1 de la revision): el lote no distingue severidad, aparta por `tope-de-rondas` igual que con un IMPORTANTE; el caso prueba que una tarea con un CRITICO abierto se aparta, no un trato especifico, que hoy no existe.
- Mutacion de la puerta forzada a verde (`Dictamen::de_titulo`: `"rojo"` leido como `Verde`): el lote integra las 10 y el test sale rojo en el `assert_eq!` de integradas.
- C2: lo cubre el test existente `corte_tras_merge_se_reconcilia` (TASK-087): corta tras el merge de TASK-001 y antes de `integrada`, y el relanzamiento reconcilia (`integrada` con `motivo: reconciliada` y su sha) sin integrarla otra vez. Ojo con el texto del criterio: tras una muerte no hace falta `--reanudar`, basta relanzar `tc2 lote`; `--reanudar` es para las paradas y lo cubre `reanudar_sin_repetir`. Mutacion (no anotar las reconciliadas, `lote/mod.rs`): rojo.

**Evidencia**: `cargo test -p tc2 --test lote`: 14 passed, 0 failed (330,8 s; el nuevo, unos 210 s). `clippy -p tc2 --tests --locked -D warnings`: **la primera afirmacion de «limpio» era falsa** (el filtro de rtk escondio el `dead-code` de `informe`; IMP-1); tras b5a69b42, `rtk proxy cargo clippy ...` rc=0.
- C2, matiz (MEN-2 de la revision): el corte de `corte_tras_merge_se_reconcilia` es simulado (para en `integrar` y quita la `integrada` del diario), el mismo estado que una muerte real; la reconciliacion corre en toda llamada, asi que el criterio deberia decir «relanzar `tc2 lote`» y no «`--reanudar`».

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T13:36:53Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T21:45:03Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-15T21:45:04Z | start | automatico | persona | 0.22.0 |
| 2026-12-15T22:01:34Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T22:47:23Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T13:40:10Z | diseno | agente:affaea9b33fd812e3,a472cc6ba0a03475d,a4be94cea5b3d515b,af9859f76632c1a58 | 34 | 143871 | 361698 | 16289 | 26 | 521892 | - | - |
| 2026-12-15T22:01:34Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 42 | 28167 | 6630704 | 11155 | 13 | 6670068 | - | - |
| 2026-12-15T22:19:21Z | revision | agente:ae448862638d2dd9c | 82 | 122631 | 4189068 | 15082 | 7 | 4326863 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 96ed6c56
- 4D — 96ed6c56: helper buscado (`repo`, `bucle`, `pedido`, `trailers`, `f.publicado` y el patron del diario de `rojo_aparta_con_dependientes_y_sigue`; `informe` delega en `informe_con`), usos buscados (`informe(` y `rojo` del doble: los otros tests siguen igual, 14/14), criterios citados (C1 y C2), 2 tests mutados (rojo leido como verde en `de_titulo`; reconciliadas sin anotar en `lote/mod.rs`: rojo los dos)
- 4D ronda 1 — b5a69b42: usos buscados (`informe(` sin llamadores; `informe_con` unico), 0 tests nuevos (clippy -D warnings rc=0 con rtk proxy)

## Verificacion ligera

- 2026-12-15T22:19:26Z: ronda 1; commit revisado 41a2d137fdd1eece62853f519daa6d4437955854; commit verificado 3a16b896216ca930220e9f3ad1d01cadeae994dc; ficheros: crates/tc2/tests/lote.rs; corregidos: ninguno; pendientes: ninguno

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 62 min
- Paso de la hora: 62 min reales frente a 45 estimados
- Cierre (finish): 1672 s, de 2026-12-15T22:19:31Z a 2026-12-15T22:47:23Z
