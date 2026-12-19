---
formato: 2
id: "TASK-087c"
titulo: "--reanudar y reconciliacion (parte c de TASK-087)"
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
tokens_diseno: 514137
tokens_implementacion: 13619760
tokens_revision: 3156070
creado: "2026-12-01"
actualizado: "2026-12-01"
dependencias: ["TASK-087b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-087 (F4-8 Fallos, presupuesto, reanudacion e informe del lote), partes TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e en la rama feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in.

Un lote parado solo sigue con `--reanudar`, sin repetir integradas ni apartadas, y un merge sin anotar en el diario se reconcilia.

## Criterios de aceptacion
- [x] Una `parada` sin `reanudado` detras no avanza sin `--reanudar` y borra el progreso huerfano
- [x] `--reanudar` anota `reanudado`, sigue sin repetir integradas ni apartadas y reescribe el progreso
- [x] Un merge con el trailer de una tarea del lote y segundo padre igual a la punta de su rama en `origin`, ausente del diario, se anota `integrada` con `motivo: reconciliada`; cualquier otro sigue siendo `lote-con-commits-ajenos`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T10:58:24Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T11:02:23Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T11:02:25Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T11:28:47Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T12:23:39Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T11:02:22Z | diseno | agente:a551df0d52686b70f | 20 | 79427 | 419100 | 15590 | 16 | 514137 | - | - |
| 2026-12-01T11:28:45Z | implementacion | agente:abef1f52d0015fc9e | 134 | 211916 | 11149460 | 55346 | 17 | 11416856 | - | - |
| 2026-12-01T11:28:47Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 10 | 10977 | 2189223 | 2694 | 0 | 2202904 | - | - |
| 2026-12-01T11:50:20Z | revision | agente:a0557285d12e8014d | 48 | 149223 | 2988554 | 18245 | 3 | 3156070 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — df49a35d
- 4D — df49a35d: helper buscado (punta en origin extraida a Lote::punta_de, patron rev().find de pr_final, Lote::parar y que_progreso para borrar), usos buscados (punta_de en integrar y reconciliacion; Anotar solo en lote/mod.rs), criterios citados (C1-C3), 4 tests mutados

## Resultado

**Implementado (F4-8, parte c del troceo aceptado por Carlos).** Puerta de parada: con una `parada` sin `reanudado` detras (`Diario::parada_pendiente`), `tc2 lote` para con `motivo=parado parada=<motivo>`, no anota nada y borra el progreso huerfano (via `Lote::parar` y `que_progreso`); la puerta va tras la guarda del manifiesto y antes de recorrer el primer padre. `--reanudar` anota `reanudado` y sigue en la misma llamada (`reanudado=si`), sin repetir integradas ni apartadas, y reescribe el progreso; sin parada pendiente da el paso normal (D-c2). `Anotar` compara `parada` y `reanudado` con el ultimo evento de cualquiera de las dos clases (D-c3), para no perder una parada repetida. Reconciliacion: `primer_padre::integradas` recibe `punta_de` y acepta un merge de una tarea del lote sin `integrada` en el diario si su segundo padre es la punta de su rama en `origin`; se anota `integrada` con `motivo: reconciliada`. `Lote::punta_de` extraida y compartida con `integrar`. Solo las paradas `Efecto::Parar` exigen `--reanudar` (D-c1).

**Criterios.** C1: `parado_no_avanza_sin_reanudar` (cierra el MEN-1 de TASK-087b: el diario tiene `parada`), `diario::tests::parada_pendiente`. C2: `reanudar_sin_repetir`, `anotar_parada_tras_reanudado`, `que_progreso_tras_cada_paso` y `pedido_y_guarda_de_persona` ampliados. C3: `merge_sin_diario_se_reconcilia`, `segundo_padre_distinto_de_origin_sigue_ajeno`, `corte_tras_merge_se_reconcilia`. 9 mutantes rojos en la revision.

**Revision (1 ronda, rust-wasm).** Aprobada con correcciones: MEN-1 (ningun test fija que la puerta va antes del recorrido del primer padre; mover el bloque daria `lote-con-commits-ajenos` en vez de `parado` en un lote parado con commit ajeno, sin perdida de datos) aceptado para la tarea de seguimiento de tests.

**Notas.** Un `?` que falle tras anotar `reanudado` deja el evento en el diario y la linea de error sin `reanudado=si` (benigno). `punta_de` mantiene el `unwrap_or_default()` de la rama que tenia `integrar`.

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 81 min
- Paso de la hora: 81 min reales frente a 60 estimados
- Cierre (finish): 1862 s, de 2026-12-01T11:52:37Z a 2026-12-01T12:23:39Z
