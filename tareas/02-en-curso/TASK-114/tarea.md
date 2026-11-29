---
id: TASK-114
titulo: "F2-12b Lanzador del plugin que fija la version del CLI"
tipo: feature
sprint: 0
etiquetas: [distribucion, plugin]
complejidad: media
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-114-f2-12b-lanzador-del-plugin-que-fija-la-v
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 794849
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-16
actualizado: 2026-11-29
dependencias: []
---
## Objetivo

Lanzador del plugin (tc2, tc2.cmd, tc2.ps1) que lee cli.lock, comprueba la version con tc2 version --json y tc2 compatible, y descarga o avisa con el comando que lo arregla. Sale del plan de TASK-027 (F2-12), que entrega version --json, compatible y cargo xtask cli-lock.

## Criterios de aceptacion
- [ ] El lanzador arranca el tc2 de la version de cli.lock en Windows, macOS y Linux (test por sistema)
- [ ] Con un tc2 de protocolo incompatible el lanzador avisa con el comando que lo arregla y sale distinto de 0 (test)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T08:39:08Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T08:44:45Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T08:44:47Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T08:44:45Z | diseno | agente:a47896100d34017da,ad77a3b651aad11c9,a1174d0f096ab4d48 | 46 | 146024 | 621017 | 27762 | 41 | 794849 | - | - |
