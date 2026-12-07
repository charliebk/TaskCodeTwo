---
id: TASK-058c
titulo: "minutos de CI repetidos por la API (parte c de TASK-058)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 18000
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-01
actualizado: 2026-12-07
dependencias: [TASK-058b]
---
## Objetivo

Parte c del troceo de TASK-058 (F8-1 metricas: tiempo por fase, rondas, hallazgos, tokens y minutos), partes TASK-058a, TASK-058b, TASK-058c en la rama feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal.

~60 min: (arbol, perfil) con mas de un `ejecutada` en las lineas de F5-2, por tarea (PR) y por repo, via el puerto `Plataforma`. La cifra de 15 de 44 de TASK-403 sale de ficheros locales de ToolsaWeb y no se reproduce por la API: se dice asi, no se finge.

## Criterios de aceptacion
- [ ] `tc2 metricas` da los minutos de CI repetidos por tarea (PR) y por repo desde las lineas `arbol=… ejecutada|reutilizada` de F5-2 leidas por el puerto `Plataforma`
- [ ] La salida documenta que la cifra de TASK-403 (15 de 44) no es reproducible por la API y por que

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-07T17:41:33Z | plan | automatico | persona | 0.22.0 |
| 2026-12-07T17:47:35Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-07T17:47:41Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-07T17:47:29Z | diseno | manual | - | - | - | - | - | 18000 | - | - |
