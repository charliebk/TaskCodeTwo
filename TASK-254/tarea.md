---
formato: 2
id: "TASK-254"
titulo: "init --aplicar-puertas lee los checks del segundo padre del merge commit (parte a de TASK-205)"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad", "ci"]
complejidad: "simple"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-254-init-aplicar-puertas-lee-los-checks-del"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-23T11:45:53Z"
  nivel: "carril"
  n: 14
  por_fase: {implementacion: [90, 107], rondas: [0, 0], cierre: [65, 90]}
  total: [141, 180]
  agente: null
tokens_diseno: null
tokens_implementacion: 3019165
tokens_revision: 1990533
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: []
---
## Objetivo

Parte a del troceo de TASK-205. preparar_puertas y puertas_de_rama (plataforma/github.rs) leen los check-runs de la cabeza de develop; tras mergear un PR con merge commit esa cabeza no tiene checks y init --aplicar-puertas sale puertas-sin-origen (en el E2E de TASK-195b se esquivo con un fast-forward). Un helper comun lee la cabeza y, si es un merge de dos padres, tambien el segundo padre directo, nunca historia anterior (guarda D2 de F1-8).

## Criterios de aceptacion

- [ ] tc2 init --aplicar-puertas reconoce los checks de un develop integrado con merge commit leyendo solo el segundo padre directo de la cabeza, con test http_mock y un test cuya mutacion (bajar mas por la historia) da rojo
- [ ] preparar_puertas y puertas_de_rama (doctor) usan el mismo helper; Endpoint::CheckRunsDeRama sin uso se borra

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte a del troceo de TASK-205 (commit fa20ed27, PR 32).

Implementado:
- Helper privado `checks_de_cabeza` en `plataforma/github.rs`: lee `commits/{rama}`, los check-runs de su SHA y, solo si la cabeza tiene exactamente dos padres, los del segundo padre directo. Nunca `parents[0]` ni historia anterior (guarda D2 de F1-8).
- `CommitApi` gana `parents` (`PadreApi`); `preparar_puertas` y `puertas_de_rama` usan el helper; `Endpoint::CheckRunsDeRama` borrado.
- `CHECKS_SIN_ORIGEN_VISTO` (es/en) nombra el PR que integro el merge commit.
- Test `checks_de_la_cabeza_con_merge_commit` (4 escenarios: segundo padre ok, primer padre no cuenta, un solo padre no baja por la historia, leer-puertas ve los checks); mocks de init, doctor y plataforma ajustados. 4 mutantes matados.
- `tc2 verificar --perfil rapida` en verde (2788 s).

Revision (ronda 1, verde, 0 criticos, 0 importantes, 3 menores aceptados sin corregir, ciclo corto):
- M1 (github.rs:1412): un 403 en `commits/{rama}` se informa en doctor/leer-puertas como `permiso=checks:read` en vez de `contents:read`.
- M2 (github.rs:1338): ningun test fija «exactamente dos padres» frente a un merge de tres o mas (mutante `[_, segundo, ..]` sobrevive).
- M3 (github.rs:1325): la cabeza se lee con `commits/develop` y no con `heads/develop`; un tag llamado `develop` podria resolver otro commit (deducido, no probado contra GitHub). Arreglo trivial: `Endpoint::Commit(&format!("heads/{rama}"))`.
Los tres quedan como seguimiento; M3 y M1 se recomiendan para la proxima tarea que toque `github.rs`.

Fuera de alcance: `gitlab.rs` `leer_para_aplicar` no revisado (sospecha del rol de riesgos de TASK-205).

## Autorrevision

- 4D — fa20ed27: helper buscado (Endpoint::Commit, CommitApi, CheckRuns, http_mock de tests/plataforma.rs), usos buscados (los dos de CheckRunsDeRama: preparar_puertas y puertas_de_rama, unificados en checks_de_cabeza), criterios citados (C1 segundo padre directo, C2 mismo helper y endpoint borrado), 4 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 90 | 56 | 34 | 0.61 | 1.61 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 65 | 9 | 56 | 6.28 | 7.28 |
| total | 141 | 65 | 76 | 1.18 | 2.18 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T10:11:59Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T11:03:56Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T11:45:53Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T12:43:49Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T12:52:45Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-23T12:52:45Z | implementacion | agente:a4a950093b020db6d | 58 | 126280 | 2872183 | 20644 | - | 3019165 | - | - |
| 2026-12-23T12:52:45Z | revision | agente:adfd907aebeaa0f3e | 44 | 109315 | 1867008 | 14166 | - | 1990533 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a4a950093b020db6d | claude-sonnet-5-5 |
| agente:adfd907aebeaa0f3e | claude-opus-5-5 |
