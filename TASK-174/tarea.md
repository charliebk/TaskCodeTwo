---
formato: 2
id: "TASK-174"
titulo: "tc2 finish comprueba la base del PR"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-174-tc2-finish-comprueba-la-base-del-pr"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 5905949
tokens_revision: 2228576
creado: "2026-12-02"
actualizado: "2026-12-09"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

MEN-2 de TASK-054b: finish elige el PR por rama sin comprobar que su base es la rama de integracion.

## Criterios de aceptacion
- [x] un PR abierto desde la rama de la tarea contra otra base no se mergea y sale rechazado con motivo base-distinta
- [x] un test cubre el rechazo

## Resultado

Hecho: `PrAbierto` y `PrLeido` ganan `base` (GitHub `base.ref`, GitLab `target_branch`). `terminar::integrar_pr` (lo comun de `finish` y `release`) elige el PR de la rama contra la base de la tarea; si la rama solo tiene PR contra otra base sale `rechazada motivo=base-distinta` con `pr=`, `base=` y `base-pr=`, sin pedir puertas ni merge ni escribir el estado. Sin PR de la rama, lo de antes (`sin-pr`). Test `finish_no_mergea_un_pr_contra_otra_base` (rechazo y, con otro PR contra develop, merge de ese). El test del hotfix ahora construye el PR contra `main` y la vuelta contra `develop`.

Revision: ronda 1 (rust-wasm-reviewer) con cambios: IMP-1, los fixtures de `prs_abiertos.rs` traian siempre `develop` y una base fija en un adaptador no se detectaba; corregido con el PR 3 contra `main` (dos mutantes muertos). Ronda 2 (verificacion acotada) aprobada sin hallazgos.

Sin cambios en la salida de `tc2 prs-abiertos` (no muestra la base).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T18:30:11Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T18:30:51Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T18:30:53Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T19:03:48Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T20:14:54Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T20:39:31Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 139f02db
- code-quality-reviewer — 139f02db
- 4D — 139f02db: helper buscado (prs_abiertos de los dos adaptadores y operaciones::prs_abiertos, Fallo::rechazada, el doble Apuntes; base_de_lote es del lote y no aplica), usos buscados (todos los constructores de PrAbierto en src y tests; integrar_pr lo usan finish y release, y el hotfix con base main), criterios citados (C1 y C2 en el doc del test), 2 tests mutados (4 mutantes muertos)
- rust-wasm-reviewer — 13efd4da
- code-quality-reviewer — 13efd4da
- 4D ronda 1 — 13efd4da: usos buscados (los fixtures pr_gh y mr_gl y esperados() de prs_abiertos.rs; ningun otro test lee la base de los adaptadores), 1 test mutado (M3 y M4 muertos)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T19:03:48Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 34 | 14660 | 5882251 | 9004 | 0 | 5905949 | - | - |
| 2026-12-09T20:14:45Z | revision | agente:a2527c22f92aa15c4 | 28 | 95387 | 1111663 | 6494 | 3 | 1213572 | 1 | rust-wasm-reviewer |
| 2026-12-09T20:18:43Z | revision | agente:a93c3b2760e638d4d | 24 | 91095 | 919175 | 4710 | 3 | 1015004 | 2 | rust-wasm-reviewer |

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 129 min
- Paso de la hora: 129 min reales frente a 45 estimados
- Cierre (finish): 1239 s, de 2026-12-09T20:18:52Z a 2026-12-09T20:39:31Z
