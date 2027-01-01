---
formato: 2
id: "TASK-237"
titulo: "check carril parte c: hotfix con revision-ia y D6a, tras TASK-205 (troceo de TASK-180b)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: "alta"
carril: "riesgo-alto"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-237-check-carril-parte-c-hotfix-con-revision"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:workflow", "puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-24T15:45:41Z"
  nivel: "carril"
  n: 5
  por_fase: {implementacion: [65, 123], rondas: [0, 0], cierre: [32, 45]}
  total: [73, 168]
  agente: null
tokens_diseno: 26385747
tokens_implementacion: 41426592
tokens_revision: 6766016
creado: "2026-12-20"
actualizado: "2026-12-24"
dependencias: ["TASK-236", "TASK-255"]
---
## Objetivo

Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte c: carril por workflow_run de revision-ia, filtro app.id, relectura antes de publicar, D6a con pull-requests: read; el lint de lista blanca F1-8 se abre solo en el perfil carril (decision de Carlos); via de escape para un hotfix bloqueado sin tocar ajustes de GitHub.

## Criterios de aceptacion

- [ ] el check carril sale en rojo en un hotfix sin revision-ia verde (test y E2E)
- [ ] el lint F1-8 acepta pull-requests: read y workflow_run solo en el perfil carril (test)
- [ ] docs/ci/carril.md describe la via de escape de un hotfix bloqueado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado en tres commits (PR 37):
- 2192e470: tc2;
- 2fbedc76: lint, carril.yml, guia y adenda;
- 60e397f6: correccion de la ronda 1.

No se trocea: tc2 no tiene `trocear`. Se hizo en fases internas segun el plan.

Fase 1, tc2 (`crates/tc2/src/seleccion/carril.rs`):
- Las faltas fijas `revision-ia-sin-imponer` y `d6a-sin-imponer` pasan a ser puertas reales, con los flags `--revision`, `--reviews` y `--head` y las claves `pide`, `revision` y `revisor`.
- La puerta de `revision-ia` (solo en hotfix a main) reutiliza `revision_de_origen`:
  - filtra por la App `revisor_id`;
  - elige el check de mayor id;
  - pide `success` exacto, asi que `neutral` y `skipped` dan rojo;
  - sin `revisor_id`, da `sin-origen`.
- D6a: cuenta la ultima review decisiva por persona sobre el head, de una persona de `personas.yml` distinta de todos los firmantes del approve.
- La regla de reviews se extrae de `estado_puertas` a `aprobadores_de_json` (Regla 4D).

Fase 2, lint F1-8 (`xtask/src/workflows.rs`):
- Campos nuevos `lecturas_extra` y `disparadores`: `pull-requests: read` solo en los perfiles de carril, y `revision-ia` como disparador solo en el llamador de carril.
- `escritura_solo: checks` en `CARRIL`.
- Queda cerrado el MENOR M1 de TASK-236 (los pasos que ejecutan `tc2 carril` no reciben token).

Fase 3, `.github/workflows/carril.yml`:
- Entrada `pr`.
- El paso «Datos de la plataforma» lee lo que pide tc2: check-runs `revision-ia` con `filter=all`, reviews y firma.
- La relectura en `publicar` compara ids y solo puede quitar un verde, nunca dejar de publicar.

Fase 4, guia y adenda:
- `docs/ci/carril.md`:
  - llamador por `workflow_run` de `verificacion` y de `revision-ia`, con el router `pr-de-revision` y el job `carril-revision`;
  - seccion «Hotfix bloqueado (via de escape)»: reintentar relanzando `revision-ia`;
  - limites.
- Adenda «Respuesta de TASK-237» en F1-8.
- La guia ya no dice «hasta TASK-237».

Evidencia:
- 48 mutaciones (45 de la implementacion y 3 de la ronda 1), todas matadas.
- xtask: 72 tests en verde. `--test carril`: 24 en verde. `plataforma` y `referencia` en verde. clippy y fmt limpios.
- `tc2 verificar --perfil rapida` en verde dos veces: 2618 s sobre 2fbedc76 y 2936 s sobre 60e397f6. La confianza del worktree la renovo el vigilante (`confiar TASK-237`).
- La rama con `.github/workflows` la subio Carlos (la App del agente no tiene permiso `workflows`). La correccion de la ronda 1 no toca workflows y la subio el agente.

E2E en charliebk/taskcodetwo-e2e-github (2026-12-24, reutilizable `carril.yml@60e397f6`):
- Sesion de Carlos:
  - puso `main` al dia con `develop` y subio el llamador nuevo en develop (19aa03e) y main (0c24cc6);
  - aprobo la tarea hotfix de prueba TASK-924 (approve 8ece7876).
- Router con datos reales (E-1, solo GET): el `details_url` del check de la App 5846307 casa con el run de `revision-ia`.
- E1, rojo. PR 57 de hotfix a main (head b16f8b89, solo `e2e/carril-237.md`). Se cancelo el run de `revision-ia` 51651913524 en cuanto arranco, y la App publico «revision-ia: incompleta», en failure.
  - Camino de `verificacion`: run de carril 51651913628, check 159660476651 en failure, «carril: puertas (falta:revision-ia-roja)».
  - Camino de `revision-ia`: run 51652012084, con `pr-de-revision` en success («el run 51651913524 es del PR 57 (b16f8b89...)»), y check 159660981596 en failure con el mismo titulo, sobre el head del PR.
  - En el log, la primera pasada pide `pide=[revision]` y la segunda da `falta:revision-ia-roja`.
- E2, verde con la via de escape «reintentar». `gh run rerun` de `revision-ia` (intento 2) dio el check 159662445202 de la App 5846307 en success.
  - Disparo el run de carril 51652726199 (camino de `revision-ia`, `referenced_workflows` = 60e397f6), con `pr-de-revision`, `base-unica`, `calcular` y `publicar` en success.
  - Publico el check 159663062347 en success, «carril: funcionalidad», `puertas=ok`, sobre el head del PR, sin push.
- Queda demostrado en real que GitHub dispara `carril` en el tercer nivel de la cadena (`verificacion` -> `revision-ia` -> `carril`) y tambien en un relanzado.
- Sobre `main` solo aparecen check-runs de jobs `skipped` del propio workflow; ningun `carril` publicado.
- Ajustes de Actions y rulesets iguales antes y despues: `{enabled:true, allowed_actions:all, sha_pinning_required:false}` y `[]`.
- Limpieza: PR 57 cerrado sin integrar y TASK-924 descartada. La rama de prueba queda en el E2E hasta que Carlos confirme el borrado. El llamador nuevo y `main` al dia se quedan.

Divergencias con el plan:
- D6a no tiene E2E: hay una sola persona en el E2E. El verde se prueba con fixtures; en real no se prueba.
- El cancelado de `revision-ia` publica `incompleta`, asi que el rojo de E1 es `falta:revision-ia-roja`, una de las dos salidas que el plan aceptaba.
- La rama y el PR de prueba los subio el agente con la sesion gh de Carlos, no con la App. No tocan `.github/`.

Revision independiente (opus, taskcodetwo:code-quality-reviewer):
- Ronda 1, roja: 0 CRITICO, 1 IMPORTANTE, 1 MENOR.
  - H1 IMPORTANTE, corregido en 60e397f6: el router elegia el primer PR a main con ese head sin mirar el repo de origen, asi que un PR de fork con el mismo SHA decidia la rama y el PR del recalculo. Ahora solo cuenta los PR internos (`head.repo.full_name == REPO`) y no enruta si hay mas de uno. Lo cubre un test con el `run:` real del router.
  - H2 MENOR, con test anadido en 60e397f6: ningun test fijaba la validacion de `HEAD_SHA` en «Datos de la plataforma».
- Ronda 2 (incremental), verde: H1 cerrado, 0 hallazgos nuevos. H2 queda como MENOR persistente porque la revisora no lo cerro en su JSON, aunque su informe lo da por corregido.

Seguimientos:
- Refresco automatico del verde viejo tras el approve o la review.
- Release develop -> main con codigo (`sin-tarea`).
- App del revisor en TaskCodeTwo.
- Dispensa firmada como via de escape (adenda F1-5).
- Ronda `ligera` en hotfix, que hoy cuenta como verde.
- E2E de D6a con una segunda persona.
- Observacion de la ronda 2, que ya pasaba antes de esta tarea y falla en cerrado: un PR de fork con el mismo SHA contra otra base pone en rojo el `carril` del hotfix (`varias-bases`).

## Autorrevision

- 4D — 2fbedc76: helper buscado (revision_de_origen de hallazgos/ronda.rs, regla de reviews de estado_puertas extraida a aprobadores_de_json, firmas_de_json, es_sha, arnes Corrida), usos buscados (estado_puertas, revision_de_origen, LECTURAS_ADMITIDAS, llamadores de carril y revision-ia), criterios citados (criterios 1-3 y fases 1-4 del plan), 45 tests mutados
- 4D ronda 2 — 60e397f6: helper buscado (arnes del router de el_router_de_revision_ia_casa_el_run_con_el_pr, arnes de calcular de el_check_carril_falla_cerrado), usos buscados (los dos jq del router que eligen PR, base-unica con la lista prs), criterios citados (H1 y H2 de la ronda 1, criterio 1), 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 65 | 80 | 15 | 0.18 | 0.82 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 32 | 62 | 30 | 0.48 | 0.52 |
| total | 73 | 141 | 68 | 0.48 | 0.52 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-24T15:24:34Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T15:45:25Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-24T15:45:41Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T17:32:41Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T19:29:45Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-24T19:29:45Z | diseno | agente:a1dd5fc43fdf790bf | 88 | 214377 | 6470764 | 30292 | - | 6715521 | - | - |
| 2026-12-24T19:29:45Z | diseno | agente:a4333d546641353af | 60 | 196432 | 4178711 | 38864 | - | 4414067 | - | - |
| 2026-12-24T19:29:45Z | diseno | agente:ae81038431b479b5f | 52 | 179268 | 3022747 | 26983 | - | 3229050 | - | - |
| 2026-12-24T19:29:45Z | diseno | agente:a750ebf5f50dacdb2 | 94 | 214880 | 6974209 | 33747 | - | 7222930 | - | - |
| 2026-12-24T19:29:45Z | diseno | agente:a940429bd20dfb38e | 58 | 215319 | 4532418 | 56384 | - | 4804179 | - | - |
| 2026-12-24T19:29:45Z | implementacion | agente:aa82cf1fa9dcbadf1 | 310 | 735368 | 40526196 | 164718 | - | 41426592 | - | - |
| 2026-12-24T19:29:45Z | revision | agente:aed9549b3f7ca3cd7 | 56 | 201734 | 4429281 | 32761 | - | 4663832 | - | - |
| 2026-12-24T19:29:45Z | revision | agente:acdce44e17e848c34 | 48 | 106047 | 1981858 | 14231 | - | 2102184 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a1dd5fc43fdf790bf | claude-opus-5-5 |
| agente:a4333d546641353af | claude-opus-5-5 |
| agente:a750ebf5f50dacdb2 | claude-opus-5-5 |
| agente:a940429bd20dfb38e | claude-opus-5-5 |
| agente:aa82cf1fa9dcbadf1 | claude-opus-5-5 |
| agente:acdce44e17e848c34 | claude-opus-5-5 |
| agente:ae81038431b479b5f | claude-opus-5-5 |
| agente:aed9549b3f7ca3cd7 | claude-opus-5-5 |
