---
id: TASK-157
titulo: "Regla 4D: Adaptadores de plataforma"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-157-regla-4d-adaptadores-de-plataforma
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1621064
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-26
dependencias: []
---
## Objetivo

entrada neutral de estado_puertas y leer_plan en operaciones, tests en rojo para el revisor y la validación de abrir-pr, constantes y fixture comunes, fuera las funciones sin llamador. (docs/auditoria-4d-2026-11-25.md, ola 7)

## Criterios de aceptacion
- [ ] 4D-22 (Duplicacion IMPORTANTE, crates/tc2/src/plataforma/github.rs:466) corregido y comprobado contra el informe: La entrada neutral de estado_puertas (revisor rechazado y exigir_persona) es idéntica en crates/tc2/src/plataforma/gitlab.rs:599-607, y el rechazo del revisor de leer_plan en github.rs:793-795 y gitlab.rs:932-934. TASK-139 sacó la de merge-pr a...
- [ ] 4D-23 (Disfraz IMPORTANTE, crates/tc2/tests/plataforma.rs:531) corregido y comprobado contra el informe: La aserción del revisor en estado_puertas solo mira el código 3 con un adaptador que solo tiene token de persona. Si se borra github.rs:467-469, sale identidad falta=revisor, también código 3, y sigue en verde. La regla de gitlab.rs:600-602 no tiene test
- [ ] 4D-24 (Disfraz IMPORTANTE, crates/tc2/src/plataforma/operaciones.rs:70) corregido y comprobado contra el informe: La validación de entrada de abrir-pr (rama-invalida y titulo-invalido, :70-75) y la de rama en validar_puertas (:221-223) no tienen ningún test: borrarlas sigue en verde
- [ ] 4D-25 (Duplicacion IMPORTANTE, crates/tc2/tests/plataforma.rs:100) corregido y comprobado contra el informe: Leer el fixture y sacar politica.exigir_impuestas está en línea; equivale a fixture() y exigidas() de crates/tc2/tests/plataforma_gitlab.rs:65-80. Resto de A1-04
- [ ] 4D-26 (Duplicacion MENOR, crates/tc2/src/plataforma/github.rs:33) corregido y comprobado contra el informe: LEER_PERMISOS_CI, FIRMA_COMMIT, IDENTIDAD y LEER_PLAN repetidas en crates/tc2/src/plataforma/gitlab.rs:33-36, más literales en conexion.rs:283 y mod.rs:504; operaciones.rs:18-28 ya centraliza otras cuatro
- [ ] 4D-27 (Diluvio MENOR, crates/tc2/src/plataforma/puertas.rs:120) corregido y comprobado contra el informe: pub fn mergeado y pub fn pr_cerrado ya no tienen llamadores
- [ ] 4D-28 (Diluvio MENOR, crates/tc2/src/plataforma/gitlab.rs:681) corregido y comprobado contra el informe: Caso A1-12, abierto (frente a solo_nivel en gitlab.rs:104-108)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T19:02:28Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T19:12:04Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T19:12:05Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T19:12:03Z | diseno | agente:a71828ce6b443b6ef | 56 | 88930 | 1508574 | 23504 | 44 | 1621064 | - | - |
