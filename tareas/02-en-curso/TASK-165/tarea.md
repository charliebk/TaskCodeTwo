---
id: TASK-165
titulo: "Regla 4D: init, desinstalar y doctor"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-165-regla-4d-init-desinstalar-y-doctor
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1914779
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-28
dependencias: []
---
## Objetivo

Accion, Paso y Hecho compartidos, avisos de hooks en un ayudante, un solo envoltorio del fallo de publicar con su test y los restos de doctor. (docs/auditoria-4d-2026-11-25.md, ola 15)

## Criterios de aceptacion
- [ ] 4D-75 (Duplicacion IMPORTANTE, crates/tc2/src/init/mod.rs:188) corregido y comprobado contra el informe: Caso A7-01, parcial. Siguen copiados entre init y desinstalar los métodos de Accion (init/mod.rs:188-226 frente a crates/tc2/src/desinstalar/mod.rs:213-251), impl Paso (:269-280 frente a :303-314) y struct Hecho (:292-308 frente a :328-344); el plan de...
- [ ] 4D-76 (Diluvio MENOR, crates/tc2/src/init/mod.rs:228) corregido y comprobado contra el informe: Caso A7-08, abierto. linea() y json() repiten extra y comun(); desinstalar/mod.rs:264-276 ya lo resuelve
- [ ] 4D-77 (Duplicacion IMPORTANTE, crates/tc2/src/desinstalar/maquina.rs:483) corregido y comprobado contra el informe: El bloque de avisos de hooks (hooks_con_tc2 y Accion ajeno con motivo nombra-tc2) está copiado en crates/tc2/src/desinstalar/proyecto.rs:338-348
- [ ] 4D-78 (Desviacion MENOR, crates/tc2/src/init/aplicar.rs:160) corregido y comprobado contra el informe: Si falla publicar, el diagnóstico se envuelve dos veces en FALLO_AL_APLICAR (init/mod.rs:451 y :499-503) y stderr repite el mensaje; ningún test cubre ese fallo
- [ ] 4D-79 (Diluvio MENOR, crates/tc2/src/doctor/plataforma.rs:301) corregido y comprobado contra el informe: Vuelve a buscar la lectura de RAMA_CHECKS que ya se buscó en :277-282
- [ ] 4D-80 (Diluvio MENOR, crates/tc2/src/doctor/recursos.rs:41) corregido y comprobado contra el informe: Casos A5-11 y A5-12, abiertos. Dos enums Estado con un match que traduce (doctor/mod.rs:55-64) y los dos bucles de skills y agentes (recursos.rs:162-190)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-28T22:36:55Z | plan | automatico | persona | 0.19.0 |
| 2026-11-28T22:46:43Z | approve | automatico | persona | 0.19.0 |
| 2026-11-28T22:46:53Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-28T22:46:41Z | diseno | agente:acb599d61eba164d2 | 54 | 101986 | 1785214 | 27525 | 45 | 1914779 | - | - |
