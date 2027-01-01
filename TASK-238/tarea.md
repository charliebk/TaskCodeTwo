---
formato: 2
id: "TASK-238"
titulo: "la CI reconoce las ramas chore de las tareas"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: "simple"
carril: "riesgo-alto"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-238-la-ci-reconoce-las-ramas-chore-de-las"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:workflow", "puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-23T21:37:10Z"
  nivel: "repo"
  n: 267
  por_fase: {implementacion: [45, 70], rondas: [0, 41], cierre: [37, 64]}
  total: [98, 152]
  agente: null
tokens_diseno: 5776203
tokens_implementacion: 2323002
tokens_revision: 1431349
creado: "2026-12-20"
actualizado: "2026-12-24"
dependencias: ["TASK-233"]
---
## Objetivo

Que carril.yml y revision-ia.yml casen las ramas chore/task-NNN-* del tipo chore que añadio la TASK-233, sacado de ella porque tocar .github sube el carril a riesgo-alto.

## Criterios de aceptacion

- [ ] Los regex de rama de tarea de .github/workflows/carril.yml y revision-ia.yml (dos sitios) y docs/ci/carril.md incluyen chore.
- [ ] Un test de lint en crates/tc2/tests/carril.rs comprueba que esos regex cubren todos los TIPOS salvo release; quitar chore de un regex lo pone en rojo.

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado en c50f71ad (PR 35):

- Los tres regex rama -> tarea de la CI (`.github/workflows/carril.yml:147`, `.github/workflows/revision-ia.yml:328` y `:365`) son identicos y aceptan `(feature|fix|chore|hotfix)/task-NNN[a-z]?-...`: las ramas chore y las de subtarea (`TASK-185a`) ya se reconocen. `release/` queda fuera a proposito (`tc2 start` la rechaza con `tipo-release`).
- `docs/ci/carril.md` documenta la regla (todos los `TIPOS` salvo `release`) y avisa a los consumidores fijados por SHA.
- Tests: T1 `los_regex_de_rama_de_tarea_cubren_los_tipos_salvo_release` y T2 `la_doc_del_carril_nombra_los_tipos_de_rama_de_tarea` en `crates/tc2/tests/carril.rs`, que comparan con `tc2::tarea::TIPOS` sin lista a mano; T3 anade `chore/task-999-x` y `chore/task-999a-x` sin tarea (failure) a `el_check_carril_falla_cerrado` en `xtask/src/workflows.rs`.

Evidencia:

- 18 mutaciones propias, todas matadas; la revisora repitio 9 mutantes (A-J) en un clon, todos en rojo.
- `cargo test -p tc2 --test carril`: 20 en verde; `cargo test -p xtask`: 67 en verde; clippy y fmt limpios.
- `tc2 verificar --perfil rapida` en verde (2845 s); confianza de `verificacion.comando` dada por Carlos en el worktree (huella 23f6a2de5767).
- La App del agente no tiene permiso `workflows`: la rama la subio Carlos con sus credenciales.

Revision independiente (opus, taskcodetwo:code-quality-reviewer), ronda 1: verde, 0 CRITICO, 0 IMPORTANTE, 1 MENOR.

- MEN-1 (MENOR, aceptado sin corregir): T1 solo recorre `*.yml`; un workflow `*.yaml` con su propia extraccion rama -> tarea escaparia al lint. Seguimiento.

Seguimientos:

- S1: prueba de comportamiento de los pasos de revision-ia que extraen la tarea.
- S2: definicion unica de rama -> tarea (hoy tres copias del `sed`, que el lint obliga a mantener identicas).
- MEN-1: que T1 acepte tambien `*.yaml`.

## Autorrevision

- 4D — c50f71ad: helper buscado (TIPOS de tc2::tarea, patron CARGO_MANIFEST_DIR de tests/importar.rs, arnes de el_check_carril_falla_cerrado reutilizado), usos buscados (3 regex de rama en workflows y la doc), criterios citados (criterios 1 y 2, D1-D6), 18 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 52 | 7 | 0.13 | 0.87 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 37 | 21 | 16 | 0.75 | 1.75 |
| total | 98 | 73 | 25 | 0.34 | 1.34 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T21:26:48Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T21:36:45Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T21:37:10Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T02:25:17Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T02:46:22Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-24T02:46:22Z | diseno | agente:a54c9476e3dee0c1d | 28 | 72098 | 1034458 | 8801 | - | 1115385 | - | - |
| 2026-12-24T02:46:22Z | diseno | agente:a0eb351f9812d7876 | 30 | 77441 | 1127823 | 9458 | - | 1214752 | - | - |
| 2026-12-24T02:46:22Z | diseno | agente:adb7f5a05b22b51fd | 32 | 74174 | 1221254 | 11855 | - | 1307315 | - | - |
| 2026-12-24T02:46:22Z | diseno | agente:a7e94ea06b14f6204 | 22 | 73732 | 784129 | 9670 | - | 867553 | - | - |
| 2026-12-24T02:46:22Z | diseno | agente:a284440135df7aaf2 | 28 | 91838 | 1162999 | 16333 | - | 1271198 | - | - |
| 2026-12-24T02:46:22Z | implementacion | agente:a84eec14cca338804 | 52 | 86897 | 2217439 | 18614 | - | 2323002 | - | - |
| 2026-12-24T02:46:22Z | revision | agente:a0d918215fa29c887 | 30 | 108841 | 1310545 | 11933 | - | 1431349 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a0d918215fa29c887 | claude-opus-5-5 |
| agente:a0eb351f9812d7876 | claude-opus-5-5 |
| agente:a284440135df7aaf2 | claude-opus-5-5 |
| agente:a54c9476e3dee0c1d | claude-opus-5-5 |
| agente:a7e94ea06b14f6204 | claude-opus-5-5 |
| agente:a84eec14cca338804 | claude-opus-5-5 |
| agente:adb7f5a05b22b51fd | claude-opus-5-5 |
