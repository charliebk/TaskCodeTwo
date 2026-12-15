---
id: TASK-202
titulo: "Skills revisoras en el plugin de TaskCodeTwo para la revision IA de la CI"
tipo: fix
sprint: 9
etiquetas: [ci]
complejidad: alta
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
asignado_a: charlie.bk@gmail.com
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

revision-ia.yml lee las skills de las revisoras de charliebk/TaskCode, que ahora es taskcode-labs/TaskCode y privado: el job preparar falla (run 49556387219 del repo E2E, TASK-196b) y la revision IA de la 2.0.0 dependeria de un repo privado. Decision de Carlos (2026-12-15): las cinco skills revisoras que elige tc2 revisoras (angular-vue, code-quality, csharp-autocad-ifc, java-spring, rust-wasm) pasan al plugin de TaskCodeTwo y el workflow las toma del checkout de TaskCodeTwo que ya hace (tc2-src), sin repo externo.

## Criterios de aceptacion
- [ ] Las cinco skills revisoras (SKILL.md con su seccion Que se revisa) estan en plugin/skills de TaskCodeTwo, con el mismo nombre de id que espera seleccion::mod.rs, y claude plugin validate plugin pasa
- [ ] revision-ia.yml no hace checkout de ningun repo del plugin externo: el paso Seleccion y prompts lee las skills de tc2-src/plugin; las entradas plugin-repo, plugin-sha y plugin-ruta desaparecen o quedan sin uso, con el lint de workflows y su test actualizados (cargo test -p xtask)
- [ ] El prefijo de los ids (plugin-nombre) casa con el nombre del plugin de TaskCodeTwo, y tc2 revisoras y tc2 hallazgos siguen pasando sus tests con ese prefijo
- [ ] Un PR real en el repo E2E con el llamador fijado al SHA nuevo pasa el job preparar (run citado en el Resultado); el resto del E2E lo cierra TASK-196b

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T13:59:07Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T14:06:13Z | diseno | agente:a088473d8713c782a,a5ba3fa86046d62d6,a399c564384be5e81,adcf8d320837fa3c1 | 120 | 224942 | 2472462 | 45433 | 105 | 2742957 | - | - |
