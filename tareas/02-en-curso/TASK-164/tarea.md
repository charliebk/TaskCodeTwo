---
id: TASK-164
titulo: "Regla 4D: Seleccion"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-164-regla-4d-seleccion
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2478041
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-27
dependencias: []
---
## Objetivo

avisos de ilegibles sin --plugin, agentes del proyecto, el test de orden del catálogo que de verdad repite la selección y comentarios al día. (docs/auditoria-4d-2026-11-25.md, ola 14)

## Criterios de aceptacion
- [ ] 4D-70 (Duplicacion IMPORTANTE, crates/tc2/src/seleccion/catalogo.rs:227) corregido y comprobado contra el informe: Caso A5-01, parcial. Sin --plugin, los skills ilegibles de inventario::leer no llegan a avisos (crates/tc2/src/seleccion/orden.rs:121-131)
- [ ] 4D-71 (Desviacion MENOR, crates/tc2/src/seleccion/orden.rs:124) corregido y comprobado contra el informe: Caso A5-04, abierto. Los agentes del proyecto siguen sin entrar en el catálogo
- [ ] 4D-72 (Disfraz IMPORTANTE, crates/tc2/src/seleccion/mod.rs:1113) corregido y comprobado contra el informe: El comentario promete repetir la selección con el catálogo en otro orden, pero solo compara Catalogo::nuevo(rs) con cat; una seleccion que dependa del orden sigue en verde. El vector hash (:1072, :1111) se rellena y no se lee. Absorbe A5-13
- [ ] 4D-73 (Disfraz MENOR, crates/tc2/tests/seleccion.rs:96) corregido y comprobado contra el informe: 7 de los 10 estratos solo se comparan con la tabla dorada generada por el propio código (crates/tc2/tests/fixtures/seleccion-taskcodetwo/tabla.md), con la columna de comprobación a mano vacía: es caracterización, no corrección
- [ ] 4D-74 (Desviacion MENOR, crates/tc2/src/tarea/modelo.rs:65) corregido y comprobado contra el informe: Caso A3-07, abierto. El comentario dice que el modelo no tiene el roles ampliado de F1-15, y sí lo tiene (modelo.rs:283-301)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T19:09:44Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T19:20:48Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T19:20:52Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T19:20:46Z | diseno | agente:a49fab454d0156f5f | 80 | 100343 | 2348771 | 28847 | 60 | 2478041 | - | - |
