---
formato: 2
id: "TASK-255"
titulo: "carril con workflow_run sin pull_request_target y E2E sin la politica 33943 (parte b de TASK-205)"
tipo: "fix"
sprint: 0
etiquetas: ["ci", "seguridad"]
complejidad: "media"
carril: "riesgo-alto"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-255-carril-con-workflow-run-sin-pull-request"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:workflow", "puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/init.rs", "desviacion:crates/tc2/src/i18n/catalogo/seleccion.rs", "desviacion:docs/adr/F1-10-carriles-y-modo-automatico.md", "desviacion:docs/adr/F1-8-seguridad-modelo-de-amenazas.md"]}
estimacion:
  calculada: "2026-12-23T16:54:47Z"
  nivel: "repo"
  n: 265
  por_fase: {implementacion: [45, 70], rondas: [0, 41], cierre: [37, 64]}
  total: [98, 149]
  agente: null
tokens_diseno: null
tokens_implementacion: 13887221
tokens_revision: 1696708
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: ["TASK-254"]
---
## Objetivo

Parte b del troceo de TASK-205. GitHub bloquea por defecto pull_request_target en repos publicos (startup_failure del run 49640734884, TASK-195b): el check carril no se publica y init --aplicar-puertas sale puertas-sin-origen. El llamador de carril pasa a workflow_run de verificacion (como revision-ia), con perfil propio en el lint, adenda a F1-8 D2 y E2E real. Carlos autorizo borrar la politica de Actions 33943 (2026-12-23); orden: llamador nuevo en la rama por defecto, run verde, borrar la politica, run sin ella.

## Criterios de aceptacion

- [ ] carril se publica en un repo publico sin politica de Actions especial (workflow_run de verificacion), con evidencia de un run real en el repo E2E tras borrar la politica 33943
- [ ] docs/ci/carril.md y la guia de init dicen el llamador nuevo (forks sin carril como limite; varias bases para un SHA falla cerrado) y tc2 init --aplicar-puertas sale ok en el E2E sobre develop integrado con merge commit, sin fast-forward
- [ ] perfil LLAMADOR_CARRIL en xtask/src/workflows.rs: solo checks write, sin secrets, sin checkout del head ni head_branch en run, con tests negativos y test del bloque de docs/ci/carril.md; adenda a F1-8 D2

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte b de la TASK-205. El check `carril` pasa de `pull_request_target` a `workflow_run` de `verificacion`, y cae en rojo con motivo cuando no puede calcularse con seguridad. Ya no hace falta la politica de Actions 33943.

### Implementado

- **bfadc918 (ronda 1)**
  - Llamador de `carril` por `workflow_run` en `docs/ci/carril.md`.
  - Perfil `LLAMADOR_CARRIL` en `xtask/src/workflows.rs`, con `escritura_solo`.
  - Adenda en F1-8 y nota en F1-10.
  - Catalogos `QUE_INIT`/`QUE_CARRIL` y `docs/referencia*.md` regenerados.
- **a5197c0f (ronda 2, plan riesgo-alto)**
  - Entrada nueva `motivo-rojo` en el reutilizable `carril.yml`, que solo anade. Valores: `varias-bases`, `fork`, `sin-pr` y `base-unica-caida`.
  - `calcular` lleva `if: inputs.motivo-rojo == ''`. `publicar` da rojo con texto fijo y nunca verde si hay motivo; un motivo desconocido no se repite.
  - El job `base-unica` del llamador calcula `motivo` sin fallar, con `HEAD_REPO` y `REPO` por `env:`.
  - Docs:
    - migracion desde `pull_request_target` en 5 pasos;
    - limites reescritos;
    - cola de merge como limite (seguimiento S4);
    - restriccion heredada por la TASK-180b: desaparece el relanzado por review y hay carrera con `revision-ia`.
  - Tests:
    - N1 ejecuta el `run:` real de `base-unica` con bash y jq en 5 casos, y falla si no hay jq;
    - N2 a N5 sobre el arbol YAML y la guia;
    - `el_check_carril_falla_cerrado` ampliado con los 4 motivos;
    - negativo con `HEAD_REPO` en `run:`;
    - extraccion de bloques de la guia unificada en `bloque_de_la_guia` (Regla 4D).
  - 16 mutantes, todos matados.

**Desviacion del plan aceptada.** El `if` del job `carril` del llamador es `!cancelled() && github.event.workflow_run.event == 'pull_request'`, no solo `!cancelled()`. Con solo `!cancelled()`, los runs de push y de `merge_group` publicarian un rojo `base-unica-caida` falso en las ramas largas. El revisor lo confirma: no abre hueco, porque un check exigido ausente es pendiente, es decir, cerrado.

### Evidencia

- `tc2 verificar --perfil rapida` en verde sobre a5197c0f (2834 s). Ronda 1: verde sobre bfadc918 (2513 s).
- Carlos confio en `verificacion.comando` sobre a5197c0f (huella 47aafc319771).
- E2E real en charliebk/taskcodetwo-e2e-github, con el reutilizable `@a5197c0f`:
  - Politica 33943 borrada con permiso de Carlos; quedan 0 politicas.
  - Ronda 1, PR 52: `carril` en verde por `workflow_run`, con y sin la politica 33943 (runs 51339117550 y 51341164719). Integrado con merge commit 628038b8.
  - PR 53 (llamador nuevo a develop): `carril` en verde, run 51399676461, App 15368. Integrado con merge commit 34458c15.
  - PR 54 y 55, mismo head a develop y a main: `carril` en rojo «carril: rojo (varias-bases)» con su texto (runs 51400252151 y 51400308509). Cerrados sin integrar.
  - Carlos lanzo `init --simular --aplicar-puertas --json` (binario con la TASK-254) sobre develop 34458c15 (merge): propone exigir `carril` (15368) en `develop` y en `main`.
  - Ramas de prueba del E2E borradas con permiso de Carlos.

### Revision (ronda 1 de review, revisor opus independiente)

Veredicto verde: 0 CRITICO, 0 IMPORTANTE, 2 MENOR, aceptados (ciclo corto) y que quedan como seguimiento:

- **H1 MENOR** (`.github/workflows/carril.yml:197`): ningun test comprueba que `publicar` reciba `MOTIVO` de `inputs.motivo-rojo`. Con `MOTIVO: ''` el check sigue en rojo, pero sin el texto del motivo. Falta un assert sobre el `env:` del paso.
- **H2 MENOR** (`docs/ci/carril.md:74`): `base-unica` solo marca `fork` si `pull_requests` viene vacio, y no filtra por `base.repo`. Defensa en profundidad: mirar `HEAD_REPO` antes de contar y filtrar por `base.repo.full_name`. No se ha visto a GitHub mandar ese caso.

### Seguimientos

- S1: la base en el resumen del check.
- S4: cola de merge.
- H1 y H2.
- Carlos: `tc2 dependencias TASK-237 --quitar TASK-205 --poner TASK-255`.

## Autorrevision

- 4D — bfadc918: helper buscado (Perfil, lint_con, LLAMADOR_REVISION, sin_head, DATOS_DEL_EVENTO, generador de la referencia), usos buscados (menciones de carril en pull_request_target en docs/ADR, QUE_INIT y QUE_CARRIL del catalogo), criterios citados (C1 llamador workflow_run y E2E sin 33943, C2 docs e init, C3 perfil LLAMADOR_CARRIL con negativos), 6 tests mutados
- 4D ronda 2 — a5197c0f: helper buscado (run_del_paso, bash; extraccion de bloques de la guia unificada en bloque_de_la_guia y usada por los llamadores de carril y revision-ia), usos buscados (2 tests de llamador), criterios citados (plan ronda 2: D1 motivo-rojo, N1-N5, rojo por motivo), 16 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 151 | 106 | 0.70 | 0.30 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 37 | 45 | 8 | 0.18 | 0.82 |
| total | 98 | 196 | 98 | 0.50 | 0.50 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T12:53:37Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T12:56:28Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T12:56:42Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T13:53:03Z | replanificar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T13:53:10Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T16:54:00Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T16:54:47Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T18:56:27Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T19:52:04Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-23T19:52:04Z | implementacion | agente:ae34377cb3b7ba681 | 42 | 128402 | 1981681 | 20925 | - | 2131050 | - | - |
| 2026-12-23T19:52:04Z | implementacion | agente:ac0612f20d6fa17f2 | 54 | 128439 | 2556526 | 17893 | - | 2702912 | - | - |
| 2026-12-23T19:52:04Z | implementacion | agente:a2790b8af98cce076 | 42 | 122020 | 1804120 | 20246 | - | 1946428 | - | - |
| 2026-12-23T19:52:04Z | implementacion | agente:a3ce3af5d97b54888 | 24 | 101097 | 920675 | 21037 | - | 1042833 | - | - |
| 2026-12-23T19:52:04Z | implementacion | agente:a1f694c2e1d938a64 | 90 | 172941 | 5842444 | 48523 | - | 6063998 | - | - |
| 2026-12-23T19:52:04Z | revision | agente:a6cbd9828d78f019e | 32 | 121186 | 1554445 | 21045 | - | 1696708 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a1f694c2e1d938a64 | claude-opus-5-5 |
| agente:a2790b8af98cce076 | claude-opus-5-5 |
| agente:a3ce3af5d97b54888 | claude-opus-5-5 |
| agente:a6cbd9828d78f019e | claude-opus-5-5 |
| agente:ac0612f20d6fa17f2 | claude-opus-5-5 |
| agente:ae34377cb3b7ba681 | claude-sonnet-5-5 |
