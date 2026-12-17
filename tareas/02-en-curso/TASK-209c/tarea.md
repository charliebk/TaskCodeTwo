---
id: TASK-209c
titulo: "finish con la rama ya mergeada (parte c de TASK-209)"
tipo: feature
sprint: 0
etiquetas: [cli, github]
complejidad: alta
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-209-revision-local-y-cierre-sin-puertas
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1758585
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-17
dependencias: [TASK-209b]
---
## Objetivo

Parte c del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

`terminar::integrar` comprueba el ancestro antes del modelo de puertas, da `esperando` en `Local` con PR abierto y separa los dos `arreglo=` de la Regla 4D.

## Criterios de aceptacion
- [ ] `finish` cierra en `Local` con la rama mergeada, sin `puertas-sin-origen` y sin conectar
- [ ] `release` sin `revisor_id` sigue en `puertas-sin-origen`; `regla-4d-sin-informe` distingue `Local` de `Ci`
- [ ] De la revision de TASK-209a: la puerta de la Regla 4D de `finish` no acepta un informe con `origen: local` cuando la base esta en `modo_revision: ci`; y hay tests que fijan el rechazo de evidencia incompleta al leer el check de CI (`aceptados_de_check`) y el `no-casa` por `ronda_de_titulo` de `leer_salida_veredicto`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T06:41:43Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T08:54:07Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T08:54:08Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T06:46:46Z | diseno | agente:a371a37b691089cd6,a9e65af83d17738a7,a9c6179885a774af8,a2bec9e9948187034 | 88 | 220187 | 1503757 | 34553 | 65 | 1758585 | - | - |
