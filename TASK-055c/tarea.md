---
formato: 2
id: "TASK-055c"
titulo: "finish exige Regla 4D en el ultimo informe de revision (parte c de TASK-055)"
tipo: "feature"
sprint: 7
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1464199
tokens_implementacion: 10627731
tokens_revision: 943592
creado: "2026-12-02"
actualizado: "2026-12-02"
dependencias: ["TASK-055b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-055 (F7-2 Resultado obligatorio en cada tarea), partes TASK-055a, TASK-055b, TASK-055c en la rama feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea.

Entrega: `Terminar` (y `tc2 finish`) rechaza una tarea cuyo ultimo informe de revision guardado no trae `## Regla 4D` completa, leyendo los informes de la rama de estado.

## Criterios de aceptacion
- [x] Sin `TASK-NNN/revision/revision-ia-*.json` en la rama de estado, `tc2 finish` sale `rechazada motivo=regla-4d-sin-informe`, sin merge (test unitario en `crates/tc2/src/ciclo/operacion.rs` y de integracion en `crates/tc2/tests/terminar.rs`)
- [x] Si el informe de la ronda mas alta no tiene `## Regla 4D` o le falta alguna D, sale `rechazada motivo=regla-4d-sin-seccion`; si una ronda anterior no la tiene pero la ultima si, pasa (test con dos informes cuyos sha12 van en orden contrario a sus rondas)
- [x] Repetir `tc2 review` republica el `.md` con la seccion (test sobre `GuardarRevision::aplicar` con un `.md` antiguo)
- [x] `cargo xtask verificar --perfil rapida` en verde

## Resultado

- Hecho: `Terminar::aplicar` (y `tc2 finish`, en seco antes de conectar) rechaza una tarea `en-revision` sin informe de revision guardado (`regla-4d-sin-informe`) o cuyo informe de la ronda mas alta (todos los empatados) no trae `## Regla 4D` completa (`regla-4d-sin-seccion`); los dos rechazos llevan `arreglo=tc2 review TASK-NNN`. Lector `informes_de_ultima_ronda` y ruta unica `fn ruta` en `crates/tc2/src/revision/guardar.rs` (con `ficheros()` para escribir); textos `REGLA_4D_SIN_INFORME` y `REGLA_4D_SIN_SECCION` (es/en) en el catalogo `ciclo`. Ya terminada sigue en `sin-cambios` sin leer informes.
- Evidencia: tests `terminar_exige_regla_4d`, `ultima_ronda_por_ronda_no_por_nombre`, `aplicar_republica_md_antiguo` y `finish_sin_informe_rechaza_sin_merge`; `cargo xtask verificar --perfil rapida` en verde; 11 mutantes del implementador y 7 del revisor, todos en rojo.
- Decision (opcion recomendada, consigna de la cadena del H7): con una sola ronda no hay informe guardado y `finish` falla en cerrado; se arregla relanzando `tc2 review TASK-NNN`, que lee el check terminado y lo guarda.
- Para Carlos: `tc2 finish` depende del revisor IA en CI (puerta `revision-ia` y `plataforma.revisor_id`) desde TASK-054b; en un repo sin API de Anthropic no se puede cerrar con `tc2 finish`. Es previo a esta parte; tenerlo en cuenta para el piloto (TASK-069).
- Revision ronda 1: aprobada. Aceptado sin corregir: MEN-1 (un JSON ilegible en la ronda mas alta no cuenta y `finish` cae a una ronda anterior completa; la puerta `revision-ia` del head sigue en `finish`).

## Autorrevision

- rust-wasm-reviewer — 5f426cd5
- 4D — 5f426cd5: helper buscado (Estado::rutas/leer_varios, InformeTarea::nuevo/markdown, regla_4d_completa, Fallo::de_tarea, catalogo ciclo, con_dueno/con_arreglo, CARPETA, GuardarRevision como escritor real en el test de integracion, EnMemoria y estado::prueba); usos buscados (Terminar::nueva, terminar_en y terminar::orden en todo el repo: los dos unitarios y tests/terminar.rs, ajustados; la ruta del informe queda en una sola fn ruta); criterios citados (C1 a C5 de la parte c); 11 tests mutados, los 11 en rojo
- Divergencias: el `arreglo=tc2 review <id>` se anade en finish solo para los dos motivos (con_arreglo solo conoce formato-1), como revision/mod.rs:256; `ruta_md` sustituida por `ficheros()` compartida por aplicar y los tests; el test de integracion guarda el informe con la transaccion GuardarRevision.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T05:47:33Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T05:53:05Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T05:53:06Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T06:34:22Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T07:08:31Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T05:53:04Z | diseno | agente:a0aab223fa0a403b6 | 52 | 81615 | 1365089 | 17443 | 30 | 1464199 | - | - |
| 2026-12-02T06:34:22Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 18 | 19616 | 4048883 | 4714 | 0 | 4073231 | - | - |
| 2026-12-02T06:34:22Z | implementacion | agente:a81aea466c34713e2 | 94 | 175265 | 6339529 | 39612 | 5 | 6554500 | - | - |
| 2026-12-02T06:41:28Z | revision | agente:a4f4f8369a1cecf62 | 18 | 115403 | 819997 | 8174 | 3 | 943592 | 1 | rust-wasm-reviewer |

## Duracion

- Estimada: 80 min
- Real (de la rama abierta al cierre con merge, sin pausas): 75 min
- Paso de la hora: 75 min reales frente a 80 estimados
- Cierre (finish): 1615 s, de 2026-12-02T06:41:36Z a 2026-12-02T07:08:31Z
