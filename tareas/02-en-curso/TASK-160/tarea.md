---
id: TASK-160
titulo: "Regla 4D: tests/comun, lanzadores y fotos"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-160-regla-4d-tests-comun-lanzadores-y-fotos
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 3279566
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-27
dependencias: []
---
## Objetivo

un lanzador con partes de Output, es_hora, tarea, bloque/leer2, fotos de carpeta y git y Fixture::preparar desde comun; espera con plazo común; fuera el test repetido. (docs/auditoria-4d-2026-11-25.md, ola 10)

## Criterios de aceptacion
- [ ] 4D-42 (Duplicacion IMPORTANTE, crates/tc2/tests/tablero.rs:27) corregido y comprobado contra el informe: El lanzador que devuelve (código, stdout, stderr) se repite con pequeñas diferencias en siete ficheros: crates/tc2/tests/siguiente.rs:18-38, frescura.rs:38-52, progreso.rs:20-23, roadmap.rs:22-29, estimacion.rs:200-203, doctor.rs:132-150 y...
- [ ] 4D-43 (Duplicacion IMPORTANTE, crates/tc2/tests/convivencia_016.rs:137) corregido y comprobado contra el informe: Lanza tc2 en línea en vez de comun::lanzar (crates/tc2/tests/comun/lanzador.rs:36-43)
- [ ] 4D-44 (Duplicacion IMPORTANTE, crates/tc2/tests/tablero.rs:134) corregido y comprobado contra el informe: La clausura es_hora es idéntica a la de crates/tc2/tests/frescura.rs:65-75
- [ ] 4D-45 (Duplicacion IMPORTANTE, crates/tc2/tests/recursos.rs:93) corregido y comprobado contra el informe: tarea() de prueba copia comun::tareas::tarea (crates/tc2/tests/comun/tareas.rs:51-60), también en tablero.rs:49-58
- [ ] 4D-46 (Duplicacion IMPORTANTE, crates/tc2/tests/estimacion.rs:215) corregido y comprobado contra el informe: bloque es idéntico a estimacion de crates/tc2/tests/toma.rs:507-511, y leer2 (estimacion.rs:221-226) a tarea.rs:113-118
- [ ] 4D-47 (Duplicacion IMPORTANTE, crates/tc2/tests/recursos.rs:373) corregido y comprobado contra el informe: Las fotos de test siguen fuera de comun. huella_carpeta y recorrer (crates/tc2/tests/convivencia_016.rs:78-94) reimplementan comun::instantanea, ya con diferencias; y la foto de git (for-each-ref, worktree list, status) de Fixture::huella...
- [ ] 4D-48 (Duplicacion IMPORTANTE, crates/tc2/tests/aprobar.rs:546) corregido y comprobado contra el informe: Caso A8-16, parcial. plan_approve_review_usan_la_seleccion repite paso a paso Fixture::preparar (crates/tc2/tests/comun/remoto.rs:81-96)
- [ ] 4D-49 (Duplicacion IMPORTANTE, crates/tc2/tests/progreso.rs:442) corregido y comprobado contra el informe: Bucle try_wait con plazo y sleep, la misma lógica que proceso::esperar_con_plazo (crates/tc2/src/proceso.rs:32-51). Pendiente anotado en TASK-150
- [ ] 4D-50 (Diluvio MENOR, crates/tc2/tests/identidades.rs:364) corregido y comprobado contra el informe: iso_formatea_como_github repite el test de fecha::instante de crates/tc2/src/fecha.rs:51-56

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T04:43:25Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T04:52:49Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T04:52:50Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T04:52:49Z | diseno | agente:a3307a880f42015b8 | 74 | 133668 | 3114176 | 31648 | 65 | 3279566 | - | - |
