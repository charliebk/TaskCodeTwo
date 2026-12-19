---
formato: 2
id: "TASK-054a"
titulo: "modelo de puertas y operacion Terminar (parte a de TASK-054)"
tipo: "feature"
sprint: 7
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-054-f7-1-finish-merge-en-develop-por-la-cola"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2552147
tokens_implementacion: 7006048
tokens_revision: 2852456
creado: "2026-11-14"
actualizado: "2026-12-02"
dependencias: ["TASK-018", "TASK-051"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-054 (F7-1 finish: merge en develop por la cola cuando pasan las puertas), partes TASK-054a, TASK-054b en la rama feature/task-054-f7-1-finish-merge-en-develop-por-la-cola.

`modelo_de_base` en `puertas.rs`, `terminar/operacion.rs` registrada en `desde_anotacion`, catalogo i18n. Tests T3 y T6. Sin plataforma ni orden: deja `terminada` escribible y probado.

Objetivo de la tarea entera:

> `finish`: merge en `develop` por la cola cuando pasan las puertas; tarea en estado «terminada» con su `## Resultado` y el roadmap actualizado (RR-06)
>
> Tarea F7-1 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F6-5, F2-3.

## Criterios de aceptacion

- [x] `puertas::modelo_de_base(GitHub, Some(id), "develop")` devuelve los checks `verificacion`, `revision-ia` y `carril` con su origen, y con `revisor_id` ausente devuelve `Err(["revision-ia"])` (test T3 en `crates/tc2/src/plataforma/puertas.rs`)
- [x] La operacion `Terminar` (`crates/tc2/src/terminar/operacion.rs`) pasa `en-revision` a `terminada` con fila de fase `finish`, da `sin-cambios` si ya esta `terminada` y rechaza `en-curso` y las tareas de otra persona (test T6)
- [x] `Terminar` deja el resto de `tarea.md`, incluido un `## Resultado` existente, byte a byte (test T6)
- [x] `cargo xtask verificar` (perfil rapida) en verde

## Resultado

- Hecho: operacion `Terminar` (`crates/tc2/src/ciclo/operacion.rs`, constante `TERMINAR = "finish"`), que pasa `en-revision` a `terminada` con la fila `finish` y conserva el resto del `tarea.md` byte a byte; reconstruible desde su anotacion `finish|TASK-NNN|<id>|<login>|<instante>` en `ciclo::desde_anotacion`. Helper puro `puertas::modelo_de_base` sobre `origenes_de`, extraido de `origenes` sin cambiar su contrato. Tests T6 (`terminar_solo_desde_en_revision`) y T3 (`modelo_de_la_base_para_finish`).
- Evidencia: `cargo xtask verificar --perfil rapida` en verde (commit 3f295ddf + autorrevision); 6 mutantes propios y 9 del revisor, todos en rojo.
- Divergencia con el plan: `Terminar` vive en `ciclo/operacion.rs` (reutiliza `Lanzada`) y no en `terminar/operacion.rs`; sin catalogo `terminar.rs` (se amplio `ciclo::DE_OTRA_PERSONA`). El criterio 2 citaba `terminar/operacion.rs`: se cumple en la ubicacion nueva.
- Revision (ronda 1, rust-wasm-reviewer): aprobada. MEN-1 aceptado y no corregido aqui: `modelo_de_base` busca la puerta por nombre y no por `objetivo`; una base llamada como una puerta sin checks (`tareas`, `ramas-de-tarea`, `tags-version`) daria un modelo vacio. Sin llamador en 054a; se corrige en TASK-054b, donde llega `tc2 finish`.

## Autorrevision

- rust-wasm-reviewer — 3f295ddf
- 4D — 3f295ddf: helper buscado (Lanzada, tarea_propia, por_estado, cambio_de_fase via Lanzada::escribir, origenes, modelo, checks_del_modelo); usos buscados (ModeloPuertas construido solo en revision::revision_ia; origenes extraido a origenes_de sin cambiar su contrato; catalogo de anotaciones ya cubierto por ciclo::desde_anotacion); criterios citados (C1 modelo_de_base, C2 y C3 Terminar); 6 tests mutados (admite en-curso, fase terminar, sin sin-cambios, checks de main, revisor forzado, base sin puerta abierta), los 6 en rojo
- Divergencia con el plan: Terminar vive en ciclo/operacion.rs y no en terminar/operacion.rs. Reutiliza Lanzada (tarea propia, escritura con fila, anotacion), como Descartar y Pausar; una operacion gemela de Revisar en un modulo nuevo duplicaba ese andamiaje (Regla 4D). Por lo mismo no hay catalogo i18n terminar.rs: el rechazo por otra persona usa ciclo::DE_OTRA_PERSONA, ampliado con «terminarla». El modulo terminar/ y su catalogo llegan con la orden en TASK-054b.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T23:05:05Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T23:12:49Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T23:13:01Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T23:51:17Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T00:31:16Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T23:11:50Z | diseno | agente:a30dee993fd7ac043 | 54 | 153942 | 2378696 | 19455 | 43 | 2552147 | - | - |
| 2026-12-01T23:51:17Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 72 | 54826 | 6933358 | 17792 | 1 | 7006048 | - | - |
| 2026-12-01T23:59:33Z | revision | agente:a9ebd86f7d9e1c479 | 50 | 134502 | 2706769 | 11135 | 5 | 2852456 | 1 | rust-wasm-reviewer |

## Duracion

- Estimada: 75 min
- Real (de la rama abierta al cierre con merge, sin pausas): 78 min
- Paso de la hora: 78 min reales frente a 75 estimados
- Cierre (finish): 1876 s, de 2026-12-02T00:00:00Z a 2026-12-02T00:31:16Z
