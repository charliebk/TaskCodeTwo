---
formato: 2
id: "TASK-185a"
titulo: "`## Modelos` y la orden `tc2 modelos` (parte a de TASK-185)"
tipo: "feature"
sprint: 0
etiquetas: ["metricas", "coste"]
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-185-columna-modelo-en-coste-para-medir-el-mo"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 12631935
tokens_revision: 3434855
creado: "2026-12-09"
actualizado: "2026-12-10"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-185 (Columna modelo en ## Coste para medir el modelo usado), partes TASK-185a, TASK-185b en la rama feature/task-185-columna-modelo-en-coste-para-medir-el-mo.

Lectura y escritura de la seccion (puro), la orden que la rellena desde las transcripciones, el catalogo y las referencias. Cubre el criterio 1 y los tests de lectura con y sin la seccion del criterio 3. Unos 55 min.

Objetivo de la tarea entera:

> Que ## Coste registre el modelo realmente usado por cada agente (columna modelo) y que tc2 metricas --acierto mida con ese modelo en lugar del anotado en el plan, como se decidio en TASK-089a (seguimiento).

## Criterios de aceptacion

- [x] `## Modelos` (`| fuente | modelo |`) se lee por cabecera y se escribe sin reescribir filas; sin seccion o sin fila, el modelo queda sin dato, nunca inventado
- [x] `tc2 modelos TASK-NNN` anota el modelo de cada fuente de `## Coste` (agente o sesion) desde su transcripcion, nombra las que no encuentra y es idempotente
- [x] Tests de lectura con y sin la seccion y de la orden con transcripciones sinteticas

## Resultado

- Por decision de Carlos (2026-12-10), la tabla de 11 columnas de `## Coste` no cambia: el plugin descarta las filas de 12. En su lugar hay una seccion nueva, `## Modelos` (`| fuente | modelo |`, en `tarea/modelos.rs`):
  - se lee por cabecera, en cualquier orden de columnas;
  - solo anade filas, nunca las reescribe;
  - sin seccion o sin fila, el modelo queda «sin dato».
- Orden nueva, `tc2 modelos TASK-NNN` (`ciclo/modelos.rs`):
  - para cada fuente de `## Coste` sin modelo, lee su transcripcion de Claude Code (`transcripcion::ruta_de_agente` para los subagentes y `ruta_de_sesion` para las sesiones);
  - anota el modelo con mas tokens de salida (`transcripcion::modelo_de`, que comparte el parseo con `sumar_uso`);
  - las fuentes sin transcripcion salen en `sin-modelo=`, sin inventar nada;
  - es idempotente y funciona solo con la tarea abierta.
- La referencia `docs/referencia*.md` incluye la orden.

Revision (una ronda, aprobada por rust-wasm-reviewer y code-quality-reviewer):
- Sin CRITICOS ni IMPORTANTES.
- El revisor de Rust comprobo la orden con el binario real: idempotente, `## Coste` intacto e ids hostiles rechazados.
- MENORES:
  - MEN-1 (una tabla sin sus columnas no se toca) y MEN-2 (test de sesion con ruta): corregidos.
  - MEN-3 (test de integracion de la orden): aceptado.
  - MEN-4 (ids de Bedrock y Vertex con `:` quedan sin modelo): aceptado.
- El uso del modelo en `metricas --acierto` es la TASK-185b.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T12:42:43Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T12:43:59Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T12:44:01Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T13:33:24Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T14:27:14Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 0380bfc8
- code-quality-reviewer — 0380bfc8
- 4D — 0380bfc8: helper buscado (tabla_md, anadir_fila, ids_de_sesion de coste.rs, ruta_de_sesion, id_unico; el parseo de lineas de asistente de sumar_uso se comparte con modelo_de), usos buscados (lectores de ## Coste y de transcripciones), criterios citados (TASK-185a y decision de Carlos de seccion aparte), 7 tests mutados
- 4D menores — 78e09c08: helper buscado (anadir_modelos y leer_modelos, sin helpers nuevos), usos buscados (escrituras de ## Modelos y rutas de sesion), criterios citados (MEN-1 y MEN-2 de la ronda 1), 2 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T13:33:24Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 80 | 57576 | 12543838 | 30441 | 4 | 12631935 | - | - |
| 2026-12-10T14:00:02Z | revision | agente:ae31fe1d7cc7ffedf | 46 | 129500 | 2465410 | 17815 | 4 | 2612771 | 1 | rust-wasm-reviewer |
| 2026-12-10T14:00:02Z | revision | agente:a305a416a54c8fca0 | 20 | 90724 | 726975 | 4365 | 1 | 822084 | 1 | code-quality-reviewer |

## Verificacion ligera

- 2026-12-10T14:00:03Z: ronda 1; commit revisado 21dabab3899d494db25158ce74563bacc3053a7b; commit verificado 78e09c082672731ee6ba883fc9fd2bdeb07372a1; ficheros: crates/tc2/src/ciclo/modelos.rs, crates/tc2/src/tarea/modelos.rs; corregidos: MEN-1, MEN-2; pendientes: ninguno

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 103 min
- Paso de la hora: 103 min reales frente a 55 estimados
- Cierre (finish): 1608 s, de 2026-12-10T14:00:26Z a 2026-12-10T14:27:14Z
