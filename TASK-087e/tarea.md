---
formato: 2
id: "TASK-087e"
titulo: "Informe del lote (parte e de TASK-087)"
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
tokens_diseno: 1007510
tokens_implementacion: 16889202
tokens_revision: 6602968
creado: "2026-12-01"
actualizado: "2026-12-01"
dependencias: ["TASK-087d"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte e del troceo de TASK-087 (F4-8 Fallos, presupuesto, reanudacion e informe del lote), partes TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e en la rama feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in.

Informe puro del lote como cuerpo del PR final y con `tc2 lote --informe`.

## Criterios de aceptacion
- [x] `lote::informe::informe` es pura y trae cabecera con recuentos, terminadas (rondas, PR/sha, tokens), apartadas (motivo y dependientes), las que no entraron, paradas, reanudaciones y reconciliadas, y totales de tokens y tiempo
- [x] Es el cuerpo del PR final y `tc2 lote --informe` lo imprime sin dar paso
- [x] El mismo diario con las mismas filas da el mismo texto

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T14:01:25Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T14:05:37Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T14:05:39Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T14:37:18Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T15:23:08Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T14:05:37Z | diseno | agente:acd61574b78eac9c2 | 38 | 67611 | 926969 | 12892 | 26 | 1007510 | - | - |
| 2026-12-01T14:37:15Z | implementacion | agente:a6541a30d82de0071 | 130 | 489403 | 12211066 | 70809 | 19 | 12771408 | - | - |
| 2026-12-01T14:37:18Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 16 | 16573 | 4098043 | 3162 | 1 | 4117794 | - | - |
| 2026-12-01T14:51:36Z | revision | agente:a0dda07c5c610a0f6 | 86 | 181033 | 6400596 | 21253 | 22 | 6602968 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 38f1be67
- 4D — 38f1be67: helper buscado (lista de revision/ extraida a informes_de, suma de fases a Fila::tokens_total, constantes DEPENDE_DE_APARTADA y RECONCILIADA), usos buscados (informes_de en fuente::filas y filas_del_lote; tokens_total en gasto_del_lote e informe), criterios citados (C1-C3), 11 tests mutados

## Resultado

**Implementado (F4-8, parte e del troceo aceptado por Carlos; cierra TASK-087).** `lote::informe::informe(diario, fuera, filas)`, pura y sin reloj: cabecera con recuentos, Terminadas (rondas, PR, head integrado, tokens), Apartadas (con sus dependientes en cascada), No entraron, Paradas, Reanudaciones (incluidas las ampliaciones de presupuesto), Reconciliadas, Totales (tokens de las 3 fases y tiempo de `lanzado` al ultimo evento, sin descontar paradas) y cuatro lineas «no disponible» (hallazgos → TASK-058b, contra develop → F2-6, interferencias, `ajeno-aceptado`; D4). Es el cuerpo del PR final (`final_`, sobre una copia del diario con las reconciliadas de la misma llamada; revoca la Dc3 de TASK-087b, D-e1) y `tc2 lote --informe` lo imprime sin dar paso, sin escribir ni conectar y sin la guarda D2a (D-e2). Extraidos `metricas::fuente::informes_de` y `Fila::tokens_total`; constantes `DEPENDE_DE_APARTADA` y `RECONCILIADA`. Texto en español fijo (D-e3).

**Criterios.** C1: `secciones_y_cifras` (texto completo), `reconciliada_y_no_disponible`. C2: `tests/lote.rs::pr_final_lleva_informe`, `tests/lote.rs::informe_sin_dar_paso` (por el binario, con token de persona, diario intacto), `pedido_y_guarda_de_persona` ampliado. C3: `puro_e_idempotente`. 10 de 11 mutantes rojos en la implementacion.

**Revision (1 ronda, rust-wasm).** Aprobada con correcciones, 3 MENOR aceptados: MEN-1 el filtro `!n.contains('/')` de `informes_de` sin test (mutante equivalente: `ronda_de_informe` ya rechaza nombres con `/`; el plan suponia lo contrario); MEN-2 el rechazo `sin-diario` se construye en `lote/mod.rs` y en `diario.rs` con el mismo motivo y texto (sin incoherencia hoy; para la tarea de seguimiento); MEN-3 `--json --informe` da la linea sin el texto (patron de `estimar`, recogido en el plan).

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 77 min
- Paso de la hora: 77 min reales frente a 55 estimados
- Cierre (finish): 1881 s, de 2026-12-01T14:51:47Z a 2026-12-01T15:23:08Z
