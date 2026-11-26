---
id: TASK-156
titulo: "Regla 4D: Alta, importar y regeneracion del ROADMAP"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-156-regla-4d-alta-importar-y-regeneracion-de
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

un ayudante de alta que comparten lib e importar, una función de transacción con ROADMAP en estado o roadmap, una política de config de base con aviso y los restos de seleccion/orden. (docs/auditoria-4d-2026-11-25.md, ola 6)

## Criterios de aceptacion
- [ ] 4D-18 (Duplicacion IMPORTANTE, crates/tc2/src/lib.rs:719) corregido y comprobado contra el informe: La secuencia del alta (ids_con_rama, renombrar y pendiente=no sin red, con_ocupados, con_commits, transacción, referencia_a_uso; unas 17-20 líneas) se repite en crates/tc2/src/importar/mod.rs:318-341. Pendiente anotado en TASK-149
- [ ] 4D-19 (Duplicacion IMPORTANTE, crates/tc2/src/importar/mod.rs:336) corregido y comprobado contra el informe: Que la transacción regenera el ROADMAP (personas, generador, Contexto con generador) se decide en cinco sitios: aquí, toma::Entorno::escribir (crates/tc2/src/toma/mod.rs:71-76), lib.rs:736-739, revision/mod.rs:267-269 y roadmap/mod.rs:526-528. Absorbe...
- [ ] 4D-20 (Duplicacion IMPORTANTE, crates/tc2/src/hallazgos/orden.rs:441) corregido y comprobado contra el informe: La política config de la base o el suelo con aviso config-de-base-no-leida está copiada en crates/tc2/src/revision/mod.rs:462-465 y seleccion/orden.rs:435-438 y :597-600, sin función propia junto a config::de_base y de_base_o_suelo
- [ ] 4D-21 (Diluvio MENOR, crates/tc2/src/seleccion/orden.rs:485) corregido y comprobado contra el informe: Caso A5-10, abierto. tabla_ilegible reescrito en línea (frente a :237-240), los dos cierres de error iguales (:411-417 y :563-569) y las tres lecturas con tope

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T15:09:26Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T15:10:01Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T15:10:04Z | start | automatico | persona | 0.19.0 |
