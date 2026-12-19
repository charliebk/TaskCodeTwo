---
formato: 2
id: "TASK-090c"
titulo: "metricas finales del lote (parte c de TASK-090)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2848065
tokens_implementacion: 11402180
tokens_revision: 2443514
creado: "2026-12-09"
actualizado: "2026-12-09"
dependencias: ["TASK-090b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-090 (F8-7 Metricas finales de cada tarea y de cada lote), partes TASK-090a, TASK-090b, TASK-090c en la rama feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de.

Toca `lote/mod.rs` (`filas_del_lote` con `fila_de_tarea`, `## Duracion` al marcar terminadas) y `lote/informe.rs` (estimado, real, hallazgos, error medio); tests del criterio 3.

## Criterios de aceptacion
- [x] `lote::filas_del_lote` usa `fila_de_tarea`, y el informe del lote saca los hallazgos por tarea (ya no «no disponible»)
- [x] «Terminadas» lleva estimado/real (total) por tarea y «Totales» el error medio del lote
- [x] Las tareas del lote quedan con `## Duracion` al pasar a `terminada`, por el mismo `error_de_tarea` (segun D6)

## Resultado

Hecho (F8-7, parte c; decisiones de Carlos: P1a, P7a y las recomendadas P2 a P6):

- `tc2 lote`, etapa `fin`: tras el merge del PR final (todos los `sha` de las `integrada` en `origin/develop`), cierra cada integrada con la `Terminar` de `finish` (mismas guardas, una transaccion por tarea), que deja su `## Duracion` (D6). Linea `cerradas=` y `sin-cerrar=<id>:<motivo>`; repetir da `sin-cambios`. Sin merge, o con un merge con squash, sigue `esperando motivo=merge-pr`.
- Informe del lote: columnas Estimado, Real (fila `total` de `## Duracion`) y Hallazgos (C/I/M) por tarea; en «Totales», el error medio de todas las integradas con `## Duracion` (reconciliadas incluidas), o «no disponible», nunca 0. Sale de «No disponible» la linea de hallazgos.
- `filas_del_lote` usa `fuente::fila_de_tarea` (las mismas filas que `tc2 metricas`); se borra `fuente::informes_de`, que duplicaba `revision_de`.
- No previsto en el plan: tras el cierre, el plan deja fuera las tareas como `cerrada`; el informe ya no las lista en «No entraron».
- La skill `auto` explica el cierre: `## Resultado` relleno, `sin-cerrar`, `rechazada`/`sin-cambios` y el caso del squash.

Revision, ronda 1, aprobada con correcciones por las dos revisoras:
- rust-wasm-reviewer MEN-1 (la guarda de merge parcial sin test): corregido con un merge parcial en el test de integracion. `verificar-menores` lo anoto como pendiente porque el fichero corregido no es el de la columna; esta aclarado en `menores-pendientes.md`.
- code-quality-reviewer MEN-1 (el caso del squash) y MEN-2 (`rechazada` y `sin-cambios`): corregidos en la skill.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T09:49:30Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T09:58:06Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T09:58:07Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T10:44:15Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T11:18:58Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T09:58:05Z | diseno | agente:a27b7776088d84046 | 66 | 129823 | 2689325 | 28851 | 47 | 2848065 | - | - |
| 2026-12-09T10:44:15Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 110 | 207667 | 11152352 | 42051 | 1 | 11402180 | - | - |
| 2026-12-09T10:55:39Z | revision | agente:a2a9d193ce5bc569d | 40 | 124212 | 2010233 | 10277 | 11 | 2144762 | 1 | rust-wasm-reviewer |
| 2026-12-09T10:55:39Z | revision | agente:add6b427fc8001fda | 8 | 85906 | 209700 | 3138 | 3 | 298752 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 9b14c24d
- 4D — 9b14c24d: helper buscado (fuente::fila_de_tarea, agregado::calibracion_de, ciclo::Terminar+con_commits, estimacion::commits_de, git::contiene, Duracion::fila), usos buscados (informes_de: unico uso en lote, borrado; filas_del_lote en informe_en y final_; metricas::fila con tokens en auto, ciclo y gasto_del_lote no se tocan), criterios citados (C1-C3 en los doc de tests), 10 tests mutados
- rust-wasm-reviewer — 67708ab4
- code-quality-reviewer — 67708ab4
- 4D menores — 67708ab4: usos buscados (la guarda de merge solo en Lote::fin; la vineta de fin solo en la skill auto), 1 test mutado

## Verificacion ligera

- 2026-12-09T10:58:24Z: ronda 1; commit revisado 1a09530c8e6f6edbb5159d5f8e1572e788514226; commit verificado 67708ab45654df1b49369d3a5abf3e1bda66ceb4; ficheros: crates/tc2/tests/lote.rs, plugin/skills/auto/SKILL.md; corregidos: MEN-1, MEN-2; pendientes: MEN-1

## Duracion

- Estimada: 105 min
- Real (de la rama abierta al cierre con merge, sin pausas): 81 min
- Paso de la hora: 81 min reales frente a 105 estimados
- Cierre (finish): 1202 s, de 2026-12-09T10:58:56Z a 2026-12-09T11:18:58Z
