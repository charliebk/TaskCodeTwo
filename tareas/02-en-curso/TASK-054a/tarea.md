---
id: TASK-054a
titulo: "modelo de puertas y operacion Terminar (parte a de TASK-054)"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-054-f7-1-finish-merge-en-develop-por-la-cola
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2552147
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-01
dependencias: [TASK-018, TASK-051]
---
## Objetivo

Parte a del troceo de TASK-054 (F7-1 finish: merge en develop por la cola cuando pasan las puertas), partes TASK-054a, TASK-054b en la rama feature/task-054-f7-1-finish-merge-en-develop-por-la-cola.

`modelo_de_base` en `puertas.rs`, `terminar/operacion.rs` registrada en `desde_anotacion`, catalogo i18n. Tests T3 y T6. Sin plataforma ni orden: deja `terminada` escribible y probado.

Objetivo de la tarea entera:

> `finish`: merge en `develop` por la cola cuando pasan las puertas; tarea en estado «terminada» con su `## Resultado` y el roadmap actualizado (RR-06)
>
> Tarea F7-1 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F6-5, F2-3.

## Criterios de aceptacion

- [ ] `puertas::modelo_de_base(GitHub, Some(id), "develop")` devuelve los checks `verificacion`, `revision-ia` y `carril` con su origen, y con `revisor_id` ausente devuelve `Err(["revision-ia"])` (test T3 en `crates/tc2/src/plataforma/puertas.rs`)
- [ ] La operacion `Terminar` (`crates/tc2/src/terminar/operacion.rs`) pasa `en-revision` a `terminada` con fila de fase `finish`, da `sin-cambios` si ya esta `terminada` y rechaza `en-curso` y las tareas de otra persona (test T6)
- [ ] `Terminar` deja el resto de `tarea.md`, incluido un `## Resultado` existente, byte a byte (test T6)
- [ ] `cargo xtask verificar` (perfil rapida) en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T23:05:05Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T23:12:49Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T23:13:01Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T23:11:50Z | diseno | agente:a30dee993fd7ac043 | 54 | 153942 | 2378696 | 19455 | 43 | 2552147 | - | - |
