---
formato: 2
id: "TASK-087a"
titulo: "Arrastres de TASK-086 y TASK-039 (parte a de TASK-087)"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1414923
tokens_implementacion: 7033423
tokens_revision: 1657158
creado: "2026-11-14"
actualizado: "2026-12-01"
dependencias: ["TASK-058a", "TASK-086"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-087 (F4-8 Fallos, presupuesto, reanudacion e informe del lote), partes TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e en la rama feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in.

Cierra los arrastres aceptados: `integrar_en_lote` comprueba la base exacta del lote y `base_de_leidas` falla cerrado ante una rama editada a mano.

Objetivo de la tarea entera:

> Fallos, presupuesto, `--reanudar` e informe del lote
>
> Tarea F4-8 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F4-7, F8-1.
>
> Contexto (Carlos, 2026-11-14, RR-18, imprescindible): hoy se hace por instrucción al agente («arrancar consecutivamente TASK-xxx a TASK-yyy, sin trocear y aceptando las recomendaciones en todas las preguntas») en ToolsaWeb, OpenDockTrading y TaskCode, para listas de documentación o programación que no necesitan revisión humana hasta el final, o para dejar trabajo por la noche. Diseño propuesto (P13 del plan): rama `lote/<nombre>` desde develop; cada tarea pasa sus puertas automáticas y se integra en la rama del lote (la siguiente ve el código de la anterior); al final un único PR del lote contra develop que aprueba la persona. Solo carriles permitidos; una tarea en rojo o con un CRÍTICO/IMPORTANTE sin resolver se aparta con sus dependientes y el lote sigue; nunca se integra nada en rojo. Presupuesto de tiempo y tokens; `--reanudar` sin repetir; informe de la mañana (terminadas, apartadas y por qué, hallazgos sin corregir, tokens, tiempo). Lo ejecuta el CLI de forma determinista, no el agente. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5 bis.

## Criterios de aceptacion

- [x] `integrar_en_lote(pr, sha, tarea, base)` rechaza un PR cuya base no sea exactamente `lote/<nombre>`, en GitHub, GitLab, el valor por defecto del trait y los dobles
- [x] `base_de_leidas` falla cerrado si el ID de la rama es de una tarea cuya `rama:` no coincide

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T08:48:36Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T08:56:12Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T08:56:13Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T09:10:34Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T09:49:31Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T08:55:50Z | diseno | agente:a02532b568a7b64ce | 34 | 109877 | 1283859 | 21153 | 26 | 1414923 | - | - |
| 2026-12-01T09:10:32Z | implementacion | agente:a2e752fe90f8bc18f | 88 | 144169 | 4964683 | 26476 | 6 | 5135416 | - | - |
| 2026-12-01T09:10:34Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 10 | 8091 | 1886879 | 3027 | 1 | 1898007 | - | - |
| 2026-12-01T09:17:07Z | revision | agente:abfdefe333c80cf74 | 30 | 123257 | 1526080 | 7791 | 3 | 1657158 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — d1bb8568
- 4D — d1bb8568: helper buscado (rama_de_lote_valida, base_de_lote, merge_con compartido), usos buscados (integrar_en_lote en github, gitlab, trait, dobles y lote; base_de_leidas en base_de_la_rama_actual), criterios citados (parte a: C1, C2), 2 tests mutados (prefijo, Ok(None))

## Resultado

**Implementado (F4-8, parte a del troceo aceptado por Carlos).** `integrar_en_lote(pr, sha, tarea, base)` en GitHub, GitLab, el valor por defecto del trait y los dobles: `base_de_lote` compara la base del PR con `lote/<nombre>` por igualdad exacta (antes solo el prefijo; MEN-2 de TASK-086) y una base pedida que no es una rama de lote valida da `uso motivo=base-invalida` sin llamar a la plataforma. `base_de_leidas` devuelve `SinBase::RamaEditada` cuando el ID de la rama es de una tarea cuya `rama:` no coincide (o no tiene), y `actualizar-rama` lo rechaza con `motivo=rama-editada` y un diagnostico que dice como arreglarlo, en vez de caer a develop (arrastre de TASK-039).

**Criterios.** C1: `integrar_en_lote_solo_contra_su_lote` en `tests/plataforma.rs` y `tests/plataforma_gitlab.rs` (mutante «solo prefijo» rojo en los dos). C2: `lib.rs::tests::base_de_leidas_rama_editada_falla_cerrado` (mutante `Ok(None)` rojo).

**Revision (1 ronda, rust-wasm).** Aprobada sin hallazgos. El candidato 4D (`integrar_en_lote` igual en GitHub y GitLab) es preexistente en develop. El caso de borde (tarea sin `rama:`) no afecta a `start`, que escribe `rama:` en `toma/operacion.rs`; solo rechaza una rama creada a mano para una tarea sin empezar.

**No corregido / para despues.** Ninguno.

## Duracion

- Estimada: 35 min
- Real (de la rama abierta al cierre con merge, sin pausas): 53 min
- Cierre (finish): 1943 s, de 2026-12-01T09:17:08Z a 2026-12-01T09:49:31Z
