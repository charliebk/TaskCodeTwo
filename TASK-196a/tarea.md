---
formato: 2
id: "TASK-196a"
titulo: "ADR, workflow, lint y tests en el repo (parte a de TASK-196)"
tipo: "feature"
sprint: 0
etiquetas: ["revision", "ci", "lote"]
complejidad: "alta"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-196-revision-ia-sin-api-de-pago-subagente-o"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 896600
tokens_implementacion: 10898756
tokens_revision: 13570135
creado: "2026-12-13"
actualizado: "2026-12-14"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-196 (Revision IA sin API de pago (subagente o suscripcion)), partes TASK-196a, TASK-196b en la rama feature/task-196-revision-ia-sin-api-de-pago-subagente-o.

ADR (o adenda) con A frente a B; paso `consultar` con el CLI; lint y mutaciones; guia `docs/ci/revision-ia.md`; tests de lote/review. Sin token, `consultar` deja `sin-clave-del-modelo` y la revision queda `incompleta`; nunca llama a la API de pago (decision de Carlos).

Objetivo de la tarea entera:

> Que tc2 review, tc2 auto y tc2 lote puedan pasar la puerta de revision IA sin llamar a la API de pago de Anthropic: hoy solo leen el check revision-ia de .github/workflows/revision-ia.yml, que usa ANTHROPIC_API_KEY (linea 506) y los secretos TC2_APP_REVISOR_*; con la regla de Carlos de no gastar, el lote de TASK-091 no puede integrar nada

## Criterios de aceptacion

- [x] Adenda en docs/adr/F1-8-seguridad-modelo-de-amenazas.md y F1-15 con la via A (CLI de Claude Code con CLAUDE_CODE_OAUTH_TOKEN, sin herramientas) frente a B, y la decision
- [x] .github/workflows/revision-ia.yml sin ANTHROPIC_API_KEY: consultar llama a claude -p con CLAUDE_CODE_OAUTH_TOKEN; el lint de xtask/src/workflows.rs da rojo si vuelve ANTHROPIC_API_KEY a cualquier job o env
- [x] tc2 lote y tc2 review no abren la puerta con un revision-ia verde de otra App (test en crates/tc2/tests/lote.rs que sale rojo si lote pasa otro origen)

## Resultado

**Implementado** (decisiones de Carlos del 2026-12-14: trocear y quitar la API de pago):

- `.github/workflows/revision-ia.yml`, job `consultar`: el `curl` a la Messages API con `ANTHROPIC_API_KEY` pasa a ser `timeout 900 claude -p --model <id> --effort high --output-format json --tools "" --disallowedTools "mcp__*" --strict-mcp-config --max-turns 1`, autenticado con `CLAUDE_CODE_OAUTH_TOKEN`. El CLI 2.1.346 se instala con npm en un paso sin secretos, con `DISABLE_AUTOUPDATER=1`. Antes de llamarlo se hace `unset GH_TOKEN ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN`.
- Estados posibles de cada revisora: `ok tokens=`, `negativa`, `error-cli-<codigo>` con subtipo, `terminal_reason` y `http-<n>`, `sin-salida`, `sin-json`, `sin-subtipo` y `sin-clave-del-modelo`. Solo un `is_error: false` expreso cuenta como respuesta. El texto y el stderr del CLI no se copian nunca.
- `xtask/src/workflows.rs`, lint `sin_api_de_pago` (dentro de `lint_revision`): rechaza `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_BASE_URL` y `api.anthropic.com` en cualquier linea que no sea un comentario ni un `unset` de nombres. La tabla de secretos invierte la expectativa: solo `consultar` lee `CLAUDE_CODE_OAUTH_TOKEN`, y `ANTHROPIC_API_KEY` no lo lee ningun job. Test nuevo: `la_api_de_pago_no_vuelve_al_revisor`.
- `crates/tc2/tests/lote.rs`: el doble cuenta `revision-ia` solo si lo publica el origen que pide el modelo de puertas. Test nuevo: `una_revision_de_otra_app_no_integra`, que pasa a rojo si el origen que `revision_ia` le da a `estado_puertas` es el de la App del agente.
- Adendas TASK-196a en F1-8 (eleccion de la via A frente a B y C, contencion, coste en cuota) y en F1-15 (`modelo-api` va al CLI). La guia `docs/ci/revision-ia.md` queda sin el vocabulario de la API de pago.

**Verificacion**:

- xtask 57/57, lote 13/13, clippy y fmt limpios.
- Mutaciones en rojo: el secreto de pago en el workflow real; cada token del lint; la excepcion del `unset`; los comentarios; el origen de la App del agente.
- El paso `consultar` se probo aislado con un `claude` falso: correcto, negativa (con `is_error` true y con false), 429, sin subtipo, JSON sin `is_error`, salida 1, no JSON, vacia y solo espacios.

**Revision** (3 rondas; la 3 es extra):

- Ronda 1, code-quality: IMP-1 (la guia con estados de la API), IMP-2 (cuota y negativa indistinguibles) y MEN-1 a MEN-4 (`--effort`, salida vacia como `ok`, autoupdater, timeout). Todos corregidos.
- Ronda 1, rust: MEN-1 a MEN-3 (lint esquivable, clausulas sin test aislado, guard muerto en el doble). Todos corregidos.
- Ronda 2, code-quality: IMP-3, que la correccion introdujo (un `is_error` true sin subtipo salia `ok`), y MEN-5. Los dos corregidos.
- Ronda 2, rust: MEN-4 **aceptado**. Un lint linea a linea no puede seguir bash: backslash-newline, nombres armados con variables o `#` dentro de comillas lo esquivan. Lo que hace seguro el job es el `unset` y que el workflow corre desde la rama por defecto.
- Ronda 3: MEN-6 (salida con solo espacios) corregido, con verificacion ligera.

**Incidente**: en la ronda 2, un revisor ejecuto 6 veces el `claude` real con un token ficticio, por un fallo de ruta de su doble. Todas dieron 401: no se uso ninguna cuenta ni hubo gasto. En la ronda 3 se exigio `command -v claude` antes de cada tanda.

**No verificado aqui** (es TASK-196b):

- que `claude -p` funcione en el runner con el token real;
- que la cuota aguante un lote;
- que el origen que usan `guardar_informe` y `terminar` (lineas 342 y 277) tenga un test que llegue al merge con la App equivocada (la mutacion de esas lineas sobrevive a este test).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-14T01:56:03Z | plan | automatico | persona | 0.22.0 |
| 2026-12-14T02:02:30Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-14T02:02:31Z | start | automatico | persona | 0.22.0 |
| 2026-12-14T22:49:51Z | review | automatico | persona | 0.22.0 |
| 2026-12-14T23:10:00Z | review | automatico | persona | 0.22.0 |
| 2026-12-14T23:17:27Z | review | automatico | persona | 0.22.0 |
| 2026-12-14T23:46:41Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 2b2b2bab
- code-quality-reviewer — 2b2b2bab
- 4D — 2b2b2bab: helper buscado (mutaciones_dan_su_error, normalizar, lint_revision reutilizados; doble Ci de lote extendido, sin doble nuevo), usos buscados (ANTHROPIC_API_KEY en workflow, xtask, docs/ci/revision-ia.md, F1-8; los de tareas/ son historico), criterios citados (adenda F1-8 y F1-15; lint sin_api_de_pago; una_revision_de_otra_app_no_integra), 4 tests mutados (secreto ANTHROPIC_API_KEY en el workflow real: rojo en la_api_de_pago_no_vuelve_al_revisor y el_workflow_del_revisor_pasa_el_lint; origen de la App del agente en revision/mod.rs: rojo; control sin otra App: el test falla; puerta sin el check revision-ia sola: sobrevive porque leer_revision filtra tambien por origen)
- rust-wasm-reviewer — 56a9b083
- code-quality-reviewer — 56a9b083
- 4D ronda 1 — 56a9b083: usos buscados (API_DE_PAGO y es_unset_de_nombres solo en sin_api_de_pago; vocabulario error-http, saldo y negativa en toda docs/ci/revision-ia.md y las adendas), 9 tests mutados (lint: quitar cada uno de los 4 tokens, unset siempre admitido, unset nunca admitido, comentarios no saltados: rojo los 7; paso consultar con claude falso: ok, negativa, http-429, salida 1, no JSON y vacia dan su estado; lote: el origen que revision_ia pasa a estado_puertas fijado a la App del agente da rojo, el que usan guardar_informe y terminar no lo cubre este test)
- rust-wasm-reviewer — 49bac0cc
- code-quality-reviewer — 49bac0cc
- 4D ronda 2 — 49bac0cc: usos buscados (jq de motivo, unico productor del estado; estados en docs/ci/revision-ia.md linea 51), 6 tests mutados (paso consultar con claude falso: ok, refusal con is_error true, http-429, is_error true sin subtipo, JSON sin is_error y refusal con is_error false dan ok, negativa, error-cli-0 success api_error http-429, error-cli-0 sin-subtipo dos veces y negativa)
- 4D menores — 2ae8d015: usos buscados (comprobacion de salida vacia, solo en el paso consultar), 1 test mutado (claude falso con stdout solo de espacios: error-cli-0 sin-salida; vacio, no JSON, sin subtipo, refusal y correcto siguen con su estado; el lint de datos a stdout rechazo la primera version con grep)

## Rondas extra

- Ronda 3: coordinador (modo automatico), por IMP-3 de la ronda 2 de code-quality-reviewer, abierto al llegar al tope de 2 rondas y ya corregido en 49bac0cc; verificacion acotada a ese diff

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-14T02:00:34Z | diseno | agente:a2db164400622a0f3,a09da2f823660e974,a61e08357d45bfe49,a016658cffbf5ab5c | 60 | 153330 | 716367 | 26843 | 46 | 896600 | - | - |
| 2026-12-14T22:49:51Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 106 | 305247 | 10564046 | 29357 | 30 | 10898756 | - | - |
| 2026-12-14T23:09:49Z | revision | agente:a6d5d2ab51faad469 | 60 | 125275 | 3042328 | 22231 | 1 | 3189894 | 1 | rust-wasm-reviewer |
| 2026-12-14T23:09:49Z | revision | agente:add5e178aa333bd70 | 28 | 117574 | 1291075 | 14274 | 1 | 1422951 | 1 | code-quality-reviewer |
| 2026-12-14T23:17:17Z | revision | agente:ae322d519a6562744 | 54 | 141947 | 2977408 | 37719 | 2 | 3157128 | 2 | code-quality-reviewer |
| 2026-12-14T23:17:17Z | revision | agente:a8ef797d71693d232 | 54 | 146281 | 3030719 | 38848 | 7 | 3215902 | 2 | rust-wasm-reviewer |
| 2026-12-14T23:23:13Z | revision | agente:a0d52e9c10d9c6637 | 50 | 97950 | 2456599 | 29661 | 7 | 2584260 | 3 | - |

## Verificacion ligera

- 2026-12-14T23:24:35Z: ronda 3; commit revisado 49bac0cc39d9f79107a208c883f4a9a9e71b1ce4; commit verificado 2ae8d01502c9e931416e57858fbcc210a3159a4c; ficheros: .github/workflows/revision-ia.yml; corregidos: MEN-6; pendientes: ninguno

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 1304 min
- Paso de la hora: 1304 min reales frente a 55 estimados
- Cierre (finish): 1297 s, de 2026-12-14T23:25:04Z a 2026-12-14T23:46:41Z
