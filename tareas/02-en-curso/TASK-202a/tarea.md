---
id: TASK-202a
titulo: "skills en el plugin y prefijo taskcodetwo (parte a de TASK-202)"
tipo: fix
sprint: 9
etiquetas: [ci]
complejidad: alta
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2742957
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-15
dependencias: []
---
## Objetivo

Parte a del troceo de TASK-202 (Skills revisoras en el plugin de TaskCodeTwo para la revision IA de la CI), partes TASK-202a, TASK-202b en la rama fix/task-202-skills-revisoras-en-el-plugin-de-taskcod.

Crear las cinco SKILL.md en `plugin/skills`, cambiar S08/S09 y la adenda del ADR F1-15 y renombrar el prefijo solo de las revisoras en binario, tests y fixtures, borrando la fixture duplicada; aplica las decisiones 1, 2 y 4.

Objetivo de la tarea entera:

> revision-ia.yml lee las skills de las revisoras de charliebk/TaskCode, que ahora es taskcode-labs/TaskCode y privado: el job preparar falla (run 49556387219 del repo E2E, TASK-196b) y la revision IA de la 2.0.0 dependeria de un repo privado. Decision de Carlos (2026-12-15): las cinco skills revisoras que elige tc2 revisoras (angular-vue, code-quality, csharp-autocad-ifc, java-spring, rust-wasm) pasan al plugin de TaskCodeTwo y el workflow las toma del checkout de TaskCodeTwo que ya hace (tc2-src), sin repo externo.

## Criterios de aceptacion

- [ ] Las cinco skills con «Que se revisa» en `plugin/skills`, ids de `seleccion::mod.rs`, y `claude plugin validate plugin` pasa
- [ ] Prefijo `taskcodetwo` en S08/S09; `tc2 revisoras` y `tc2 hallazgos` pasan sus tests (`cargo test -p tc2`)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T13:59:07Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T14:09:26Z | approve | automatico | persona | 0.22.0 |
| 2026-12-15T14:10:12Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T14:06:13Z | diseno | agente:a088473d8713c782a,a5ba3fa86046d62d6,a399c564384be5e81,adcf8d320837fa3c1 | 120 | 224942 | 2472462 | 45433 | 105 | 2742957 | - | - |
