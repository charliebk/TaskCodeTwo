---
id: TASK-196b
titulo: "token, secreto y lote E2E real (parte b de TASK-196)"
tipo: feature
sprint: 0
etiquetas: [revision, ci, lote]
complejidad: alta
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-196-revision-ia-sin-api-de-pago-subagente-o
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2134477
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-14
actualizado: 2026-12-15
dependencias: [TASK-196a]
---
## Objetivo

Parte b del troceo de TASK-196 (Revision IA sin API de pago (subagente o suscripcion)), partes TASK-196a, TASK-196b en la rama feature/task-196-revision-ia-sin-api-de-pago-subagente-o.

Persona: `claude setup-token` y secreto en el entorno `revisor` del repo E2E; subir el SHA del llamador; lote de 2 tareas hasta `lote/<nombre>` con la evidencia del criterio 3. Depende de la parte a.

## Criterios de aceptacion
- [ ] La persona ejecuta claude setup-token y CLAUDE_CODE_OAUTH_TOKEN queda en el entorno revisor de charliebk/taskcodetwo-e2e-github, sin ANTHROPIC_API_KEY (gh api .../environments/revisor/secrets)
- [ ] Un lote de 2 tareas en el repo E2E integra en lote/<nombre> con 2 check-runs revision-ia success de la App 5846307, sin gasto de API, con la evidencia en el Resultado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T13:28:08Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T13:40:24Z | approve | automatico | persona | 0.22.0 |
| 2026-12-15T13:40:25Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T13:34:37Z | diseno | agente:aa883d3c62a4e1871,a71341366e782e803,a7967a5f618047576,ac7cef24dd91d5a55 | 106 | 214626 | 1879039 | 40706 | 73 | 2134477 | - | - |
