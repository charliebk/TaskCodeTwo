---
id: TASK-151
titulo: "Regla 4D: Identidad de tarea y arreglo de formato-1"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-151-regla-4d-identidad-de-tarea-y-arreglo-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-26
dependencias: []
---
## Objetivo

una sola regla de ID de tarea (con troceo) que usen git, tarea, estado y toma, y una sola decisión del arreglo de formato-1; AnotacionConDueno lee el número de hito o deja de prometerlo. (docs/auditoria-4d-2026-11-25.md, ola 1)

## Criterios de aceptacion
- [ ] 4D-01 (Duplicacion IMPORTANTE, crates/tc2/src/git/mod.rs:258) corregido y comprobado contra el informe: Divergente. Qué es un ID de tarea válido se decide con tres reglas: git::es_id (TASK- y 3 o más cifras), tarea::id_valido en crates/tc2/src/tarea/modelo.rs:109-117 (acepta letra final de troceo) y estado::es_tarea_md en...
- [ ] 4D-02 (Duplicacion IMPORTANTE, crates/tc2/src/estado/dueno.rs:98) corregido y comprobado contra el informe: La regla formato-1 da arreglo=tc2 actualizar se decide en tres sitios: con_dueno (dueno.rs:98), con_rechazo en crates/tc2/src/ciclo/mod.rs:297 y rechazo_de_toma en crates/tc2/src/toma/mod.rs:124. Pendiente anotado en TASK-149
- [ ] 4D-03 (Desviacion MENOR, crates/tc2/src/estado/dueno.rs:49) corregido y comprobado contra el informe: AnotacionConDueno documenta que en approve-hito el id es el número del hito (lo escribe plan/aprobar.rs:363-371), pero leer (dueno.rs:77-87) exige git::es_id y devuelve None. MEN-1 de TASK-149

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T00:13:40Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T00:16:48Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T00:16:56Z | start | automatico | persona | 0.19.0 |
