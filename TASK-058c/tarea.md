---
formato: 2
id: "TASK-058c"
titulo: "minutos de CI repetidos por la API (parte c de TASK-058)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 18000
tokens_implementacion: 716898
tokens_revision: 4234509
creado: "2026-12-01"
actualizado: "2026-12-07"
dependencias: ["TASK-058b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-058 (F8-1 metricas: tiempo por fase, rondas, hallazgos, tokens y minutos), partes TASK-058a, TASK-058b, TASK-058c en la rama feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal.

~60 min: (arbol, perfil) con mas de un `ejecutada` en las lineas de F5-2, por tarea (PR) y por repo, via el puerto `Plataforma`. La cifra de 15 de 44 de TASK-403 sale de ficheros locales de ToolsaWeb y no se reproduce por la API: se dice asi, no se finge.

## Criterios de aceptacion
- [x] `tc2 metricas` da los minutos de CI repetidos por tarea (PR) y por repo desde las lineas `arbol=… ejecutada|reutilizada` de F5-2 leidas por el puerto `Plataforma`
- [x] La salida documenta que la cifra de TASK-403 (15 de 44) no es reproducible por la API y por que

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-07T17:41:33Z | plan | automatico | persona | 0.22.0 |
| 2026-12-07T17:47:35Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-07T17:47:41Z | start | automatico | persona | 0.22.0 |
| 2026-12-07T22:17:29Z | review | automatico | persona | 0.22.0 |
| 2026-12-07T22:38:23Z | review | automatico | persona | 0.22.0 |
| 2026-12-07T23:44:28Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-07T17:47:29Z | diseno | manual | - | - | - | - | - | 18000 | - | - |
| 2026-12-07T22:17:29Z | implementacion | sesion:9bec67ab-3cfb-43e8-be88-ff55c82b5349 | 18 | 72824 | 642370 | 1686 | 0 | 716898 | - | - |
| 2026-12-07T22:32:14Z | revision | agente:aad918e8fd97ffbfc | 38 | 123793 | 1911070 | 11666 | 6 | 2046567 | 1 | rust-wasm-reviewer |
| 2026-12-07T22:42:48Z | revision | agente:a9425b0789c028b95 | 46 | 111062 | 2061722 | 15112 | 8 | 2187942 | 2 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — e2d93bb7
- 4D — e2d93bb7: helper buscado (`ronda::CheckRun`, `puertas::ID_ACTIONS`, `conexion::leer_paginas`, `identidad::conectar_produccion`), usos buscados (sin `leer_revision` ni `prs_abiertos` state=open), criterios 1-2 citados, 5 tests mutados (`repetidas_si_el_par…`, `el_repo_no_suma…`, `github_lee_el_resumen…`, `la_nota…` via `orden_metricas_uso_y_json`, `sin_credencial…`).
- rust-wasm-reviewer — 68c4e97f
- 4D ronda 1 — 68c4e97f: helper buscado (`ci::lineas_de_resumen`, `ci::repetidas`, sin doble de `Plataforma` en el crate: lectura inyectada como funcion), usos buscados (`leer_ci_tarea` eliminado, sin otros usos), criterios 1-2 citados, 2 tests mutados (`rama_compartida_se_lee_una_vez`, `repo_sin_dato_si_no_hay_pr_o_falla_una_rama`).

## Resultado

**Implementado (F8-1, parte c).** Modulo puro `metricas/ci.rs` (parseo de linea F5-2 y `repetidas`), puerto `Plataforma::verificacion_de_rama` (default no-soportada; GitHub: PR `state=all`, commits, summaries verdes `verificacion`/Actions), `fuente::filas` devuelve rama en paralelo, `metricas::orden` tabla/JSON `ci` con `nota_task_403`. Sin token la tabla local sigue y la nota se imprime.

**Criterios.** C1: tests `repetidas_si_el_par_tiene_dos_ejecutadas`, `el_repo_no_suma_las_tareas`, `github_lee_el_resumen_de_verificacion`. C2: `orden_metricas_uso_y_json` afirma nota con `.estado/verificar-selectiva.txt` y ausencia de `minutos=15`.

**Revision.** Ronda 1 (rust-wasm-reviewer): IMP-1 las tareas de un lote comparten rama y se leia una vez por tarea, inflando la cifra por repo y repitiendo llamadas; MEN-1 el repo daba 0 sin dato; MEN-2 sin test de la orquestacion. Los tres corregidos en 68c4e97f (`ci_de_proyecto` lee cada rama una vez, repo `—` si falla alguna lectura o no hay PR, lectura inyectada y probada con un doble). Ronda 2 acotada: aprobada sin hallazgos nuevos. Nada quedo sin corregir.

**No incluido.** Minutos de reloj de Actions (`started_at`/`completed_at`); lectura del artefacto GitLab.

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 357 min
- Paso de la hora: 357 min reales frente a 60 estimados
- Cierre (finish): 937 s, de 2026-12-07T23:28:51Z a 2026-12-07T23:44:28Z
