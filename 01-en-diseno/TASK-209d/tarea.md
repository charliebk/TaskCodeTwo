---
id: TASK-209d
titulo: "TASK-206 en Ci (parte d de TASK-209)"
tipo: feature
sprint: 0
etiquetas: [cli, github]
complejidad: alta
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-209-revision-local-y-cierre-sin-puertas
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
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
- [ ] `finish` cierra tras un merge a mano en un repo con puertas; doble y E2E `#[ignore]` en GitHub y GitLab

## Notas de partes anteriores

- De la revision de TASK-209c (MEN-2): `lote::fin` construye `Terminar` con el suelo `Ci{origen:None}`; si esta parte hace que el lote lea el modo de la base, revisarlo (hoy el lote rechaza `modo_revision: local`).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T11:30:46Z | plan | automatico | persona | 0.22.0 |
