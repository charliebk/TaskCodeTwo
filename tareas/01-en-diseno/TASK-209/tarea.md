---
id: TASK-209
titulo: "Revision local y cierre sin puertas"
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
tokens_diseno: 2200900
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-16
dependencias: []
---
## Objetivo

Parada tras la TASK-069a (decision de Carlos, 2026-12-16): con el codigo de hoy `tc2` no puede cerrar ninguna tarea en un repo privado de cuenta gratuita, el caso de Topoplanet (D2a de F1-5: sin rulesets ni entorno `revisor`, sin revision IA en CI). `finish` rechaza con `regla-4d-sin-informe` sin un `revision-ia-<sha12>.json` en la rama de estado (`ciclo/operacion.rs:328-343`), que solo guarda `review` al leer el check del PR (`revision/mod.rs:395-404`); sin `plataforma.revisor_id`, `review` da `sin-revisor`, `auto` se para (`auto/mod.rs:402`) y `finish` sale `puertas-sin-origen` antes de mirar si la persona ya mergeo (`terminar/mod.rs:274-288`, `plataforma/puertas.rs:301-323`). Hace falta el modo sin puertas que promete F1-10 (paradas locales): `review` guarda un informe local validado (`tc2 hallazgos validar/veredicto`) por el mismo `GuardarRevision`, y `finish` cierra cuando la persona ya mergeo el PR. Absorbe TASK-206 (finish sin salida tras mergear el PR a mano en el E2E) y el criterio de TASK-198 «finish sin workflow de revision IA no debe mandar relanzar review». Desbloquea el piloto de Topoplanet (TASK-069b).

## Criterios de aceptacion
- [ ] En un repo sin `plataforma.revisor_id` ni workflow de revision IA, `tc2 review` guarda un informe de revision local validado en la rama de estado y `tc2 auto` no se para con `sin-revisor`; test con el doble de la plataforma
- [ ] `tc2 finish` cierra la tarea cuando su PR ya esta mergeado por la persona (con informe local o con el check `revision-ia` leido del PR mergeado, caso de TASK-206), sin `puertas-sin-origen` en un repo sin puertas, y el mensaje dice lo que paso en vez de mandar a un bucle; test
- [ ] `regla-4d-sin-informe` distingue repo sin workflow de revision IA (manda a la revision local y a docs/ci/revision-ia.md) de check sin terminar (relanzar review), con test
- [ ] docs/guia.md y docs/guia.en.md explican el modo sin puertas y dejan de decir que un merge a mano deja la tarea sin cerrar, con el test de referencia.rs ajustado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T22:47:37Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T22:54:19Z | diseno | agente:aacc5ca92d3e1bdfc,a25312ec0a6a41ab6,a20df500a5a47b011,a18eeff84c5e0d224 | 96 | 249346 | 1907958 | 43500 | 73 | 2200900 | - | - |
