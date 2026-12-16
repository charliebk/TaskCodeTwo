---
id: TASK-069c
titulo: "cinco tareas mas y las metricas (parte c de TASK-069)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: feature/task-069-f9-7-piloto-topoplanet-actualizado
asignado_a: null
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-16
dependencias: [TASK-069b]
---
## Objetivo

Parte c del troceo de TASK-069 (F9-7 Piloto: Topoplanet actualizado y 10 tareas con la 2.0), partes TASK-069a, TASK-069b, TASK-069c en la rama feature/task-069-f9-7-piloto-topoplanet-actualizado.

Trabajar las cinco restantes igual; sacar con `tc2 metricas --json --repo <Topoplanet>` la tabla de tokens por fase, minutos, rondas y hallazgos (10 de la 2.0 frente a las 10 ultimas 0.16 por `finish`) en `## Resultado` con el filtro escrito, y la lista de comprobacion de F9-7, RR-13 y RR-04 (C2, C3, C4).


Suposiciones no verificadas: que `--plan` acepte o rechace un `develop` local por delante de `origin` (con P1 da igual); el estado real de Topoplanet (rama, cambios, +11, stash); que `cierres_en_git` reconozca el merge de `tc2 finish`; que el plugin `taskcodetwo` 0.1.0-rc.1 se instale en Topoplanet y conviva con el de la 0.16; que las 10 ultimas 0.16 sean TASK-042a..h, 1171 y 1172 (leido de `## Duracion`, no de las fechas de `finish`).

## Criterios de aceptacion
- [ ] Cinco tareas mas trabajadas igual que en la parte b
- [ ] Tabla de tokens por fase, minutos, rondas y hallazgos (10 de la 2.0 frente a las 10 ultimas de la 0.16 por fecha de `finish`), reproducible con `tc2 metricas --json --repo <Topoplanet>` y el filtro escrito
- [ ] Lista de comprobacion de F9-7, RR-13 y RR-04 con su evidencia (linea o SHA)
