---
formato: 2
id: "TASK-209b"
titulo: "auto sin parada (parte b de TASK-209)"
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
tokens_diseno: 2025135
tokens_implementacion: 24650296
tokens_revision: 5366349
creado: "2026-12-16"
actualizado: "2026-12-17"
dependencias: ["TASK-209a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

`auto::tras_review` delega la revision local en `Local` (variante nueva de `Delegado`, `auto/fase.rs:13`) y trata el informe local como `ok`/`fallo`; skill `auto` al dia.

## Criterios de aceptacion
- [x] `tc2 auto` no se para con `sin-revisor` en `Local`; `sin_revisor_para` renombrado, invariante intacto

## Resultado

Implementado en f6e2d2b6 (feat) y 124f4567 (test); `cargo xtask verificar --perfil rapida` en verde (1442 tests).

- `revision/guardar.rs::informe_del_commit(estado, id, sha)`: lee solo `revision-ia-<sha12>.json` del head y exige el sha entero; comparte `ruta()` y el nuevo `de_json()` con `informes_de_ultima_ronda`.
- `tc2 review TASK-NNN` en modo local sin `--informe` lee el informe del head y anade `hallazgos=`, `informe=`, `ronda=`, `nuevos=`, `cerrados=` y `sha=` a la linea; no escribe nada. `Guardado::de` es el unico constructor.
- `Delegado::Local` (`delegar=local`, fase Review) con `modelo=` y `revisoras=` copiados de la linea de `review`; `tras_review` delega `("local", None)` y trata `local` como `ok`/`fallo`; `("sin-revisor", _)` sigue parando en CI. `sin_revisor_para` renombrado a `sin_revisor_para_en_ci`, aserción intacta.
- `revision::modo_de(&Config)` extraido; `tc2 lote` sin PR final abierto rechaza `modo_revision: local` (`rechazada etapa=parar motivo=lote-sin-modo-local`), texto `SIN_MODO_LOCAL` es/en.
- Skill `auto`: vineta `delegar=local` (revisor distinto por cada skill de `revisoras`, `hallazgos validar`, `hallazgos veredicto`, `review --informe`, nunca merges) y vineta del rechazo del lote.
- 7 tests con mutacion vista en rojo (lector por sha, tabla `tras_review`, `paso_por_estado`, skill, E2E de `auto` en local, `review` local en revision.rs, lote).

Desviaciones del plan: `delegar=local` no lleva `agente=` (auto lee la tarea antes de que `review` anote la seleccion); `docs/referencia` sin cambios (no enumera valores de `delegar=`); el lote se rechaza con `etapa=parar`; `veredicto_local` pasa a `tests/comun`; el commit nuevo tras `review --informe` se cubre dentro del E2E y de revision.rs.

Pendiente fuera de alcance: el lector no filtra por `origen` (209c); `metricas/fila.rs` conserva su propio parseo de `InformeTarea`.

Revision ronda 1, aprobada por las dos revisoras, sin CRITICO ni IMPORTANTE. MENORES aceptados sin corregir (ciclo corto): extraccion de la vineta repetida en dos tests de la skill (aviso 4D del 88 %, helper cuando haya un tercero); el test de la vineta local no fija `tc2 hallazgos validar` ni «por cada skill de `revisoras`»; la vineta `delegar=local` no dice que hacer si falla `validar` o `review --informe`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T01:25:25Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T04:14:23Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T04:14:24Z | start | automatico | persona | 0.22.0 |
| 2026-12-17T05:29:34Z | review | automatico | persona | 0.22.0 |
| 2026-12-17T06:41:32Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T01:31:23Z | diseno | agente:a2109604ec6935fee,ad9a61785af7908b6,a92e25a6e2affdb96,a376d0407334ec45a | 100 | 222580 | 1766870 | 35585 | 71 | 2025135 | - | - |
| 2026-12-17T05:29:34Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 32 | 93718 | 1962326 | 4766 | 1 | 2060842 | - | - |
| 2026-12-17T05:29:34Z | implementacion | agente:ab2c85ad089ff04ab | 230 | 765536 | 21761061 | 62627 | 47 | 22589454 | - | - |
| 2026-12-17T06:06:54Z | revision | agente:a0c8307f46208fbab | 52 | 121802 | 2686937 | 10799 | 6 | 2819590 | 1 | rust-wasm-reviewer |
| 2026-12-17T06:06:54Z | revision | agente:ae84304df4f035c3d | 50 | 111906 | 2423808 | 10995 | 11 | 2546759 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 124f4567
- code-quality-reviewer — 124f4567
- 4D — 124f4567: helper buscado (lectores de revision-ia-*: informes_de_ultima_ronda, metricas/fila.rs, ciclo/operacion.rs; se reutiliza ruta() y se comparte de_json()), usos buscados (sin_revisor_para, modo, Delegado), criterios citados, 7 tests mutados

## Duracion

- Estimada: 125 min
- Real (de la rama abierta al cierre con merge, sin pausas): 147 min
- Paso de la hora: 147 min reales frente a 125 estimados
- Cierre (finish): 2070 s, de 2026-12-17T06:07:02Z a 2026-12-17T06:41:32Z
