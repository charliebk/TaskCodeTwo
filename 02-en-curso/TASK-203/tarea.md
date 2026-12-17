---
id: TASK-203
titulo: "Revisoras duplicadas en local con taskcode-plugin y taskcodetwo instalados a la vez"
tipo: fix
sprint: 0
etiquetas: [menor]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-203-revisoras-duplicadas-en-local-con-taskco
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-17
dependencias: []
---
## Objetivo

Hallazgo de riesgos en el diseno de TASK-202: sin --plugin, de_instalados (seleccion/catalogo.rs) suma las revisoras de los dos plugins y casar (seleccion/mod.rs) no deduplica por nombre; con 2 dominios n=4>3 y S09 sustituye las especificas por la generica. Decision de Carlos (2026-12-15): tarea aparte; la CI no se ve afectada porque pasa --plugin.

## Criterios de aceptacion
- [ ] Con los dos plugins instalados (fixture con ambos en de_instalados), tc2 revisoras elige cada revisora una sola vez, con preferencia por taskcodetwo, y n cuenta revisoras distintas (test en crates/tc2/tests/revisoras.rs)
- [ ] Con un solo plugin instalado, la seleccion no cambia respecto a hoy (tests existentes de seleccion en verde)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T19:59:17Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T20:00:12Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-17T20:00:13Z | start | automatico | persona | 0.22.0 |
