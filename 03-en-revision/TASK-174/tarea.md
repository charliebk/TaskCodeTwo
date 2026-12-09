---
id: TASK-174
titulo: "tc2 finish comprueba la base del PR"
tipo: fix
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: fix/task-174-tc2-finish-comprueba-la-base-del-pr
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 5905949
tokens_revision: 1213572
creado: 2026-12-02
actualizado: 2026-12-09
dependencias: []
---
## Objetivo

MEN-2 de TASK-054b: finish elige el PR por rama sin comprobar que su base es la rama de integracion.

## Criterios de aceptacion
- [ ] un PR abierto desde la rama de la tarea contra otra base no se mergea y sale rechazado con motivo base-distinta
- [ ] un test cubre el rechazo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T18:30:11Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T18:30:51Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T18:30:53Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T19:03:48Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T20:14:54Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 139f02db
- code-quality-reviewer — 139f02db
- 4D — 139f02db: helper buscado (prs_abiertos de los dos adaptadores y operaciones::prs_abiertos, Fallo::rechazada, el doble Apuntes; base_de_lote es del lote y no aplica), usos buscados (todos los constructores de PrAbierto en src y tests; integrar_pr lo usan finish y release, y el hotfix con base main), criterios citados (C1 y C2 en el doc del test), 2 tests mutados (4 mutantes muertos)
- rust-wasm-reviewer — 13efd4da
- code-quality-reviewer — 13efd4da
- 4D ronda 2 — 13efd4da: usos buscados (los fixtures pr_gh y mr_gl y esperados() de prs_abiertos.rs; ningun otro test lee la base de los adaptadores), 1 test mutado (M3 y M4 muertos)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T19:03:48Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 34 | 14660 | 5882251 | 9004 | 0 | 5905949 | - | - |
| 2026-12-09T20:14:45Z | revision | agente:a2527c22f92aa15c4 | 28 | 95387 | 1111663 | 6494 | 3 | 1213572 | 1 | rust-wasm-reviewer |
