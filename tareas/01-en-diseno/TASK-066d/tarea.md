---
id: TASK-066d
titulo: "variantes reales `#[ignore]` (parte d de TASK-066)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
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

Pruebas contra GitHub y GitLab reales: tres pushes simultaneos a la rama de estado e identidad real, con sufijo unico y limpieza al arrancar.

## Criterios de aceptacion
- [ ] `cargo test -p tc2 --test plataforma_e2e -- --ignored` y `--test plataforma_gitlab_e2e -- --ignored`: tres pushes simultaneos a la rama de estado acaban con 3 IDs distintos
- [ ] Identidad real: el `asignado_a` publicado lleva el login de la persona del token y el agente figura como agente (App 5832411)
- [ ] El `## Resultado` declara que F2-13 con tres usuarios reales de plataforma no queda probado (limite aceptado por Carlos)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T03:39:34Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T03:45:17Z | diseno | agente:a1a36e1e4a4195251 | 52 | 112128 | 1830021 | 24532 | 35 | 1966733 | - | - |
