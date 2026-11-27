---
id: TASK-163
titulo: "Regla 4D: Listas repetidas en verificacion, revision e i18n"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-163-regla-4d-listas-repetidas-en-verificacio
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1793658
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-27
dependencias: []
---
## Objetivo

perfiles, check revision-ia y nombres de petición con una sola fuente; USO global generado de los USO_*, todos() comprobado contra los módulos y un solo recorrido de huecos. (docs/auditoria-4d-2026-11-25.md, ola 13)

## Criterios de aceptacion
- [ ] 4D-64 (Duplicacion IMPORTANTE, crates/tc2/src/verificacion/ejecutar.rs:40) corregido y comprobado contra el informe: La lista de perfiles de F1-7 está en PERFILES de ejecutar.rs:40, en crates/tc2/src/verificacion/informe.rs:21 y en el match de perfil_de (ejecutar.rs:305-310), sin test que las compare
- [ ] 4D-65 (Duplicacion IMPORTANTE, crates/tc2/src/hallazgos/ronda.rs:112) corregido y comprobado contra el informe: Qué check revision-ia cuenta se decide dos veces en el mismo fichero: revision_de_origen (:112-115) y el retain de elegir (:159-164)
- [ ] 4D-66 (Duplicacion IMPORTANTE, crates/tc2/src/plan/operacion.rs:253) corregido y comprobado contra el informe: Dos lectores de los nombres peticion-x-n.md con reglas de número distintas: ronda_mayor y juegos_de_rondas (crates/tc2/src/plan/aprobar.rs:126-150)
- [ ] 4D-67 (Duplicacion IMPORTANTE, crates/tc2/src/i18n/catalogo/cli.rs:13) corregido y comprobado contra el informe: Divergente. El USO global reescribe a mano el uso de cada orden y ya le faltan doctor --recursos, init --aplicar-puertas, status --seguir y la orden seleccion entera; la fuente son los USO_* de cada orden
- [ ] 4D-68 (Duplicacion IMPORTANTE, crates/tc2/src/i18n/catalogo/mod.rs:33) corregido y comprobado contra el informe: todos() repite a mano los pub mod de mod.rs:4-27; si se quita uno, catalogo_completo (crates/tc2/src/i18n/mod.rs:441) deja de revisarlo sin avisar
- [ ] 4D-69 (Duplicacion IMPORTANTE, crates/tc2/src/i18n/mod.rs:289) corregido y comprobado contra el informe: El recorrido de huecos con llaves está en Mensaje::texto y en huecos (crates/tc2/src/i18n/mod.rs:341-357); si cambia la sintaxis, catalogo_completo compara otros huecos

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T15:27:19Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T15:41:34Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T15:41:36Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T15:41:33Z | diseno | agente:a06a34a84cea14718 | 64 | 89318 | 1677385 | 26891 | 46 | 1793658 | - | - |
