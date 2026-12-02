---
id: TASK-056a
titulo: "primitivas Git de tag y notas (parte a de TASK-056)"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 3018162
tokens_implementacion: 9311026
tokens_revision: 2334261
creado: 2026-11-14
actualizado: 2026-12-02
dependencias: [TASK-017]
---
## Objetivo

Parte a del troceo de TASK-056 (F7-3 release y hotfix con tag y notas desde los PR), partes TASK-056a, TASK-056b, TASK-056c en la rama feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de.

Entrega: `git::ultimo_tag` (con `start` ya usandola), `git::notas_release` con el filtro de F1-3 y el formato de las tres plataformas, y `tag_anotado` con mensaje. Sin orden nueva todavia.

Objetivo de la tarea entera:

> `release` y `hotfix` con tag y notas desde los PR
>
> Tarea F7-3 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F2-2.

## Criterios de aceptacion

- [ ] T1 y T2 en verde: el ultimo tag es el de mayor version contenido en `origin/main` y `start` de un hotfix no cambia (tests en `crates/tc2/src/git/` y `crates/tc2/tests/toma.rs`)
- [ ] T3 y T4 en verde: las notas de v0.2.0 omiten la vuelta del hotfix y el formato reconoce `#N`, `!N` y el respaldo
- [ ] T5 en verde: el tag anotado lleva las notas y repetirlo da `sin-cambios`
- [ ] Cada mutacion de T1 a T5 deja su test en rojo
- [ ] Adenda en `docs/adr/F1-4-*.md`: sin comando `hotfix` (basta `new --tipo hotfix` + `start`/`review`/`finish`, F1-3) y las notas de la release en la descripcion del PR y en el mensaje del tag, sin fichero en el repo (el fichero es el CHANGELOG de TASK-057), con el motivo y la fecha
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Autorrevision

- rust-wasm-reviewer — d37eba39
- code-quality-reviewer — d37eba39
- 4D — d37eba39: helper buscado (busqueda del ultimo tag de toma::base_de, movida a git::ultimo_tag y llamada desde base_de; git::exigir, es_ancestro, Subcomando::ForEachRef/Log, git::prueba; descartados lote/primer_padre.rs por validar procedencia de lote y git::historia por no traer cuerpo ni padres); usos buscados (todos los llamadores de tag_anotado: tests git_casos_limite, git_ciclo y git_push, con el nombre como mensaje); criterios citados (C1 a C5 de la parte a y la adenda de F1-4); 10 tests mutados, los 10 en rojo
- Divergencias: ultimo_tag devuelve el nombre corto (base_de antepone refs/tags/); notas_release rechaza rangos vacios, con `-` o `..`; T3 calcula las notas sobre el segundo padre del merge de release (v0.1.1..develop), como el PoC 3; la adenda es una vineta fechada, el formato habitual de F1-4.

- rust-wasm-reviewer — ea8e29de
- code-quality-reviewer — ea8e29de
- 4D ronda 1 — ea8e29de: usos buscados (llamadores de ultimo_tag: toma::base_de; la validacion de version reutiliza distribucion::version_valida; filas de F1-4 afectadas por la adenda); 3 tests mutados (sin filtro de release, admitiendo prerelease, sin --cleanup=verbatim), los 3 en rojo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T07:08:45Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T08:50:53Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T08:50:54Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T09:29:25Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T09:43:43Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T08:50:41Z | diseno | agente:a305c2244d03a56ed | 68 | 132382 | 2859746 | 25966 | 59 | 3018162 | - | - |
| 2026-12-02T09:29:25Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 16 | 14512 | 3941486 | 5133 | 0 | 3961147 | - | - |
| 2026-12-02T09:29:25Z | implementacion | agente:aae9311655f949c86 | 80 | 159368 | 5160163 | 30268 | 19 | 5349879 | - | - |
| 2026-12-02T09:39:38Z | revision | agente:a69b6f15e87ddee65 | 26 | 129697 | 1361841 | 16112 | 3 | 1507676 | 1 | rust-wasm-reviewer |
| 2026-12-02T09:39:38Z | revision | agente:afc56b87b7905b72c | 16 | 122064 | 695839 | 8666 | 10 | 826585 | 1 | code-quality-reviewer |
