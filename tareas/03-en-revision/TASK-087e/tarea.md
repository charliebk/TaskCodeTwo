---
id: TASK-087e
titulo: "Informe del lote (parte e de TASK-087)"
tipo: feature
sprint: 4
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1007510
tokens_implementacion: 16889202
tokens_revision: null
creado: 2026-12-01
actualizado: 2026-12-01
dependencias: [TASK-087d]
---
## Objetivo

Parte e del troceo de TASK-087 (F4-8 Fallos, presupuesto, reanudacion e informe del lote), partes TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e en la rama feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in.

Informe puro del lote como cuerpo del PR final y con `tc2 lote --informe`.

## Criterios de aceptacion
- [ ] `lote::informe::informe` es pura y trae cabecera con recuentos, terminadas (rondas, PR/sha, tokens), apartadas (motivo y dependientes), las que no entraron, paradas, reanudaciones y reconciliadas, y totales de tokens y tiempo
- [ ] Es el cuerpo del PR final y `tc2 lote --informe` lo imprime sin dar paso
- [ ] El mismo diario con las mismas filas da el mismo texto

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T14:01:25Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T14:05:37Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T14:05:39Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T14:37:18Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T14:05:37Z | diseno | agente:acd61574b78eac9c2 | 38 | 67611 | 926969 | 12892 | 26 | 1007510 | - | - |
| 2026-12-01T14:37:15Z | implementacion | agente:a6541a30d82de0071 | 130 | 489403 | 12211066 | 70809 | 19 | 12771408 | - | - |
| 2026-12-01T14:37:18Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 16 | 16573 | 4098043 | 3162 | 1 | 4117794 | - | - |

## Autorrevision

- rust-wasm-reviewer — 38f1be67
- 4D — 38f1be67: helper buscado (lista de revision/ extraida a informes_de, suma de fases a Fila::tokens_total, constantes DEPENDE_DE_APARTADA y RECONCILIADA), usos buscados (informes_de en fuente::filas y filas_del_lote; tokens_total en gasto_del_lote e informe), criterios citados (C1-C3), 11 tests mutados
