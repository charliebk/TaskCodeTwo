---
id: TASK-056c
titulo: "hotfix por review y finish y release reproducible (parte c de TASK-056)"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1235899
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-02
actualizado: 2026-12-02
dependencias: [TASK-056b]
---
## Objetivo

Parte c del troceo de TASK-056 (F7-3 release y hotfix con tag y notas desde los PR), partes TASK-056a, TASK-056b, TASK-056c en la rama feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de.

Entrega: `review` y `finish` aceptan `hotfix/*` contra `main`; `finish` mergea en `main`, pone el tag de parche, abre y mergea la vuelta a `develop` y solo entonces escribe `terminada`; test de ciclo completo que demuestra la release reproducible.

## Criterios de aceptacion
- [ ] T7 en verde: ciclo release -> hotfix -> release en un bare local, con arboles iguales, la correccion presente y notas sin repetidos
- [ ] T8 en verde: otra rama contra `main` sigue saliendo `carril-no-soportado`
- [ ] `crates/tc2/tests/terminar.rs` y `crates/tc2/tests/revision.rs` siguen en verde, salvo el test que esperaba el rechazo de `hotfix/`, que se adapta
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T13:11:55Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T13:18:39Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T13:18:41Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T13:18:38Z | diseno | agente:a0b1670d9f79a0bce | 42 | 87324 | 1126345 | 22188 | 29 | 1235899 | - | - |
