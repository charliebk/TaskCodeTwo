---
formato: 2
id: "TASK-236"
titulo: "check carril parte b: paso calcular, concurrency y E2E antes de la 205 (troceo de TASK-180b)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: "media"
carril: "riesgo-alto"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-236-check-carril-parte-b-paso-calcular"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:puerta"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:puerta"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:puerta", "puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-24T10:33:37Z"
  nivel: "repo"
  n: 268
  por_fase: {implementacion: [45, 70], rondas: [0, 41], cierre: [37, 64]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: 23312260
tokens_revision: 2809550
tokens_operaciones_git: 112
creado: "2026-12-20"
actualizado: "2026-12-24"
dependencias: ["TASK-235"]
---
## Objetivo

Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte b: paso nuevo en calcular con contents: read, concurrency por head-sha y limite del verde viejo en docs/ci/carril.md; E2E con la politica 33943 intacta.

## Criterios de aceptacion

- [ ] carril.yml calcula la puerta con contents: read y concurrency por head-sha, documentado en docs/ci/carril.md
- [ ] E2E: con la politica 33943 intacta, el check carril da rojo sin plan aprobado y verde con el

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado en 9a2c19f2 (PR 36), en dos fases: a) workflow, tests y guia; b) E2E. No se trocea: tc2 no tiene `trocear` y los criterios no se pueden editar (decision del orquestador en el plan).

Fase a:

- `.github/workflows/carril.yml`: `calcular` tiene tres pasos.
  - «Puertas sin firma»: `tc2 carril --base/--rama` con `|| codigo=$?`, ficheros en `$RUNNER_TEMP/carril` y el SHA validado con `grep -Eqx '[0-9a-f]{40}'`.
  - «Firma del approve»: lee `commits/<S>` con `GH_TOKEN` (sin tc2) y los junta con `jq -s` en `firmas.json`.
  - «Carril efectivo»: segunda pasada con `--firma`.
- Verde solo con `codigo=0`, `resultado=ok`, `puertas=="ok"` y la tarea. Un rojo por puerta sale con el titulo `carril: puertas (<motivos>)`.
- `concurrency` en la raiz: grupo `carril-${{ github.repository }}-${{ inputs.head-sha }}` y `cancel-in-progress: false`.
- `docs/ci/carril.md`: seccion «Puertas» y Limites. El verde viejo se refresca con `git commit --allow-empty` o relanzando `verificacion`, nunca con «Re-run» de `carril`, que corre el reutilizable fijado antes.
- Adenda en F1-8: «Respuesta de TASK-236».
- Tests:
  - arnes `Corrida` de tres pasos y test `el_carril_se_encola_por_head_y_el_token_no_llega_a_tc2` en `xtask/src/workflows.rs`;
  - `la_doc_del_carril_explica_las_puertas_y_el_verde_viejo` en `crates/tc2/tests/carril.rs`.

Evidencia de la fase a:

- 24 mutaciones, todas matadas.
- xtask: 68 tests en verde. `--test carril`: 21 en verde. clippy y fmt limpios.
- `tc2 verificar --perfil rapida` en verde (2862 s), con la confianza de `verificacion.comando` dada por Carlos en el worktree.
- La App del agente no tiene permiso `workflows` (ADR F1-10 D7a): la rama la subio Carlos.

Fase b, E2E en charliebk/taskcodetwo-e2e-github (2026-12-24):

- E0: Carlos subio el llamador con `carril.yml@9a2c19f2cdecf9e9cafe2127ab1ef5c69d3bb378` a develop (930a280) y a main (36aa424).
- E1, rojo. Tarea de prueba TASK-923 (feature) sin approve y PR 56, que solo toca `e2e/carril-236.md`.
  - Run de carril 51603668125 (`workflow_run`, `referenced_workflows` = 9a2c19f2).
  - Check-run 159499035263 (app 15368): `failure`, «carril: puertas (falta:sin-aprobacion)».
  - Log: `motivo=puerta`. El job `calcular` solo tiene `Contents: read` y `Actions: read`.
- E2, verde en el mismo PR. Carlos aprobo la TASK-923; el approve es d7ce42ec en la rama de estado, con `verification.verified=true`, `reason=valid` y committer `charliebk`, tipo `User`. Despues se subio un commit vacio (d32605b8).
  - Run 51611382337 (9a2c19f2), check-run 159524900465: `success`, «carril: funcionalidad».
  - En el log, la primera pasada da `puertas=[falta:firma-sin-leer]` con `aprobaciones=[d7ce42ec...]` y la segunda, con `--firma`, `puertas=ok`.
- E3, concurrency. Se relanzo `verificacion` (51611280970, intento 2), que creo el run B de carril (51613200991). Con B en curso, se relanzo A (51611382337, intento 2).
  - A estuvo en `pending` mientras corria B. Los `calcular` fueron en serie: el de B de 15:18:53 a 15:19:45 y el de A de 15:20:01 a 15:20:55. Ninguno se cancelo.
  - El ultimo check-run del head (159531766714) es del run que empezo el ultimo.
  - Hay ademas un check-run `carril` identico (159530315458, 15:18:29) cuyo origen no se identifico: es de antes de que arrancara B.
- Los ajustes de Actions (`enabled:true`, `allowed_actions:all`, `sha_pinning_required:false`) y los rulesets (`[]`) quedaron igual antes y despues.
- Limpieza: PR 56 cerrado sin integrar y TASK-923 descartada. La rama de prueba se queda en el E2E, porque borrar en GitHub necesita confirmacion expresa de Carlos. El llamador nuevo se queda.

Divergencias con el plan:

- Criterio 2: la politica 33943 ya no existe (la borro TASK-255 con permiso de Carlos). Se cumplio en la forma reformulada en el plan: «sin cambiar los ajustes de Actions ni los rulesets del E2E, el check carril da rojo sin plan aprobado y verde con el».
- El E2E fijo el commit de la rama 9a2c19f2, ya publicado y sin `amend` ni `force`, en vez del merge commit (no se trocea, ver arriba).
- La rama y el PR de prueba los subio el agente con la sesion `gh` de Carlos, no con la App. No tocan `.github/`.

Revision independiente (opus, taskcodetwo:code-quality-reviewer), ronda 1: verde, 0 CRITICO, 0 IMPORTANTE, 2 MENOR, aceptados sin corregir:

- M1: el test de forma solo mira el nombre `GH_TOKEN`/`TOKEN`; `TC2_TOKEN_AGENTE: ${{ github.token }}` pasaria.
- M2: ningun test fija el `-x` de la validacion del SHA.

Seguimientos:

- La release develop -> main queda en rojo `sin-tarea` hasta la TASK-237.
- Tareas troceadas que comparten rama.
- `approve-hito` del panel, firmado.
- M1 y M2.
- El origen del check-run extra de E3.

## Retomada

- commit: 5fd337f9b90acb7764165ead5dbc44fd7be7728a
- nota: Aparcada: el plan toca .github/workflows/carril.yml (carril minimo riesgo-alto, declarado fix); hay que replanificar con --carril riesgo-alto (tc2 replanificar de la TASK-234, no en el binario instalado 071dcbdc) y el E2E necesita el approve firmado y el token gh de Carlos.

## Autorrevision

- 4D — 9a2c19f2: helper buscado (arnes de el_check_carril_falla_cerrado, commit_api, patron de Ronda anterior de revision-ia.yml), usos buscados (regex rama-tarea de TASK-238, lint_carril, lint F1-8), criterios citados (C1 del plan ronda 2, modos 1-7 de riesgos), 24 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 123 | 78 | 0.63 | 0.37 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 37 | 45 | 8 | 0.18 | 0.82 |
| total | 98 | 168 | 70 | 0.42 | 0.58 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:37Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T03:45:15Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T08:00:57Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T08:01:28Z | pausa | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T02:47:37Z | replanificar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T02:47:52Z | reanudar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T02:48:01Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T03:02:25Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T10:32:54Z | replanificar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T10:33:20Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-24T10:33:37Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T11:49:56Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T15:23:39Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-24T15:23:39Z | implementacion | agente:aa716c2b780c7182b | 68 | 152389 | 3584737 | 23604 | - | 3760798 | - | - |
| 2026-12-24T15:23:39Z | implementacion | agente:a7f6984976876b8b7 | 60 | 157628 | 3275357 | 31698 | - | 3464743 | - | - |
| 2026-12-24T15:23:39Z | implementacion | agente:ada037ad6a420138f | 46 | 159972 | 2396494 | 34096 | - | 2590608 | - | - |
| 2026-12-24T15:23:39Z | implementacion | agente:a0c4907f44af68486 | 76 | 155457 | 4263225 | 24594 | - | 4443352 | - | - |
| 2026-12-24T15:23:39Z | implementacion | agente:a1c550e5a6bc99eeb | 26 | 135470 | 1358492 | 31607 | - | 1525595 | - | - |
| 2026-12-24T15:23:39Z | implementacion | agente:ae106eee31b441999 | 102 | 193392 | 7280450 | 53220 | - | 7527164 | - | - |
| 2026-12-24T15:23:39Z | revision | agente:af1fdec14e9a85276 | 42 | 156124 | 2629957 | 23427 | - | 2809550 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a0c4907f44af68486 | claude-opus-5-5 |
| agente:a1c550e5a6bc99eeb | claude-opus-5-5 |
| agente:a7f6984976876b8b7 | claude-opus-5-5 |
| agente:aa716c2b780c7182b | claude-opus-5-5 |
| agente:ada037ad6a420138f | claude-opus-5-5 |
| agente:ae106eee31b441999 | claude-opus-5-5 |
| agente:af1fdec14e9a85276 | claude-opus-5-5 |
