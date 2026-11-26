---
id: TASK-154
titulo: "Regla 4D: Capa de ordenes de git y estado"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-154-regla-4d-capa-de-ordenes-de-git-y-estado
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 263817
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-26
dependencias: []
---
## Objetivo

aplicar_en usa Fallo::informe, un reparto común de Traida, From Output para SalidaGit, renombrar en vez del cierre map_err y fuera los envoltorios que solo reenvían. (docs/auditoria-4d-2026-11-25.md, ola 4)

## Criterios de aceptacion
- [ ] 4D-09 (Duplicacion IMPORTANTE, crates/tc2/src/estado/transaccion.rs:484) corregido y comprobado contra el informe: aplicar_en repite la conversión Fallo a Informe de Fallo::informe (transaccion.rs:59-69) con operacion= delante. Pendiente anotado en TASK-149
- [ ] 4D-10 (Duplicacion IMPORTANTE, crates/tc2/src/estado/transaccion.rs:333) corregido y comprobado contra el informe: El reparto de Traida (Reescrita, Bloqueada, Fallo sin red, local y denegada) está copiado en crates/tc2/src/estado/montaje.rs:241-251 con las mismas llamadas a rama_reescrita y error_local
- [ ] 4D-11 (Duplicacion IMPORTANTE, crates/tc2/src/git/puerto.rs:567) corregido y comprobado contra el informe: Construir SalidaGit desde un Output (unwrap_or(-1), from_utf8_lossy y map_err a ErrorGit::Lanzar) aparece tres veces: puerto.rs:444-452, :503-511 y :563-571; SalidaCruda (:482-486) repite el stderr
- [ ] 4D-12 (Diluvio MENOR, crates/tc2/src/identidad.rs:299) corregido y comprobado contra el informe: El cierre map_err que hace clone_into(&mut i.comando) se repite en unos 24 sitios (identidad.rs:396, :409, :469, plataforma/conexion.rs:237, gitlab.rs:1126, estado/montaje.rs:63-66, estado/transaccion.rs:212-215) aunque existe git::rama::renombrar...
- [ ] 4D-13 (Diluvio MENOR, crates/tc2/src/git/puerto.rs:293) corregido y comprobado contra el informe: con_entorno solo reenvía a con_entorno_extra. Caso A4-12, sigue abierto
- [ ] 4D-14 (Diluvio MENOR, crates/tc2/src/git/puerto.rs:753) corregido y comprobado contra el informe: git_sin_binario construye Git campo a campo; Git::con_binario (puerto.rs:286-291) ya lo hace

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T07:44:31Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T07:44:35Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T07:44:38Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T07:54:18Z | diseno | agente:a040a7fed5e710b1a | 16 | 50404 | 202111 | 11286 | 21 | 263817 | - | - |
