---
id: TASK-199
titulo: "tc2 actualizar: push en verde y esperando motivo=pr (parte b de TASK-064c)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-199-tc2-actualizar-push-en-verde-y-esperando
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1761553
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-16
dependencias: [TASK-064c]
---
## Objetivo

Con el criterio en verde, push de la rama de estado y de actualizar/formato-2 con git::remoto::publicar, marcador completa: true antes del primer push y salida esperando motivo=pr (7) con la orden para abrir el PR; desaparece sin-aplicar. rama feature/task-064-f9-2-taskctl-actualizar; plan en tareas/01-en-diseno/TASK-064c/planificacion/plan-final.md (troceo decidido por Carlos el 2026-12-15).

## Criterios de aceptacion
- [ ] En verde, el remoto (bare local en el test) tiene taskcodetwo/tareas y actualizar/formato-2 en los SHA del marcador, la linea final es esperando motivo=pr (codigo 7) con la orden para abrir el PR, y el clon queda en actualizar/formato-2 con tareas/ montada (test en crates/tc2/tests/actualizar_proyecto.rs)
- [ ] El marcador queda con completa: true antes del primer push; un segundo --plan con las dos ramas publicadas sale sin-cambios motivo=terminada, y si falta el push de una la publica sin borrar ni rehacer (test aplicar::tests::terminada_reintenta_el_push_que_falta)
- [ ] Desaparecen sin-aplicar y txt::SIN_APLICAR (i18n/catalogo/actualizar.rs), con sus usos en tests y en el doc de migrar/aplicar.rs

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T05:40:20Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T06:27:17Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T06:27:18Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T05:45:26Z | diseno | agente:af2c02c1a0e810354 | 56 | 101066 | 1636784 | 23647 | 37 | 1761553 | - | - |
