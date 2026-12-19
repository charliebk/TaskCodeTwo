---
formato: 2
id: "TASK-170b"
titulo: "autorrevision 4D exigida en review y Disfraz mas estricto (parte b de TASK-170)"
tipo: "feature"
sprint: 7
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2418635
tokens_implementacion: 13913793
tokens_revision: 18986402
creado: "2026-12-02"
actualizado: "2026-12-02"
dependencias: ["TASK-170a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-170 (F7-5 Regla 4D preventiva en todo el ciclo del plugin), partes TASK-170a, TASK-170b, TASK-170c en la rama feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl.

Entrega: `Revisar::aplicar` lee `- 4D — <sha>: ... N tests mutados` (sha de la rama, N leido, N=0 valido), solo para tareas aprobadas con la version nueva; la ficha Disfraz suma tests que no comprueban, comentarios que prometen y stubs; `validar_uno` rechaza duplicacion o disfraz por debajo de IMPORTANTE.

## Criterios de aceptacion
- [x] `review` sin la linea, o con un sha que no es de la rama, rechaza con su motivo
- [x] una tarea aprobada con una version anterior no se bloquea
- [x] una duplicacion declarada MENOR se rechaza con un motivo nuevo en `MOTIVOS`
- [x] adenda a la ADR F1-9 escrita
- [x] `cargo xtask verificar --perfil rapida` en verde

## Resultado

- Hecho: `tc2 review` exige en `## Autorrevision` la linea `- 4D — <sha>: ... N tests mutados` (tambien `- 4D ronda K —`, `- 4D menores —`, singular `1 test mutado`, N entero sin signo, 0 vale) para tareas cuya ultima fila `approve` sea >= 2.0.0 (`AUTORREVISION_4D_DESDE`; las aprobadas con taskctl 0.x o tc2 0.0.0 no se bloquean): sin ella `sin-autorrevision-4d`; con un sha que no es de la rama o es de la base, `autorrevision-4d-fuera-de-rama`, antes del push. `git::contiene` sacado de `ciclo` y comun. La ficha Disfraz nombra tests que no comprueban, comentarios que prometen y stubs; `validar_uno` rechaza `severidad-bajo-minimo-4d` (en MOTIVOS, esquema y prompt; `hallazgos::VERSION` sin subir). Adenda en F1-9.
- Nota: la puerta queda dormida hasta publicar la 2.0.0. En tc2 no hay orden que escriba `## Autorrevision` en la rama de estado: hay que resolverlo antes de la 2.0.0 (seguimiento).
- Evidencia: tests `review_exige_la_autorrevision_4d`, `aprobada_antes_del_umbral_no_se_bloquea`, `autorrevision_4d_toma_la_ultima_linea`, `autorrevision_4d_lee_las_formas_reales`, `contiene_el_sha_de_la_rama_y_no_el_de_la_base`, `severidad_bajo_minimo_4d_se_rechaza`; las 143 lineas 4D reales del repo pasadas por el lector (89 con la forma de la adenda, todas leidas); las dos revisoras de la ronda 2 pasaron la suite completa en sus clones en verde; 13 + 3 mutantes en rojo.
- Revision: ronda 1 cambios-solicitados (Rust IMP-1: no aceptaba el singular; corregido) y aprobada (calidad); corregidos tambien MEN-1 Rust (`menores`) y MEN-2 calidad (N con signo o decimal). Aceptados sin corregir: MEN-2 Rust (mutantes supervivientes en la ultima fila approve, limite de 7 cifras, existencia de la referencia), MEN-1 y MEN-3 calidad (F1-9 :278/:445 y RF-22 sin remitir a la adenda; orden de motivos de docs/ci/revision-ia.md, previo) y los MENOR de la ronda 2 (singular en la prosa antes de la N; la adenda dice «detras de un espacio» pero se acepta N tras los dos puntos).

## Autorrevision

- rust-wasm-reviewer — 5f2e4ad0
- code-quality-reviewer — 5f2e4ad0
- 4D — 5f2e4ad0: helper buscado (commit_de + es_ancestro sacados de commit_disponible a git::contiene, usado por ciclo y review; Cuerpo::seccion y transiciones; distribucion::comparar y hex_minuscula publico; Regla4d::ficha().severidad_minima; md() y estado::prueba); usos buscados (todas las fixtures con fila approve: ninguna >= 2.0.0; regla_4d_desconocida_se_rechaza ajustado; docs/ci/revision-ia.md con el motivo); criterios citados (C1 a C7 de la parte b); 13 tests mutados, los 13 en rojo
- Divergencias: el lector exige literalmente «tests mutados» («1 test mutado» da Err); caso disfraz CRITICO anadido para que la mutacion == muera; motivo nuevo tambien en docs/ci/revision-ia.md. Verificacion: tests afectados y clippy (recorte); la suite completa la pasa finish.

- rust-wasm-reviewer — 821c56d1
- code-quality-reviewer — 821c56d1
- 4D ronda 1 — 821c56d1: usos buscados (las 143 lineas 4D reales de tareas/*/*/tarea.md pasadas por el lector; adenda de F1-9); 3 tests mutados (sin singular, sin menores, sin guarda del signo), los 3 en rojo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T19:51:49Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T20:00:24Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T20:00:25Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T20:17:07Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T20:31:38Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T22:15:56Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T20:00:23Z | diseno | agente:ac803c2e8bfc7eb86 | 78 | 90942 | 2300494 | 27121 | 59 | 2418635 | - | - |
| 2026-12-02T20:17:07Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 10 | 15215 | 4126258 | 3720 | 0 | 4145203 | - | - |
| 2026-12-02T20:17:07Z | implementacion | agente:a24c651d3cc363c31 | 140 | 182816 | 9547233 | 38401 | 11 | 9768590 | - | - |
| 2026-12-02T20:25:39Z | revision | agente:a5784fda4b10f38f5 | 36 | 133530 | 2000378 | 14345 | 2 | 2148289 | 1 | rust-wasm-reviewer |
| 2026-12-02T20:25:39Z | revision | agente:a666dd97c0d19b4a3 | 18 | 111170 | 786868 | 5865 | 2 | 903921 | 1 | code-quality-reviewer |
| 2026-12-02T21:41:03Z | revision | agente:ad374815825a00f65 | 68 | 146398 | 4064777 | 30457 | 5 | 4241700 | 2 | rust-wasm-reviewer |
| 2026-12-02T21:41:03Z | revision | agente:a130bb2594ee80760 | 154 | 153705 | 11487073 | 51560 | 8 | 11692492 | 2 | code-quality-reviewer |

## Duracion

- Estimada: 80 min
- Real (de la rama abierta al cierre con merge, sin pausas): 136 min
- Paso de la hora: 136 min reales frente a 80 estimados
- Cierre (finish): 2090 s, de 2026-12-02T21:41:06Z a 2026-12-02T22:15:56Z
