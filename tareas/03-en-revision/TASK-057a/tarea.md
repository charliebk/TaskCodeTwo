---
id: TASK-057a
titulo: "CHANGELOG en la rama de estado al publicar una release (parte a de TASK-057)"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-057-f7-4-changelog-generado-al-publicar-no-e
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1726710
tokens_implementacion: 15218588
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-02
dependencias: [TASK-056a, TASK-056b, TASK-056c]
---
## Objetivo

Parte a del troceo de TASK-057 (F7-4 CHANGELOG generado al publicar, no en cada cierre), partes TASK-057a, TASK-057b en la rama feature/task-057-f7-4-changelog-generado-al-publicar-no-e.

Entrega: el modulo `release/changelog.rs` (funcion pura y operacion de estado), la constante `estado::CHANGELOG`, `tag_sobre_merge` devolviendo las notas y la llamada en el paso 5 de `tc2 release` con `changelog=` en la linea; tras esta parte `tc2 release vX.Y.Z` deja la seccion en la rama de estado y ninguna rama de codigo lleva el fichero.

Objetivo de la tarea entera:

> CHANGELOG generado al publicar, no en cada cierre
>
> Tarea F7-4 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F7-3.

## Criterios de aceptacion

- [ ] Unitarios de `con_seccion` en `crates/tc2/src/release/changelog.rs`: comparacion exacta sin fichero, insercion encima de una seccion existente con el resto identico, e idempotencia (`None`)
- [ ] Tras `release v0.1.0` en el bare local, el `CHANGELOG.md` de la rama de estado es igual byte a byte a la plantilla con las lineas del mensaje del tag
- [ ] Tras la release, el arbol de `origin/main` es igual al de `origin/develop` y ninguno contiene `CHANGELOG.md`
- [ ] Repetir `release v0.1.0` no deja commit nuevo en la rama de estado y sale `changelog=sin-cambios`
- [ ] Dos tareas cerradas en paralelo con `finish`: ningun commit de `origin/develop` ni de la rama de estado toca `CHANGELOG.md`
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Autorrevision

- rust-wasm-reviewer — 8b958e9c
- code-quality-reviewer — 8b958e9c
- 4D — 8b958e9c: helper buscado (estado::transaccion con Contexto::nuevo como estimacion, Operacion, Cambio, fecha::hoy, git::notas_release, ultimo_tag, terminar::tag_sobre_merge; la reserva de ROADMAP.md en config/validar.rs ampliada a CHANGELOG.md en la misma rama del match; fixtures de tests/terminar.rs con Caso generalizado); usos buscados (llamadores de tag_sobre_merge: release y hotfix; lector de tareas que ya ignoraba la raiz); criterios citados (C1 a C6 de la parte a); 9 tests mutados, los 9 en rojo
- Divergencias: la publicacion en la convergencia del paso 2 de release se adelanta de la parte b porque el criterio 4 (repetir da changelog=sin-cambios) la necesita; la seccion ya presente se detecta por el tag del encabezado con cualquier fecha; la reserva de CHANGELOG.md en derivados[].escribe renombra el texto a GENERADOS_RESERVADOS y regenera config.schema.json.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T15:05:20Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T15:14:20Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T15:14:22Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T16:05:59Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T15:14:03Z | diseno | agente:a60c973a9419b58aa | 52 | 98143 | 1597587 | 30928 | 38 | 1726710 | - | - |
| 2026-12-02T16:05:59Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 20 | 14618 | 6608909 | 5812 | 0 | 6629359 | - | - |
| 2026-12-02T16:05:59Z | implementacion | agente:acf7c4a4c969743fe | 108 | 205370 | 8343217 | 40534 | 17 | 8589229 | - | - |
