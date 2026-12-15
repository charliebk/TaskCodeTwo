---
id: TASK-202b
titulo: "workflow sin plugin externo y E2E (parte b de TASK-202)"
tipo: fix
sprint: 9
etiquetas: [ci]
complejidad: alta
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1154908
tokens_implementacion: 6508686
tokens_revision: 2285467
creado: 2026-12-15
actualizado: 2026-12-15
dependencias: [TASK-202a]
---
## Objetivo

Parte b del troceo de TASK-202 (Skills revisoras en el plugin de TaskCodeTwo para la revision IA de la CI), partes TASK-202a, TASK-202b en la rama fix/task-202-skills-revisoras-en-el-plugin-de-taskcod.

Quitar del reutilizable el checkout y las entradas `plugin-*`, leer las skills de `tc2-src/plugin`, actualizar lint, docs/ci y su test, y demostrarlo con un PR real en el repo E2E. Depende de la parte a.

## Criterios de aceptacion
- [x] `revision-ia.yml` sin checkout externo ni entradas `plugin-*`, lint y test actualizados (`cargo test -p xtask`)
- [ ] PR real en el E2E con el llamador al SHA nuevo pasa `preparar`, con la asercion sobre el artefacto citada en el Resultado — trasladado a TASK-204 (decision de Carlos 2026-12-15: TaskCodeTwo y el E2E pasan a privados, por ahora, para no publicar las skills con licencia propietaria; sin credencial de solo lectura `preparar` no saca `tc2-src`)


## Autorrevision

- rust-wasm-reviewer — d0f9185d
- code-quality-reviewer — d0f9185d
- 4D — d0f9185d: helper buscado (`sin_api_de_pago` como precedente de regla por lineas del perfil revision; `mutaciones_dan_su_error` reutilizado; no se crea campo nuevo en `Perfil`), usos buscados (`grep plugin` en `.github`, `docs/ci`, `xtask`: sin `plugin-*` restantes; el llamador de ejemplo de docs/ci no los pasaba), criterios citados (criterio 1; el 2 trasladado a TASK-204), 6 tests mutados (5 mutaciones nuevas en `cada_mutacion_del_revisor_da_su_error` y la regla quitada de `lint_revision`: rojo)
- rust-wasm-reviewer — d6d96426
- code-quality-reviewer — d6d96426
- 4D ronda 2 — d6d96426: helper buscado (la regla pasa a recorrer el arbol de `leer_yaml` como `lint_con`, sin parser nuevo), usos buscados (`revisoras_del_propio_tc2` solo en `lint_revision` y sus tests; regla del prefijo en docs/ci y en la adenda F1-15), criterios citados (IMP-1, MEN-1/MEN-2 de rust y MEN-1 de code-quality de la ronda 1), 3 mutaciones nuevas (flujo, clave con comillas y mayusculas, entrada `Plugin-Repo`) y 3 mutaciones del codigo (sin `repository`, sin `plugin-`, sin minusculas): rojo las tres

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T15:01:42Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T15:07:49Z | approve | automatico | persona | 0.22.0 |
| 2026-12-15T15:08:13Z | start | automatico | persona | 0.22.0 |
| 2026-12-15T15:29:33Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T15:35:19Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T15:07:48Z | diseno | agente:af146adf604e6069f,a9fe844720e27ef37,a526778bb847854a3,a2caa821811f233d4 | 72 | 168493 | 952891 | 33452 | 59 | 1154908 | - | - |
| 2026-12-15T15:29:33Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 58 | 31809 | 6460654 | 16165 | 9 | 6508686 | - | - |
| 2026-12-15T15:32:17Z | revision | agente:a2768d7450189322a | 28 | 96319 | 1119225 | 11076 | 2 | 1226648 | 1 | rust-wasm-reviewer |
| 2026-12-15T15:32:17Z | revision | agente:adddf33436cdd7b9f | 24 | 98183 | 954069 | 6543 | 1 | 1058819 | 1 | code-quality-reviewer |
