---
id: TASK-091b
titulo: "lote real de 4 tareas en el E2E (parte b de TASK-091)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1037039
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-15
dependencias: [TASK-091a]
---
## Objetivo

Parte b del troceo de TASK-091 (F9-4b Prueba nocturna de un lote de 10 tareas), partes TASK-091a, TASK-091b en la rama feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t.

Ampliar `lote_real_contra_github` (TASK-196b) o una prueba hermana `#[ignore]`: 4 tareas, dos que se integran con `revision-ia` verde, una en rojo que se aparta y su dependiente; PR final con informe; evidencia en `evidencia/`. 45 min; una ronda de revision IA de la suscripcion por tarea integrada. Depende de la parte a.

## Criterios de aceptacion
- [ ] Un lote real de 4 tareas en charliebk/taskcodetwo-e2e-github integra 2 con revision-ia verde de la App 5846307, aparta la roja y su dependiente, y abre el PR final del lote con su informe, sin ninguna integracion en rojo; evidencia en el Resultado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T22:47:35Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T22:52:07Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-15T22:52:08Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T22:52:01Z | diseno | agente:a0ddf0b7904fa56fa | 46 | 67489 | 954477 | 15027 | 30 | 1037039 | - | - |
