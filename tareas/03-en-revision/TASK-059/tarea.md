---
id: TASK-059
titulo: "F8-2 Presupuesto de tokens por carril con desglose"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-059-f8-2-presupuesto-de-tokens-por-carril-co
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: 8000
creado: 2026-11-14
actualizado: 2026-12-06
dependencias: [TASK-058a]
---
## Objetivo

Presupuesto de tokens por carril con desglose (diseño, implementación, revisión, verificación, operaciones Git)

Tarea F8-2 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F8-1.

## Criterios de aceptacion
- [ ] Cuadra con la transcripción
- [ ] Cumple lo que pide la tarea F8-2 del plan y los requisitos que cita

## Autorrevision

- 4D — c6085a60: helper buscado (`FASES_TOKENS`, `Coste::aplicar_a`, `politica_carriles`, `lote.presupuesto_tokens` no reutilizado como desglose), usos buscados (metricas/fila/agregado, coste, carril, lote/informe, tests/metricas), criterios citados (F8-2 desglose 5 fases + presupuesto por carril; cuadra con transcripcion via `sin-fuente` y pausa existente), tests mutados: `fila_cinco_fases_y_total`, `presupuesto_tokens_del_carril`, `anotar_operaciones_git_suma_bytes`, `dictamen`/`sin_gasto_cuenta_cero`.
- rust-wasm-reviewer — fb55fbb4
- code-quality-reviewer — fb55fbb4
- 4D ronda 2 — aa1f8168: usos buscados (`dictamen`, `SIN_FUENTE`, `anotar_operaciones_git`, `tope_tokens_mas_estricto`), tests mutados: `sin_gasto_es_sin_fuente`, `motivo_sin_fuente_mapea_host_sin_usage`, `pausa_anota_operaciones_git_por_bytes`, `bytes_stdout_cuenta_linea_y_newline`, `dictamen_presupuesto_tokens_en_politica`, `c9`/`c22` ciclo.
- rust-wasm-reviewer — aa1f8168
- code-quality-reviewer — aa1f8168
- 4D ronda 3 — da91d036+b5e54e9a: usos buscados (`motivo_sin_fuente`, `ops_de`, `anotacion`/`desde_anotacion` de pausa), tests mutados: `motivo_sin_fuente_mapea_host_sin_usage`, `anotacion_conserva_operaciones_git`, `c22` ciclo.
- rust-wasm-reviewer — b5e54e9a

## Rondas extra

- Ronda 3: persona (cadena automatica «corrige todo»): IMP-1 e IMP-3 de la ronda 2 son fallos reales del cableado F8-2; una ronda mas cierra sin aceptar abiertos ni redisenar.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-05T12:06:19Z | plan | automatico | persona | 0.20.0 |
| 2026-12-05T12:09:02Z | approve | automatico | persona | 0.20.0 |
| 2026-12-05T12:09:13Z | start | automatico | persona | 0.20.0 |
| 2026-12-05T17:22:01Z | review | automatico | persona | 0.20.0 |
| 2026-12-06T10:08:31Z | review | automatico | persona | 0.20.0 |
| 2026-12-06T16:12:28Z | review | automatico | persona | 0.20.0 |

## Revisores no relanzados

- ronda 2: code-quality-reviewer - solo tenia hallazgos MENOR pendientes y la correccion no toca sus ficheros

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-06T11:57:39Z | revision | manual | - | - | - | - | - | 8000 | - | - |
