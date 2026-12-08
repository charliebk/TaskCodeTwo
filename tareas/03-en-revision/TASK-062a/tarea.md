---
id: TASK-062a
titulo: "referencia generada y ayuda en el terminal (parte a de TASK-062)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 3238301
tokens_implementacion: 9681648
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-08
dependencias: [TASK-028, TASK-029, TASK-030, TASK-031, TASK-032, TASK-033, TASK-034, TASK-035, TASK-054a, TASK-054b, TASK-055a, TASK-055b, TASK-055c, TASK-056a, TASK-056b, TASK-056c, TASK-057a, TASK-057b, TASK-079, TASK-080, TASK-081, TASK-082, TASK-083, TASK-084]
---
## Objetivo

Parte a del troceo de TASK-062 (F8-5 Guia de una pagina y referencia generada desde el codigo), partes TASK-062a, TASK-062b en la rama feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen.

Pasos 1 a 3 del enfoque, con los tests 3 a 5.

Objetivo de la tarea entera:

> Guía de una página y referencia generada desde el código
>
> Tarea F8-5 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F3-*, F7-*.

## Criterios de aceptacion

- [ ] Cada `USO_*` del catalogo tiene su `QUE_*` en es y en, y la invariante de pareja lo comprueba
- [ ] `docs/referencia.md` y `docs/referencia.en.md` coinciden byte a byte con `tc2::referencia::markdown` y un test de `cargo test` falla si derivan
- [ ] Cada orden que lista la referencia existe en el binario (no da `ORDEN_DESCONOCIDA`)
- [ ] `tc2 --help`, `tc2 -h` y `tc2 ayuda <orden>` salen con codigo 0 y muestran el texto generado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T17:53:17Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T18:11:57Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T18:12:06Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T18:57:33Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T18:04:41Z | diseno | agente:aa41383e676ce0603,a2774394d528c08ce,a4a9856c1b8e485f1,aaf365eec527551a6,a73cdc7aa84b7c22f | 150 | 296291 | 2894808 | 47052 | 116 | 3238301 | - | - |
| 2026-12-08T18:57:33Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 112 | 83361 | 9565903 | 32272 | 3 | 9681648 | - | - |

## Autorrevision

- 4D — c161a40b: helper buscado (`catalogo::usos()` y `uso_global`, que pasa a usar `referencia::entradas`; no hay otro generador de ayuda), usos buscados (`catalogo::usos()` solo lo usaban `uso_global` y el test `usos_con_prefijo_y_sin_huecos`), criterios citados (QUE_* = criterio 1; deriva = criterio 2; orden existe = criterio 3; --help/-h/ayuda = criterio 4), 4 tests mutados (USO_GUARDAR cambiado sin regenerar, brazo `identidad` quitado del match, alias `--help` quitado, QUE_START borrado: los cuatro en rojo).
- Hueco aceptado por escrito (decision 4 del plan): no se comprueba que cada brazo del `match` de `ejecutar_en` tenga su `USO_*`; si el sentido referencia -> binario. Fuera de la referencia queda `estado --stdin` (entrada interna de la status line).
- Los textos del catalogo siguen la convencion ASCII sin tildes del resto del catalogo, tambien en `docs/referencia*.md`.
- La referencia no enlaza todavia a la guia: `docs/guia.md` llega en TASK-062b, y un enlace roto lo pararia `comprobar-repo.sh`.
- rust-wasm-reviewer — 25020ee7
- code-quality-reviewer — 25020ee7
