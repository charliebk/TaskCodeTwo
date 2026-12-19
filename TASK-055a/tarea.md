---
formato: 2
id: "TASK-055a"
titulo: "Resultado obligatorio en finish y autorrevision en la peticion de implementacion (parte a de TASK-055)"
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
tokens_diseno: 1836258
tokens_implementacion: 10215152
tokens_revision: 4061897
creado: "2026-11-14"
actualizado: "2026-12-02"
dependencias: ["TASK-054a", "TASK-054b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-055 (F7-2 Resultado obligatorio en cada tarea), partes TASK-055a, TASK-055b, TASK-055c en la rama feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea.

Entrega: `Terminar` (y por tanto `tc2 finish`) rechaza una tarea sin `## Resultado` relleno antes del merge, con el hueco de la plantilla en una sola constante, y la skill `auto` pide la autorrevision 4D al implementador.

Objetivo de la tarea entera:

> `## Resultado` obligatorio (qué se hizo, divergencias, hallazgos no corregidos)
>
> Tarea F7-2 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F7-1.
>
> Ampliacion (Carlos, 2026-11-22; equivalente a TASK-137 del repo TaskCode): regla 4D. El cierre y la revision aseguran que no se entrega codigo 4D: 1) Duplicacion: dos funciones o tipos que hacen lo mismo con pequenas diferencias; se reutiliza y generaliza (POO, traits o composicion como eje). 2) Desviacion: salir del objetivo de la tarea; si hay que cambiar la expectativa se bifurca una tarea o se propone el cambio sin salir del objetivo. 3) Diluvio: avalanchas de lineas y tipos donde bastan pocas lineas eficientes. 4) Disfraz: premisas de caso resuelto que no hacen nada o no se comprueban (tests que no prueban, stubs que aparentan).

## Criterios de aceptacion

- [x] `tc2 finish TASK-NNN` con la tarea `en-revision` y `## Resultado` ausente, vacio o con el hueco `<obligatoria al cerrar: ...>` sale `rechazada motivo=resultado-sin-rellenar`, sin `merge_pr` y con la rama de estado intacta (test de integracion en `crates/tc2/tests/terminar.rs`)
- [x] Test unitario `terminar_exige_resultado` en `crates/tc2/src/ciclo/operacion.rs` con los tres rechazos y el caso relleno, que pasa a `terminada` con el `## Resultado` byte a byte
- [x] El hueco sale de una sola constante `RESULTADO_PLANTILLA` en `crates/tc2/src/tarea/cuerpo.rs` y `secciones_por_titulo_y_byte_a_byte` sigue en verde
- [x] La vineta `delegar=implementacion|correccion` de `plugin/skills/auto/SKILL.md` exige, antes de pedir revision y anotado en `## Resultado

- Hecho: `Terminar::aplicar` (y por tanto `tc2 finish`, que la ejecuta en seco antes de conectar) rechaza `rechazada motivo=resultado-sin-rellenar` si `## Resultado` falta, esta en blanco o conserva el hueco de la plantilla; ya terminada sigue dando `sin-cambios`. Hueco en `RESULTADO_PLANTILLA` y `Cuerpo::resultado_relleno()` en `crates/tc2/src/tarea/cuerpo.rs`; mensaje `RESULTADO_SIN_RELLENAR` (es/en) en el catalogo `ciclo`. La vineta `delegar=implementacion|correccion` de `plugin/skills/auto/SKILL.md` pide la autorrevision 4D (helper existente, criterio de cada cambio, mutacion de cada test nuevo) anotada en `## Autorrevision`, fijada por un test con `include_str!` en `crates/tc2/src/auto/mod.rs`.
- Evidencia: tests `resultado_relleno_si_hay_texto_que_no_es_el_hueco`, `terminar_exige_resultado`, `finish_sin_resultado_rechaza_sin_merge_ni_escritura` y `skill_auto_pide_la_autorrevision_al_implementador`; `cargo xtask verificar --perfil rapida` en verde; 8 mutantes propios y 7+5 de las revisoras, todos en rojo.
- Alcance decidido por Carlos: `## Resultado` solo se exige en `finish`, no en la descripcion del PR (RF-51 parcial).
- Revision ronda 1: aprobada por las dos revisoras. Aceptados sin corregir: MEN-1 Rust (el hueco sigue escrito en el literal de PLANTILLA y en la constante, como OBJETIVO_PLANTILLA; la deriva la detecta el test de cuerpo; el criterio 3 queda cumplido en ese sentido) y MEN-1 calidad (el test del SKILL no fija la mencion literal a la Regla 4D, solo las tres exigencias).

## Autorrevision`, buscar el helper existente, citar el criterio de cada cambio y mutar cada test nuevo (test con `include_str!`)
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Autorrevision

- rust-wasm-reviewer — ae586c38
- code-quality-reviewer — ae586c38
- 4D — ae586c38: helper buscado (Cuerpo::seccion, patron OBJETIVO_PLANTILLA, Fallo::de_tarea, catalogo ciclo, estado::prueba, Fixture::cambiar_estado, Nada y finish de tests/terminar.rs); usos buscados (Terminar::nueva, terminar_en y "finish" en todo el repo: solo tests/terminar.rs, ajustado); criterios citados (C1 a C4 de la parte a); 8 tests mutados, los 8 en rojo
- Divergencias: el texto del hueco sigue escrito en el literal de PLANTILLA y en RESULTADO_PLANTILLA (mismo patron que OBJETIVO_PLANTILLA; la coherencia la fija el test de cuerpo); la mutacion «comprobar despues del merge» se cubre quitando la comprobacion (finish llega a la plataforma Nada y hace panic).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T02:44:13Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T02:55:19Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T02:55:20Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T03:32:27Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T04:09:44Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T02:54:57Z | diseno | agente:a0db4b17267d5a2b8 | 54 | 96696 | 1715136 | 24372 | 40 | 1836258 | - | - |
| 2026-12-02T03:32:27Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 16 | 13885 | 2723471 | 5260 | 1 | 2742632 | - | - |
| 2026-12-02T03:32:27Z | implementacion | agente:a07ac88179e88f71f | 106 | 172626 | 7270135 | 29653 | 30 | 7472520 | - | - |
| 2026-12-02T03:41:48Z | revision | agente:aa740d4321d71f811 | 54 | 138743 | 3160202 | 13566 | 6 | 3312565 | 1 | rust-wasm-reviewer |
| 2026-12-02T03:41:48Z | revision | agente:ac12b70ec16ebe28f | 16 | 101032 | 643344 | 4940 | 4 | 749332 | 1 | code-quality-reviewer |

## Duracion

- Estimada: 75 min
- Real (de la rama abierta al cierre con merge, sin pausas): 74 min
- Paso de la hora: 74 min reales frente a 75 estimados
- Cierre (finish): 1652 s, de 2026-12-02T03:42:12Z a 2026-12-02T04:09:44Z
