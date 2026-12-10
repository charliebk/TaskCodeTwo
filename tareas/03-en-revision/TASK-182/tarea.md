---
id: TASK-182
titulo: "helper de test para convertir listas de str en Vec de String"
tipo: fix
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: fix/task-182-helper-de-test-para-convertir-listas-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 1093846
tokens_revision: null
creado: 2026-12-02
actualizado: 2026-12-10
dependencias: []
---
## Objetivo

MEN-3 de TASK-057a: los tests repiten la conversion de &[&str] a Vec<String>.

## Criterios de aceptacion
- [ ] un helper de test en un modulo comun sustituye todas las conversiones repetidas
- [ ] ningun test cambia de resultado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T08:30:30Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T08:31:17Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T08:31:19Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T09:17:36Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 4dedf9a7
- 4D — 4dedf9a7: helper buscado (git::prueba no encaja: es soporte de git; se crea crate::prueba), usos buscados (13 fn y 9 closures en la libreria; ninguna copia queda tras el cambio), criterios citados (TASK-182), 1 test mutado (el helper: 44 tests en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T09:17:36Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 14 | 9505 | 1080346 | 3981 | 0 | 1093846 | - | - |
