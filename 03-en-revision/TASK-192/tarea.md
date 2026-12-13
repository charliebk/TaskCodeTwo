---
id: TASK-192
titulo: "Hooks desactivados de verdad en Windows: core.hooksPath sin /dev/null (F9-6 N3)"
tipo: fix
sprint: 9
etiquetas: [seguridad, git]
complejidad: simple
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: fix/task-192-hooks-desactivados-de-verdad-en-windows
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 9466057
tokens_revision: 3025350
creado: 2026-12-13
actualizado: 2026-12-13
dependencias: []
---
## Objetivo

La auditoria externa F9-6 (docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, N3, MEDIO) muestra que core.hooksPath=/dev/null, la correccion de TASK-067a, en Windows se resuelve como C:/dev/null/<hook>, carpeta que cualquier usuario autenticado puede crear: no desactiva los hooks. Desactivarlos con una ruta que no pueda existir ni crear otro usuario.

## Criterios de aceptacion
- [ ] En Windows, git -c core.hooksPath=<valor elegido> rev-parse --git-path hooks/pre-commit apunta a una ruta que tc2 controla o que no se puede crear (test unitario en git/puerto.rs)
- [ ] Un hook pre-commit en la ruta que resolvia /dev/null no se ejecuta con tc2 guardar (test con la ruta de la unidad simulada dentro de la carpeta temporal)
- [ ] La adenda F9-5 de docs/adr/F1-8-seguridad-modelo-de-amenazas.md recoge el cambio

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T23:37:47Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T23:37:48Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T23:37:49Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T23:48:55Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T23:59:29Z | review | automatico | persona | 0.22.0 |

## Autorrevision
- rust-wasm-reviewer — 67e7a15d
- code-quality-reviewer — 67e7a15d
- 4D — 67e7a15d: helper buscado (Git::comando ya pone el -c; git::prueba::carpeta, aislar y entorno para el unitario; Fixture, crear_rama_y_worktree y el tc2() de git_binario.rs para el de integracion), usos buscados (SIN_HOOKS solo en Git::comando; ejecutar_firmado pasa por comando), criterios citados (1: padre del hook es un fichero; 2: pre-commit en la raiz de la unidad de subst no corre con guardar; 3: adenda TASK-192 en F1-8), 3 tests mutados (vuelta a /dev/null y a \dev\null: rojo el unitario; raiz de la unidad con letra: rojo el de integracion)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T23:48:55Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 56 | 30964 | 9414675 | 20362 | 12 | 9466057 | - | - |
| 2026-12-13T23:59:12Z | revision | agente:ac219528a95a3eed9 | 52 | 106060 | 2257482 | 17040 | 4 | 2380634 | 1 | rust-wasm-reviewer |
| 2026-12-13T23:59:12Z | revision | agente:af30a1a6751d0c423 | 16 | 89010 | 549794 | 5896 | 4 | 644716 | 1 | code-quality-reviewer |
- rust-wasm-reviewer — 5c4c7011
- code-quality-reviewer — 5c4c7011
- 4D ronda 2 — 5c4c7011: helper buscado (sin helper nuevo), usos buscados (ruta_sin_hooks solo en sin_hooks y el test), criterios citados (1 y 3; IMP-1/IMP-2 y MEN de la ronda 1), 1 test mutado (vuelta a /dev/null en Windows: rojo el unitario)
