---
id: TASK-183
titulo: "unificar los comparadores de globs"
tipo: fix
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: fix/task-183-unificar-los-comparadores-de-globs
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 1139981
tokens_revision: null
creado: 2026-12-02
actualizado: 2026-12-10
dependencias: []
---
## Objetivo

seleccion, carril y confianza tienen cada uno su comparador de globs.

## Criterios de aceptacion
- [ ] un unico comparador de globs lo usan seleccion, carril y confianza
- [ ] los tests de los tres modulos siguen en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T10:24:51Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T10:25:40Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T10:25:42Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T11:07:04Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 0870972e
- 4D — 0870972e: helper buscado (confianza::cierre::compilar_glob movido a crate::glob::compilar, no copiado), usos buscados (compilar_glob, GlobBuilder, GlobSet e is_none_or de globs en src y tests: confianza, validar, carril, revision::operacion y seleccion con dominios), criterios citados (TASK-183), 4 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T11:07:04Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 10 | 9277 | 1124674 | 6020 | 0 | 1139981 | - | - |
