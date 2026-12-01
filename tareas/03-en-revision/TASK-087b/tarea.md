---
id: TASK-087b
titulo: "Apartar en cascada (parte b de TASK-087)"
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
tokens_diseno: 438510
tokens_implementacion: 7145576
tokens_revision: null
creado: 2026-12-01
actualizado: 2026-12-01
dependencias: [TASK-087a]
---
## Objetivo

Parte b del troceo de TASK-087 (F4-8 Fallos, presupuesto, reanudacion e informe del lote), partes TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e en la rama feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in.

Una parada de tarea aparta la tarea y sus dependientes del lote y el lote sigue; lo que afecta a todo el lote sigue parando.

## Criterios de aceptacion
- [ ] Una parada de tarea anota `apartada` para la tarea y sus dependientes del lote (`depende-de-apartada`) y el lote sigue con la siguiente
- [ ] Lo que afecta a todo el lote (entorno, commits ajenos, rama ajena, manifiesto, fallo de plataforma) sigue parando
- [ ] Nunca se integra una apartada; con el resto integrado o apartado se abre el PR final, y sin ninguna integrada para con `nada-que-integrar`
- [ ] El progreso lista las apartadas del diario junto a las de `fuera`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T09:49:49Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T09:53:42Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T09:53:43Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T10:12:02Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T09:53:41Z | diseno | agente:ad33fda547efafdbb | 18 | 70215 | 352164 | 16113 | 12 | 438510 | - | - |
| 2026-12-01T10:11:59Z | implementacion | agente:a11cf1b1d0a153d11 | 74 | 184124 | 5281993 | 39101 | 11 | 5505292 | - | - |
| 2026-12-01T10:12:02Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 8 | 10873 | 1627146 | 2257 | 0 | 1640284 | - | - |

## Autorrevision

- rust-wasm-reviewer — 4c4a2d56
- 4D — 4c4a2d56: helper buscado (cierre transitivo en planificar extraido a arrastrar, filtro de_clase compartido), usos buscados (arrastrar en planificar y apartar_o_parar; Anotar solo en lote/mod.rs), criterios citados (C1-C4), 7 tests mutados
