---
id: TASK-066c
titulo: "recorrido, fases de solape, abandono/reasignacion y merge (parte c de TASK-066)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2875096
tokens_implementacion: 10526291
tokens_revision: null
creado: 2026-12-12
actualizado: 2026-12-13
dependencias: [TASK-066b]
---
## Objetivo

Parte c del troceo de TASK-066 (F9-4 Suite E2E del flujo con dos personas a la vez), partes TASK-066a, TASK-066b, TASK-066c, TASK-066d en la rama feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona.

Extiende `equipo.rs` con solape, abandono reasignado y `finish` con puertas sobre el doble de plataforma.

## Criterios de aceptacion
- [x] Solape: `start` de beto avisa con `ana`, la tarea y el fichero, tanto con el mismo fichero como con otro de la misma carpeta
- [x] Abandono: tras `liberar`/`reasignar` a carla (sin puertas traseras: `dias_sin_actividad` bajo o actividad fechada atras), carla sigue en la misma rama con los commits de ana y ana recibe `ajena` en `review`; incluye una tarea con `asignado_a` heredado
- [x] Merge: `tc2::terminar` de T2 con check rojo en `comun::plataforma::Doble` devuelve `rechazada` y `Apuntes` no registra merge, con T1 ya mergeada

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T22:41:12Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T01:43:00Z | approve | automatico | persona | 0.22.0 |
| 2026-12-13T01:43:01Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T03:05:14Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T01:42:55Z | diseno | agente:a68d3c9d689dcc57e | 60 | 290328 | 2559242 | 25466 | 46 | 2875096 | - | - |
| 2026-12-13T03:05:14Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 92 | 179395 | 10316884 | 29920 | 11 | 10526291 | - | - |

## Autorrevision

- rust-wasm-reviewer — 3dc39af1
- 4D — 3dc39af1: helper buscado (`tocar` de `solape.rs` y los de `finish` de `terminar.rs` movidos a `comun`; `como_persona` extendido con `como_persona_en`), usos buscados (`liberar.rs::trabajar`, `revision.rs::review_como` y `envejecer` nombrados y no migrados), criterios citados (solape, abandono, merge), 4 tests mutados (merge sin puertas, sin dueno, heredada con umbral, sin solape de carpeta)
