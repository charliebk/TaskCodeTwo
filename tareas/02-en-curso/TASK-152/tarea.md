---
id: TASK-152
titulo: "Regla 4D: Saneado de texto y escape de ordenes"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-152-regla-4d-saneado-de-texto-y-escape-de-or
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

tablero::sanear y plataforma/errores pasan por dato::es_de_formato; una sola función de comillas por Sistema para init y desinstalar, con sus tests juntos. (docs/auditoria-4d-2026-11-25.md, ola 2)

## Criterios de aceptacion
- [ ] 4D-04 (Duplicacion IMPORTANTE, crates/tc2/src/tablero.rs:282) corregido y comprobado contra el informe: Divergente. tablero::sanear tiene su propia lista de caracteres Unicode de formato y le faltan los que sí quita dato::es_de_formato (crates/tc2/src/dato.rs:120-145): 600-605, 6DD, 70F, 206A-206F, FFF9-FFFB y las etiquetas E0001 y E0020-E007F. board,...
- [ ] 4D-05 (Duplicacion IMPORTANTE, crates/tc2/src/init/inventario.rs:52) corregido y comprobado contra el informe: comillas(s, windows) repite el escape de órdenes para el shell de la persona de orden_borrar (crates/tc2/src/desinstalar/mod.rs:371-380). Ya difieren en cómo eligen el sistema (cfg!(windows) frente a Sistema) y sus tests están separados. Es lógica contra...

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T02:38:23Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T02:38:50Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T02:38:51Z | start | automatico | persona | 0.19.0 |
