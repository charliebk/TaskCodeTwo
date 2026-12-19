---
formato: 2
id: "TASK-170a"
titulo: "reutilizacion obligatoria en approve (parte a de TASK-170)"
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
tokens_diseno: 4307513
tokens_implementacion: 12489203
tokens_revision: 3095654
creado: "2026-11-26"
actualizado: "2026-12-02"
dependencias: ["TASK-055a", "TASK-055b", "TASK-055c"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-170 (F7-5 Regla 4D preventiva en todo el ciclo del plugin), partes TASK-170a, TASK-170b, TASK-170c en la rama feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl.

Entrega: la plantilla `plan_final` y `que_trae` (plan/plantillas.rs:363 y :289) llevan `## Reutilizacion (Regla 4D)`; `aprobable` rechaza un plan sin ella o con ella vacia; `es_esqueleto` reconoce las dos plantillas; las instrucciones de la skill obligan a buscar el helper antes de crear uno y prohiben copiar con pequenas diferencias.

Objetivo de la tarea entera:

> Que todo el codigo y todos los procesos (scripts, workflows, config) que se generen o revisen con el plugin TaskCodeTwo cumplan la Regla 4D por construccion: sin Duplicacion, sin Desviacion del objetivo, sin Diluvio y sin Disfraz. La 4D deja de ser una auditoria a posteriori y entra en cada fase: plan, implementacion, autorrevision, revision por pares y cierre. Complementa TASK-055 (seccion Regla 4D del informe de revision exigida en finish) sin repetirla. Origen: segunda auditoria 4D (docs/auditoria-4d-2026-11-25.md, 114 hallazgos, varios introducidos por las propias correcciones).

## Criterios de aceptacion

- [x] `approve` de un plan sin la seccion, o con ella vacia, da `plan-sin-reutilizacion-4d` y no escribe nada
- [x] quitar la comprobacion pone el test en rojo
- [x] el esqueleto viejo y el nuevo se reconocen como esqueleto
- [x] el texto de la skill pide buscar todos los usos antes de crear, y su test de `include_str!` sigue en verde
- [x] `cargo xtask verificar --perfil rapida` en verde

## Resultado

- Hecho: `tc2 approve` (y `approve --hito`) rechaza `plan-sin-reutilizacion-4d` un plan sin `## Reutilizacion (Regla 4D)` o con ella vacia o con solo el hueco, sin escribir nada; la plantilla `plan_final` y `que_trae` la llevan; `es_esqueleto` reconoce el esqueleto viejo y el nuevo (`crates/tc2/src/plan/aprobar.rs`, `plantillas.rs`); `Cuerpo::seccion_rellena` generaliza `resultado_relleno`; la skill `auto` pide buscar todos los usos y el helper antes de crear y prohibe copiar con pequenas diferencias.
- Evidencia: `approve_exige_la_reutilizacion_4d`, `esqueleto_viejo_y_nuevo`, E2E `un_plan_sin_reutilizacion_4d_no_se_aprueba`, test de la skill; tests afectados (`plan::`, `auto::`, `tarea::`, `tests/aprobar.rs`, `tests/plan.rs`, `tests/ciclo.rs`) en verde; la suite completa la pasa `finish` (recorte aprobado por Carlos). 5 mutantes del implementador y 5 del revisor en rojo.
- Revision ronda 1: aprobada por las dos revisoras. Aceptados sin corregir: Rust MEN-1 (la linea-hueco de taskctl 0.20 o una subcabecera sola cuentan como rellena) y calidad MEN-1/MEN-2 (el test de la skill no fija dos frases de la orden de reutilizar; frase repetida en la vineta). Tambien sin tocar: la lista de motivos de approve en la adenda de F1-4 no cita `plan-sin-reutilizacion-4d`.

## Autorrevision

- rust-wasm-reviewer — e3a242bb
- code-quality-reviewer — e3a242bb
- 4D — e3a242bb: helper buscado (Cuerpo::leer/seccion y resultado_relleno, generalizado a Cuerpo::seccion_rellena sin copiar; plan_final como unica fuente del esqueleto viejo y nuevo; Fallo::de_tarea y catalogo plan); usos buscados (aprobable, es_esqueleto, planes de prueba en tests/aprobar.rs y unitarios; resultado_relleno en tests/ciclo.rs); criterios citados (C1 a C4 de la parte a); 5 tests mutados, los 5 en rojo
- Divergencias: la seccion con hueco y texto real a la vez cuenta como sin rellenar (regla de ## Resultado); auto sigue dando el plan por listo solo con es_esqueleto (fuera de alcance). Verificacion: tests afectados y clippy (recorte aprobado por Carlos); la suite completa la pasa finish.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T18:41:19Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T18:56:22Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T18:56:24Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T19:12:00Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T19:51:31Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T18:55:54Z | diseno | agente:a988aa280a06cd02e,a3d5290cc5df4dc1e,ae1c6cf9251749ceb | 150 | 218596 | 4038842 | 49925 | 111 | 4307513 | - | - |
| 2026-12-02T19:12:00Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 10 | 10198 | 3932374 | 4135 | 0 | 3946717 | - | - |
| 2026-12-02T19:12:00Z | implementacion | agente:a3273a91d12ff3ccb | 116 | 183382 | 8328367 | 30621 | 12 | 8542486 | - | - |
| 2026-12-02T19:20:18Z | revision | agente:a10d49e31572b51bf | 44 | 130543 | 2422183 | 13024 | 5 | 2565794 | 1 | rust-wasm-reviewer |
| 2026-12-02T19:20:18Z | revision | agente:a1196f82505aa882d | 12 | 93885 | 431863 | 4100 | 3 | 529860 | 1 | code-quality-reviewer |

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 55 min
- Cierre (finish): 1870 s, de 2026-12-02T19:20:21Z a 2026-12-02T19:51:31Z
