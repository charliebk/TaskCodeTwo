---
id: TASK-155
titulo: "Regla 4D: Preambulo de ordenes con dueno"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-155-regla-4d-preambulo-de-ordenes-con-dueno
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

Aprobar y toma usan tarea_propia, dueno() y rechazo() en un sitio, traer común y una función que escribe la fase en tarea.md. (docs/auditoria-4d-2026-11-25.md, ola 5)

## Criterios de aceptacion
- [ ] 4D-15 (Duplicacion IMPORTANTE, crates/tc2/src/plan/aprobar.rs:179) corregido y comprobado contra el informe: Caso A8-07, parcial. Aprobar::aplicar (:179-180, :198-200) y aprobable (:229-237) reparten otra copia del preámbulo de tarea_propia (crates/tc2/src/estado/dueno.rs:22-37); sigue el de toma (toma/operacion.rs:163, :183-191) y los métodos dueno() y rechazo()...
- [ ] 4D-16 (Duplicacion IMPORTANTE, crates/tc2/src/plan/mod.rs:405) corregido y comprobado contra el informe: traer (localizar el principal y hacer fetch si hay remoto, saliendo con su informe) está copiado en línea en crates/tc2/src/ciclo/mod.rs:201-209 y :330-338, revision/mod.rs:200-207 y toma/mod.rs:133-140
- [ ] 4D-17 (Duplicacion IMPORTANTE, crates/tc2/src/revision/operacion.rs:162) corregido y comprobado contra el informe: Escribir la fase en tarea.md (actualizado, anadir_transicion con fecha, fase, modo, decidido_por y VERSION, y el Cambio) está copiado en crates/tc2/src/ciclo/operacion.rs:96-110, plan/aprobar.rs:257-273, plan/operacion.rs:493-507 y toma/operacion.rs:236-246

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T11:32:45Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T11:33:38Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T11:33:39Z | start | automatico | persona | 0.19.0 |
