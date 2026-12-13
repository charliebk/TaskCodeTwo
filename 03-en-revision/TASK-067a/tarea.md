---
id: TASK-067a
titulo: "catalogo comun y ningun contenido hostil ejecuta codigo (parte a de TASK-067)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-067-f9-5-prueba-de-seguridad
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2985780
tokens_implementacion: 21065816
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-13
dependencias: [TASK-053]
---
## Objetivo

Parte a del troceo de TASK-067 (F9-5 Prueba de seguridad), partes TASK-067a, TASK-067b en la rama feature/task-067-f9-5-prueba-de-seguridad.

Entrega el catalogo hostil compartido en `tests/comun/catalogo.rs` (trasladado de `inyeccion.rs`), los casos SEG de la superficie `ejecucion` y `tests/seguridad.rs` con los dos tests de ejecucion; si destapa un hueco (p. ej. hooks versionados), su correccion en un punto unico de produccion y el ajuste de los E2E de la 066d/188.

Objetivo de la tarea entera:

> Prueba de seguridad (PR malicioso, config hostil, inyección en tareas)
>
> Tarea F9-5 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F6-7.

## Criterios de aceptacion

- [ ] Los auxiliares del catalogo se trasladan a `tests/comun/catalogo.rs`; `inyeccion.rs` sigue en verde con los mismos 15 casos y sin copias de esos auxiliares
- [ ] Ninguna orden del barrido (`verificar`, `verificar --hook`, `carril`, `revisoras`, `new`, `import`, `plan`, `start`, `board`, `roadmap`) escribe el testigo con un PR hostil (script del cierre, orden y shell de `verificacion`, `derivados`, `huella_local`, `comando_sincronizacion`, `.githooks/` versionado) ni con titulos, objetivos, criterios o ficheros de `import` hostiles (`$(..)`, `&`, `%TESTIGO%`, `--upload-pack=`, `-` inicial); la rama sale como slug sin opciones de git

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T06:47:43Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T06:55:32Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T06:55:34Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T07:45:07Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T06:55:16Z | diseno | agente:a38aaa67353e21186 | 82 | 104902 | 2855132 | 25664 | 56 | 2985780 | - | - |
| 2026-12-13T07:45:07Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 194 | 259063 | 20725723 | 80836 | 30 | 21065816 | - | - |

## Autorrevision
- rust-wasm-reviewer — f79e3bef
- code-quality-reviewer — f79e3bef
- 4D — f79e3bef: helper buscado (catalogo de inyeccion.rs y Caso de verificar.rs trasladados a comun, no copiados; sin lanzador con stdin en comun), usos buscados (todos los Command::new("git") de src: solo Git::comando fuera de tests unitarios; git falso de git/estado.rs y hooks de actualizar_proyecto.rs y agente_git/equipo.rs adaptados), criterios citados (criterio 1: traslado; criterio 2: barrido sin testigo y rama slug), 4 tests mutados (sin SIN_HOOKS, Cambiado como Confiado, rama sin slug, caso SEG fuera de CASOS_PR: los 4 en rojo)
