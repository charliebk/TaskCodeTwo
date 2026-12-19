---
formato: 2
id: "TASK-212d"
titulo: "recuperación (parte d de TASK-212)"
tipo: "feature"
sprint: 9
etiquetas: ["migracion", "cli"]
complejidad: "alta"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-212-actualizar-conserva-todo-y-demuestra-que"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2675657
tokens_implementacion: 34593599
tokens_revision: 3550190
creado: "2026-12-17"
actualizado: "2026-12-18"
dependencias: ["TASK-212c"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte d del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

`RecuperarLegado` por `transaccion`, con fusión, relectura, cerrojo y aborto si la ref cambió. Tests: los de C3.

El ensayo en la copia de Topoplanet (1200 tareas, 2400 claves) sale a una tarea propia por decision de Carlos (2026-12-18): `taskctl trocear` no admite trocear una parte.

## Criterios de aceptacion
- [x] En un proyecto ya migrado, `tc2 actualizar --desde <sha> --plan <hash>` anade bajo `legado:` solo las claves que faltan (fusion sobre el bloque leido, relectura antes del commit, un commit en `taskcodetwo/tareas` sin `--force`, aborto si la ref cambio) sin tocar el cuerpo posterior; repetirlo da 0 claves nuevas, con test de git real
- [x] Con una base equivocada (sin tareas 0.16, o que no es la base de esa migracion) se para con motivo y no escribe, con test

## Resultado

Implementado en 7565649c (`Tarea::anadir_legado`), 55c3f923 (origen de `--desde` compartido), 21c2758a (aborto estricto `exacta` en la transaccion), 7fd72be4 (`actualizar --simular/--plan --desde` recupera el legado), 789f56f3 (tests de git real, guarda de bytes, referencia es/en) y 8f0659c4 (un solo `plan_distinto`). `cargo fmt`, `cargo clippy --workspace --all-targets -D warnings` y `cargo xtask verificar --perfil rapida` en verde. El ensayo de Topoplanet esta en TASK-215 y el informe que ve la recuperacion en TASK-216 (decision de Carlos).

- C1: `migrar/recuperar.rs` nuevo. Origen por `legado::de_v1` sobre los bytes de `--desde`; `por_anadir` usa `Tarea::anadir_legado`, que solo anade las claves ausentes detras de las que hay y nunca pisa una existente. Relectura antes del commit (`intacta`): el `legado:` releido es el de antes mas las anadidas, y sin el bloque `legado:` el texto nuevo y el leido son iguales byte a byte; si no, `reescritura`. Para tambien con `no-utf8` e `ilegible`; una tarea que ya no esta sale `ausente` y no se crea. El hash lleva base, punta leida y cada tarea con sus claves y el sha256 del texto nuevo; `--simular` hace fetch y `--plan` exige el mismo hash (`plan-distinto`). Repetir da `sin-cambios ... claves-anadidas=0`. Escritura por `RecuperarLegado: Operacion` en `estado::transaccion` (`exige_red()=true`, `roadmap: None`), cerrojo solo de la transaccion, despachada antes de `planificar_orden`/`preparar_aplicacion` sin tocar el marcador. Aborto estricto con `Contexto::exacta` (el trait `Estado` no cambia): base distinta de la punta simulada da `rechazada motivo=ref-cambiada esperada= leida=` sin reintento, y sin procesar pendientes ajenas. `--desde` vale con `--simular` y `--plan`, no con `--config`, `--inventario` ni `--deshacer`; uso es/en y `docs/referencia*.md`.
- C2: antes de leer la rama de estado (sin fetch ni escritura): `desde` (no es commit), `sin-origen` (sin tareas 0.16, `RECUPERAR_SIN_TAREAS`) y `sin-migracion` (no es la base de esa migracion). La base vale por el trailer `Migrado-desde` (`informe::migracion`) o por ser el primer padre del commit `historia::ASUNTO_RAMA_FORMATO_2`.
- Tests nuevos: `tarea::modelo::tests::anadir_legado_solo_las_que_faltan`, `migrar::recuperar::tests::{sin_legado_quita_solo_el_bloque, intacta_relee_el_legado, por_anadir_para_antes_de_escribir}`; git real `recuperar_anade_solo_las_claves_que_faltan` (5 claves, padre = punta simulada, `diff-tree` exacto sin ROADMAP, textos exactos escritos a mano, `revision_codex` sin pisar, pendiente ajena intacta, repeticion en 0 sin mover el bare), `recuperar_con_la_ref_movida_aborta` (dos clones: `ref-cambiada`, bare en el SHA del otro clon; el segundo intento da `plan-distinto`) y `recuperar_con_base_equivocada_se_para` (`sin-origen`, `sin-migracion`, `desde`, con instantanea y `for-each-ref` iguales; base valida por el padre sin trailer). Cambia de expectativa: `migrar::tests::deshacer_excluyente` (`--simular --desde` y `--plan h --desde` pasan a validos).
- Mutaciones (12, cada una en rojo y restaurada): anadir aunque exista, `intacta` con `||`, sin relectura del `legado:`, sin parada no UTF-8, punta fuera del hash, sin `exacta`, pendientes ajenas con `exacta`, `es_base` acepta cualquiera, `es_base` solo por trailer, sin parada sin tareas, sin filtro de tareas sin claves, `--desde` con `--deshacer`.

Desviaciones: `--simular --desde` hace fetch de la rama de estado (escribe `refs/remotes`) para que el hash parta de la punta que vera la transaccion; la parada no UTF-8 busca U+FFFD (falso positivo seguro); una base con config y sin tareas para con `sin-origen`.

Pendiente: el camino «push rechazado, primer reintento, `ref-cambiada`» sin test propio (el test de dos clones aborta en el primer intento); ensayo de Topoplanet en TASK-215; `--informe` tras recuperar en TASK-216.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T11:50:32Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T11:59:52Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T11:59:54Z | start | automatico | persona | 0.22.0 |
| 2026-12-18T13:52:58Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T14:44:30Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T11:57:29Z | diseno | agente:a0329ab84b3a6a926,ac063e188bdb5976d,aa1005c902adefc44,a8f1cee184cfef59f | 102 | 290208 | 2334149 | 51198 | 70 | 2675657 | - | - |
| 2026-12-18T13:52:58Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 14 | 349506 | 1339850 | 5399 | 0 | 1694769 | - | - |
| 2026-12-18T13:52:58Z | implementacion | agente:a7726c8099871f6ed | 244 | 1402289 | 31407082 | 89215 | 54 | 32898830 | - | - |
| 2026-12-18T14:02:47Z | revision | agente:af1ced9bfdc0b7933 | 22 | 131698 | 1110096 | 7882 | 5 | 1249698 | 1 | rust-wasm-reviewer |
| 2026-12-18T14:02:47Z | revision | agente:aec31157927fa34c3 | 38 | 150270 | 2132985 | 17199 | 12 | 2300492 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 8f0659c4
- code-quality-reviewer — 8f0659c4
- 4D — 8f0659c4: helper buscado (legado::de_v1, tareas_016, informe::migracion, historia::rechazada, con_acciones, estado::como_orden, transaccion), usos buscados (resolucion de --desde solo en informe::evaluar, extraida a migrar::origen; rechazada plan-distinto en aplicar::validar, reanudacion de orden_plan y recuperacion, unificada en migrar::plan_distinto; fusion de legado: sin otro sitio; asunto del commit de formato 2 a constante), criterios citados, 12 tests mutados

## Duracion

- Estimada: 180 min
- Real (de la rama abierta al cierre con merge, sin pausas): 165 min
- Paso de la hora: 165 min reales frente a 180 estimados
- Cierre (finish): 2496 s, de 2026-12-18T14:02:54Z a 2026-12-18T14:44:30Z
