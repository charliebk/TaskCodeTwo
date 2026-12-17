---
id: TASK-209d
titulo: "TASK-206 en Ci (parte d de TASK-209)"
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
tokens_diseno: 1942556
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-17
dependencias: [TASK-209c]
---
## Objetivo

Parte d del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

Amplia el puerto para leer el check `revision-ia` de un PR mergeado (head que casa, filtro por App), lo guarda y cierra; adenda de ADR y E2E ignorado. Solo si Carlos acepta ampliar el puerto.

## Criterios de aceptacion
- [ ] `finish` cierra tras un merge a mano en un repo con puertas en GitHub (check `revision-ia` del PR mergeado, con `modo` y `revisor_id` de la base de antes del merge); en GitLab rechaza con `no-soportada` sin escribir; doble y E2E `#[ignore]` en GitHub y GitLab

## Notas de partes anteriores

- De la revision de TASK-209c (MEN-2): `lote::fin` construye `Terminar` con el suelo `Ci{origen:None}`; si esta parte hace que el lote lea el modo de la base, revisarlo (hoy el lote rechaza `modo_revision: local`).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T11:30:46Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T11:40:33Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T11:40:34Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T11:36:20Z | diseno | agente:a4eb13859e2d6edaa,a9046447058295503,abf0fa1565f537744,ad14a92d8f1146bed | 94 | 229105 | 1672514 | 40843 | 69 | 1942556 | - | - |
