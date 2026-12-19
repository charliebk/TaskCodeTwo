---
formato: 2
id: "TASK-058b"
titulo: "hallazgos por severidad y «a la primera» (parte b de TASK-058)"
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
tokens_diseno: 8000
tokens_implementacion: null
tokens_revision: 12000
creado: "2026-12-01"
actualizado: "2026-12-07"
dependencias: ["TASK-058a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-058 (F8-1 metricas: tiempo por fase, rondas, hallazgos, tokens y minutos), partes TASK-058a, TASK-058b, TASK-058c en la rama feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal.

~45 min: desde las tablas de `revision/informe-revision-*.md` de la 0.16 y las anotaciones del check `revision-ia` de la 2.0 (F6-5, ya en `hallazgos`). Reproduce el 0 % y el 4–5 %.

## Criterios de aceptacion
- [x] `tc2 metricas` da hallazgos por severidad y el porcentaje «a la primera» por version y repo, desde las tablas de informes de la 0.16 y las anotaciones del check `revision-ia` de la 2.0
- [x] Reproduce el 0 % de la 0.16 y el 4–5 % de la 0.14 de docs/auditoria/EFECTO-016-2026-11-13.md

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-07T00:41:34Z | plan | automatico | persona | 0.20.0 |
| 2026-12-07T00:44:15Z | approve | automatico | automatico | 0.20.0 |
| 2026-12-07T00:44:35Z | start | automatico | persona | 0.20.0 |
| 2026-12-07T14:01:07Z | review | automatico | persona | 0.22.0 |
| 2026-12-07T16:01:01Z | review | automatico | persona | 0.22.0 |
| 2026-12-07T16:45:07Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-07T00:44:01Z | diseno | manual | - | - | - | - | - | 8000 | - | - |
| 2026-12-07T16:04:42Z | revision | manual | - | - | - | - | - | 12000 | - | - |

## Autorrevision

- code-quality-reviewer — df19850c
- 4D — df19850c: helper buscado (`tabla_md::celdas`, `hallazgos::InformeTarea` / `AceptadoDe`, veredicto taskctl en `metricas/hallazgos.rs`), usos buscados (sin segundo parser de tablas ni `hallazgos::veredicto`), criterios 1-2 citados, 4 tests mutados (`resumir_016` sin clave revisor+id, `a_la_primera` sin veredicto, paridad `pctAprobadaPrimera`, fuente 2.0 solo nombres md).
- rust-wasm-reviewer — 4e40c6fe
- 4D ronda 1 — 3053ac4: usos buscados (`pct_aprobada_primera` / `con_revision`), 1 test mutado (`pct_a_la_primera_sobre_con_revision_no_n`).

## Resultado

**Implementado (F8-1, parte b).** Modulo puro `metricas/hallazgos.rs` (`leer_tabla_016`, `resumir_016` / `resumir_20`, veredictos fail-closed), extension de `Fila` (`hallazgos`, `veredicto_ronda1`, `a_la_primera`), `fuente::filas` lee blobs de `revision/`, `GrupoVersion` con `aprobadas_primera`, `pct_aprobada_primera`, hallazgos por severidad; tabla/JSON/i18n actualizados.

**Criterios.** C1: tests `resumir_016_cuenta_una_vez_por_revisor_id`, `a_la_primera_solo_ronda_1_aprobada`, `fuente_20_desde_informe_tarea`, `fila_20_desde_revision_ia`; `paridad_con_taskctl_metricas` ampliada (fixture existente). C2: `tc2 metricas --por-version --hasta 2026-11-13 --repo ToolsaWeb --repo OpenDockTrading` → 0.16.0 **0 % (0)** en ambos repos; 0.14.0 **4,8 %** (ToolsaWeb) y **3,8 %** (OpenDockTrading), dentro del 4–5 % de EFECTO.

**Revision.** Ronda 1 (`cambios-solicitados`): IMP-1 (paridad no detectaba divisor `n` vs `con_revision`; Origen plan) y MENOR-1 (rustdoc de `pct_aprobada_primera`). Correccion en `3053ac4e` (test `pct_a_la_primera_sobre_con_revision_no_n` + doc). Ronda 2 acotada: IMP-1 verificado corregido (mutacion del divisor pone el test en rojo); veredicto `aprobada con correcciones`. MENOR-1 ya corregido en el mismo commit.

**No incluido.** Origen de hallazgos (F8-6), informe de lote (TASK-087e sigue con placeholder), TASK-058c (minutos CI). Ampliacion del fixture JSON de paridad con valores no cero: no hecha; la red de mutacion queda en el test unitario de `agregado`.

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 961 min
- Paso de la hora: 961 min reales frente a 45 estimados
- Cierre (finish): 2420 s, de 2026-12-07T16:04:47Z a 2026-12-07T16:45:07Z
