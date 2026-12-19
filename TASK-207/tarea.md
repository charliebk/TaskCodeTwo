---
formato: 2
id: "TASK-207"
titulo: "el lote no integra con la verificacion en rojo"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "github", "seguridad"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-207-el-lote-no-integra-con-la-verificacion-e"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 876667
tokens_implementacion: 4665895
tokens_revision: 11052971
creado: "2026-12-16"
actualizado: "2026-12-16"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

tc2 lote integra una tarea cuyo check verificacion del sha revisado esta en failure si revision-ia dice verde (TASK-091b, segunda ejecucion: TASK-917 integrada con verificacion failure). La puerta de integracion del lote debe exigir verificacion en success y apartar la tarea con verificacion-en-rojo si no.

## Criterios de aceptacion
- [x] con revision-ia verde y el check verificacion del sha revisado en failure (o ausente), tc2 lote no integra la tarea y la aparta con motivo verificacion-en-rojo, y sus dependientes con depende-de-apartada; test con dobles en lote.rs y mutacion (quitar la comprobacion: rojo)
- [x] con verificacion en success el lote integra como hoy: los tests existentes de lote.rs siguen en verde

## Resultado

**Implementado** (821b4ff1):
- `Lote::integrar` (`lote/mod.rs`) lee el check `verificacion` del PR de la tarea antes de `integrar-en-lote`, con el origen de `puertas::origenes` (GitHub: Actions). En rojo para con `sin-verde`, que `paso::efecto` ya traducia a `Apartar("verificacion-en-rojo")` (arrastra dependientes con `depende-de-apartada`); en curso o sin publicar espera (`esperando accion=continuar motivo=verificacion-pendiente`, D1); sin origen fijo (GitLab, D2) o sin leer, para (`verificacion-sin-origen`, `verificacion-sin-leer`). Era lo que ya decia el ADR F1-16 (tabla de motivos); faltaba en el codigo.
- `revision::estado_de_check(p, pr, nombre, origen)`, extraido de `revision_ia` (que ahora lo llama): sin lector nuevo en la plataforma.
- Cuatro mensajes nuevos en `i18n/catalogo/lote.rs`; la skill `auto` dice que con `verificacion-pendiente` se espera antes de repetir.
- Tests: `una_verificacion_en_rojo_aparta_y_arrastra` y `una_verificacion_pendiente_no_integra` (`tests/lote.rs`, el doble `Ci` gana `verificacion` por tarea) y `estado_de_check_con_nombre_y_origen` (unitario).

**Mutaciones** (las tres en rojo): `"fallo" => {}` en `integrar`; `"ok" | "pendiente"` como ok; `REVISION_IA` fijo en `estado_de_check`.

**Evidencia**: `cargo xtask verificar --perfil rapida` en verde (fmt, clippy -D warnings, `cargo test --workspace`); `cargo test -p tc2 --test lote` 16 passed (694 s).

**Revision** (ronda 1: code-quality `cambios-solicitados`, rust `aprobada-con-correcciones`; ronda 2 acotada: las dos `aprobada`):
- H1 / MEN-2 (IMPORTANTE): los brazos `verificacion-sin-origen` y `verificacion-sin-leer` no tenian test. Corregido en 5b8c1749 con `sin_origen_o_sin_leer_la_verificacion_para_sin_integrar` (config GitLab; doble en `Sinred`): para sin integrar ni apartar. Dos mutaciones en rojo.
- MEN-1 (rust): la espera `verificacion-pendiente` es `etapa=integrar` y, al reescribir el progreso, contaba la tarea como integrada. Corregido en 26480450: `recien` solo con `resultado == Ok`; el test de la espera borra el progreso y exige `"actual":"TASK-001"`. Mutado: rojo.
- Aceptados (MENOR): H2, la espera no tiene tope si `verificacion` no se publica nunca (decision D1; el E2E de TASK-091b muestra que si se publica en PR contra `lote/*`); H3, el ADR F1-16 no lista los motivos nuevos (estan en el catalogo y la skill `auto`); H4 / MEN-3, con GitHub y sin `revisor_id` el mensaje habla de origen ausente aunque Actions no dependa del revisor (falla cerrado; `auto` para antes con `sin-revisor`); H5, en GitLab todo lote para en `verificacion-sin-origen` (decision D2).
- Suite final: `--test lote` 17 passed; clippy `-D warnings` limpio.

**Origen**: el lote real de TASK-091b integro TASK-917 con `revision-ia` verde y `verificacion` failure (`tareas/02-en-curso/TASK-091b/evidencia/lote-real-2-roja-integrada.log` en su rama). La 091b se relanza tras este cierre.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T00:10:24Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T00:14:08Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-16T00:14:41Z | start | automatico | persona | 0.22.0 |
| 2026-12-16T01:21:30Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T01:52:02Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T02:30:05Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T00:14:07Z | diseno | agente:aac61b89d12303086 | 34 | 72439 | 789189 | 15005 | 26 | 876667 | - | - |
| 2026-12-16T01:21:30Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 42 | 36222 | 4613043 | 16588 | 13 | 4665895 | - | - |
| 2026-12-16T01:51:46Z | revision | agente:a71568687357c4cee | 68 | 241652 | 3411327 | 14997 | 11 | 3668044 | 1 | rust-wasm-reviewer |
| 2026-12-16T01:51:46Z | revision | agente:a14f7a326dccb6bce | 32 | 102754 | 1350655 | 8469 | 1 | 1461910 | 1 | code-quality-reviewer |
| 2026-12-16T02:05:11Z | revision | agente:a154aa5b3e7ee7585 | 70 | 137052 | 3562923 | 19720 | 5 | 3719765 | 2 | code-quality-reviewer |
| 2026-12-16T02:05:11Z | revision | agente:af5e6224e6fab6295 | 48 | 107625 | 2082508 | 13071 | 4 | 2203252 | 2 | rust-wasm-reviewer |


## Autorrevision

- rust-wasm-reviewer — 821b4ff1
- 4D — 821b4ff1: helper buscado (`estado_puertas`, `revision_ia` generalizado en `estado_de_check`, `puertas::origenes`, `paso::efecto("sin-verde")`, `apartar_o_parar`; descartado copiar `verificacion_de_rama` de github.rs), usos buscados (`revision_ia` y sus tests; los motivos en el ADR F1-16 y la skill `auto`), criterios citados (C1 y C2), 3 tests mutados
- rust-wasm-reviewer — 26480450
- code-quality-reviewer — 26480450
- 4D ronda 1 — 26480450: usos buscados (brazos de `Lote::integrar` y `recien` en `con_progreso`; `que_progreso` sin cambio), 2 tests mutados (`sin_origen_o_sin_leer...` con dos mutaciones; `una_verificacion_pendiente_no_integra` sin la condicion de `recien`)

## Verificacion ligera

- 2026-12-16T02:05:22Z: ronda 2; commit revisado 26480450b91db04da429f60015b0f0e301cd9c61; commit verificado 352f9b2140448c97db5b33bd1e0629d07fe04998; ficheros: ninguno; corregidos: ninguno; pendientes: ninguno

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 135 min
- Paso de la hora: 135 min reales frente a 45 estimados
- Cierre (finish): 1479 s, de 2026-12-16T02:05:26Z a 2026-12-16T02:30:05Z
