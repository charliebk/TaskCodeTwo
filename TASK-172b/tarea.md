---
formato: 2
id: "TASK-172b"
titulo: "coste al parar (parte b de TASK-172)"
tipo: "feature"
sprint: 3
etiquetas: []
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-172-f3-14-parar-una-tarea-guardando-todos-su"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2190611
tokens_implementacion: 21664378
tokens_revision: 6414633
creado: "2026-12-01"
actualizado: "2026-12-01"
dependencias: ["TASK-172a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-172 (F3-14 Parar una tarea guardando todos sus datos), partes TASK-172a, TASK-172b en la rama feature/task-172-f3-14-parar-una-tarea-guardando-todos-su.

Objetivo: operacion `RegistrarCoste` en la transaccion, con su fuente, y `pausa` la compone.

## Criterios de aceptacion
- [x] Parar registra el coste acumulado en `## Coste` y `reanudar` lo muestra (test)
- [x] Repetir la pausa o volver a ejecutar la pendiente no duplica el coste (test)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T18:29:16Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T18:55:11Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T18:55:12Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T19:23:25Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T20:03:42Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T18:55:10Z | diseno | agente:a0f31fe73d8fa5ef4,a4cf20d5d034909d5,a9ca6be219600a43b | 82 | 194429 | 1961457 | 34643 | 63 | 2190611 | - | - |
| 2026-12-01T19:23:24Z | implementacion | agente:a82bdfc0ac234748d | 156 | 302829 | 16938406 | 96701 | 8 | 17338092 | - | - |
| 2026-12-01T19:23:25Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 12 | 10708 | 4312128 | 3438 | 0 | 4326286 | - | - |
| 2026-12-01T19:36:32Z | revision | agente:a2c189eda326ebe69 | 80 | 207603 | 6175990 | 30960 | 8 | 6414633 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 77eb3cd6
- 4D — 77eb3cd6: helper buscado (anadir_transicion extraido a anadir_fila, tabla_md::tabla, Fila::tokens_total, FASES_TOKENS), usos buscados (lector de ## Coste unico en Cuerpo::costes y real.rs migrado; Pausar ampliada sin operacion nueva), criterios citados (C1, C2), 5 tests mutados

## Resultado

**Implementado (F3-14, parte b del troceo; cierra TASK-172).** `tc2 pausa TASK-NNN --sesion <id>` mide lo que gasto la sesion de Claude mientras la tarea estaba en curso (ventanas start→review, filtro de `gitBranch` y `cwd`, dedup por `message.id`: la misma medida que la 0.16) leyendo su transcripcion (`~/.claude/projects/<slug>/<id>.jsonl` o `CLAUDE_CONFIG_DIR`). La cifra acumulada viaja en la anotacion de la pausa y, al aplicar, se resta lo ya anotado para esa sesion: la primera fila es `sesion:<id>`, las siguientes `sesion:dif:<id>`, en la tabla de 11 columnas de la 0.16 y en el mismo cambio que `tokens_implementacion`. Repetir la pausa o re-ejecutar la pendiente no duplica; una pendiente sin cifra no vuelve a medir. La pausa nunca se bloquea por el coste: la linea dice `coste-sumado=`, `coste-no-medido=<motivo>` o `coste-no-registrado=<motivo>`. `tc2 reanudar` muestra `coste=<suma de tokens_*>`. Lector unico `Cuerpo::costes()` (sobre `tabla_md`), `anadir_fila` compartido con Transiciones y `estimacion/real.rs` migrado. Quien llama pasa `--sesion "$CLAUDE_CODE_SESSION_ID"`.

**Criterios.** C1: `primera_fila_y_tokens_de_la_fase`, `filtro_de_lineas_como_la_016`, `pausa_con_coste_resta_lo_ya_anotado`, `tests/ciclo.rs::c22`. C2: `repetir_resta_lo_ya_anotado`, `pendiente_con_coste_no_duplica`, `c22` (repetir da `coste-sumado=0`, «ya en pausa» con mas uso da `dif:`). Paridad comprobada ejecutando la 0.16 (plugin 0.20.0) sobre las filas que escribe tc2: las lee, no las marca como repetidas y su volcado no duplica.

**Revision (1 ronda, rust-wasm).** Aprobada con correcciones, 14 mutantes rojos; 2 MENOR aceptados: MEN-1 `transcripcion.rs` repite «ruta dentro de ruta» con la semantica de `path.relative` de la 0.16 (distinta de `git::misma_ruta`); MEN-2 `Cuerpo::costes()` no exige 9 u 11 celdas ni salta bloques de codigo (solo filas editadas a mano).

**Desviaciones y limites.** La fase es siempre `implementacion` (la ventana start→review); en `en-diseno` sale `coste-no-medido=sin-ventana`. Varias transcripciones con el mismo id: `sesion-ambigua` (la 0.16 toma la primera). Fuera de alcance: subagentes (`agente:`), conteo de `lecturas` y `--tokens` manual. tc2 escribe `## Coste` en la rama de estado y `taskctl` en la carpeta de la tarea: no registrar la misma sesion con los dos durante el relevo.

## Duracion

- Estimada: 120 min
- Real (de la rama abierta al cierre con merge, sin pausas): 69 min
- Paso de la hora: 69 min reales frente a 120 estimados
- Cierre (finish): 1629 s, de 2026-12-01T19:36:33Z a 2026-12-01T20:03:42Z
