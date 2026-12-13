---
id: TASK-066d
titulo: "variantes reales `#[ignore]` (parte d de TASK-066)"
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
tokens_diseno: 1966733
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-12
actualizado: 2026-12-13
dependencias: [TASK-066c]
---
## Objetivo

Parte d del troceo de TASK-066 (F9-4 Suite E2E del flujo con dos personas a la vez), partes TASK-066a, TASK-066b, TASK-066c, TASK-066d en la rama feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona.

Pruebas contra GitHub real (parte a del plan; la parte b, GitLab y el limite de F2-13, es TASK-188 por decision de Carlos el 2026-12-13): tres pushes simultaneos a la rama de estado e identidad real, con sufijo unico y limpieza al arrancar.

## Criterios de aceptacion
- [ ] `cargo test -p tc2 --test plataforma_e2e -- --ignored equipo_real_contra_github`: tres `new` simultaneos a la rama de estado de GitHub acaban con 3 IDs distintos publicados y la carrera observada (registro del hook con mas de 3 pushes y algun reintento)
- [ ] Identidad real en GitHub: el `asignado_a` publicado tras `start` lleva el id y login de `GET /user` del token de persona; la fila `start` dice `decidido_por` `agente` y el commit de estado es del bot de la App 5832411
- [ ] Los E2E refactorizados de GitHub (`persona_aprueba_pr_del_agente`, `review_abre_el_pr_del_agente_contra_develop`) siguen en verde con red, y la suite local sin `--ignored` en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T03:39:34Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T03:46:26Z | approve | automatico | persona | 0.22.0 |
| 2026-12-13T03:46:28Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T03:45:17Z | diseno | agente:a1a36e1e4a4195251 | 52 | 112128 | 1830021 | 24532 | 35 | 1966733 | - | - |
