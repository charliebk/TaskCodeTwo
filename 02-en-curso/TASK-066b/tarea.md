---
id: TASK-066b
titulo: "recorrido, fases de altas, toma y tablero (parte b de TASK-066)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2221017
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-12
actualizado: 2026-12-12
dependencias: [TASK-066a]
---
## Objetivo

Parte b del troceo de TASK-066 (F9-4 Suite E2E del flujo con dos personas a la vez), partes TASK-066a, TASK-066b, TASK-066c, TASK-066d en la rama feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona.

`crates/tc2/tests/equipo.rs` con las fases de altas a la vez, toma a la vez y comparacion del tablero de los tres clones tras cada fase.

## Criterios de aceptacion
- [ ] `cargo test -p tc2 --test equipo`: tres altas a la vez (dos con el mismo titulo) dejan 3 IDs y 3 ramas distintas en `taskcodetwo/tareas` del bare y aviso de titulo duplicado
- [ ] Tres `start` a la vez de la misma tarea: exactamente 1 `ok` y 2 `rechazada motivo=tomada asignado=<login ganador>`; el test falla si no observa al menos un reintento o rechazo de CAS
- [ ] Tras cada fase, `board`, `status --json` y `roadmap --json` de los tres clones coinciden salvo la hora de sincronizacion, sin `fetch` del arnes, y con la rama de estado del bare

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T21:00:15Z | plan | automatico | persona | 0.22.0 |
| 2026-12-12T21:13:43Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-12T21:13:44Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-12T21:13:42Z | diseno | agente:a36b8a12ff085f7ad | 58 | 113764 | 2081878 | 25317 | 43 | 2221017 | - | - |
