---
id: TASK-209a
titulo: "modo de revision y review local (parte a de TASK-209)"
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
tokens_diseno: 2200900
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-16
dependencias: []
---
## Objetivo

Parte a del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

Crea `revision::modo` con la marca explicita (o las dos senales, segun decida Carlos), extrae el parseo del check a `hallazgos`, y `review --informe` guarda el informe local con origen por `GuardarRevision`.

Objetivo de la tarea entera:

> Parada tras la TASK-069a (decision de Carlos, 2026-12-16): con el codigo de hoy `tc2` no puede cerrar ninguna tarea en un repo privado de cuenta gratuita, el caso de Topoplanet (D2a de F1-5: sin rulesets ni entorno `revisor`, sin revision IA en CI). `finish` rechaza con `regla-4d-sin-informe` sin un `revision-ia-<sha12>.json` en la rama de estado (`ciclo/operacion.rs:328-343`), que solo guarda `review` al leer el check del PR (`revision/mod.rs:395-404`); sin `plataforma.revisor_id`, `review` da `sin-revisor`, `auto` se para (`auto/mod.rs:402`) y `finish` sale `puertas-sin-origen` antes de mirar si la persona ya mergeo (`terminar/mod.rs:274-288`, `plataforma/puertas.rs:301-323`). Hace falta el modo sin puertas que promete F1-10 (paradas locales): `review` guarda un informe local validado (`tc2 hallazgos validar/veredicto`) por el mismo `GuardarRevision`, y `finish` cierra cuando la persona ya mergeo el PR. Absorbe TASK-206 (finish sin salida tras mergear el PR a mano en el E2E) y el criterio de TASK-198 «finish sin workflow de revision IA no debe mandar relanzar review». Desbloquea el piloto de Topoplanet (TASK-069b).

## Criterios de aceptacion

- [ ] `review` en `Local` guarda el informe validado en la rama de estado; prosa o sin evidencia, rechazo sin escribir
- [ ] Config ilegible o marca `Local` con `revisor_id` da rechazo; esquemas de config y de hallazgos al dia

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T22:47:37Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T22:57:34Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T22:57:35Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T22:54:19Z | diseno | agente:aacc5ca92d3e1bdfc,a25312ec0a6a41ab6,a20df500a5a47b011,a18eeff84c5e0d224 | 96 | 249346 | 1907958 | 43500 | 73 | 2200900 | - | - |
