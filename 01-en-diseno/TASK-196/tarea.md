---
id: TASK-196
titulo: "Revision IA sin API de pago (subagente o suscripcion)"
tipo: feature
sprint: 0
etiquetas: [revision, ci, lote]
complejidad: alta
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-196-revision-ia-sin-api-de-pago-subagente-o
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 896600
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-13
actualizado: 2026-12-14
dependencias: []
---
## Objetivo

Que tc2 review, tc2 auto y tc2 lote puedan pasar la puerta de revision IA sin llamar a la API de pago de Anthropic: hoy solo leen el check revision-ia de .github/workflows/revision-ia.yml, que usa ANTHROPIC_API_KEY (linea 506) y los secretos TC2_APP_REVISOR_*; con la regla de Carlos de no gastar, el lote de TASK-091 no puede integrar nada

## Criterios de aceptacion
- [ ] Una via de revision IA que no usa ANTHROPIC_API_KEY (p. ej. informe de un subagente de la suscripcion firmado por la App revisora) decidida en un ADR de docs/adr/
- [ ] tc2 review y tc2 lote aceptan esa revision como puerta, con un test que la mute y salga en rojo
- [ ] Un lote de 2 tareas en el repo E2E integra en lote/<nombre> sin gasto de API, con evidencia

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-14T01:56:03Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-14T02:00:34Z | diseno | agente:a2db164400622a0f3,a09da2f823660e974,a61e08357d45bfe49,a016658cffbf5ab5c | 60 | 153330 | 716367 | 26843 | 46 | 896600 | - | - |
