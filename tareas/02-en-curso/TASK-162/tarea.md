---
id: TASK-162
titulo: "Regla 4D: Tablas Markdown, eventos y estados"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-162-regla-4d-tablas-markdown-eventos-y-estad
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1735262
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-27
dependencias: []
---
## Objetivo

un lector de celdas y de Transiciones, una lista de eventos que comparten progreso y estimación, y los estados y carriles desde tarea::ESTADOS y Carril. (docs/auditoria-4d-2026-11-25.md, ola 12)

## Criterios de aceptacion
- [ ] 4D-59 (Duplicacion IMPORTANTE, crates/tc2/src/tarea/cuerpo.rs:229) corregido y comprobado contra el informe: Divergente. La tabla de Transiciones se lee de dos formas: en_pausa y ultima_fecha por posición y con ms_de_iso laxo; estimacion::real::eventos (crates/tc2/src/estimacion/real.rs:132-191) por cabecera y con segundos_de estricto. La misma fila cuenta como...
- [ ] 4D-60 (Duplicacion IMPORTANTE, crates/tc2/src/estimacion/real.rs:133) corregido y comprobado contra el informe: El partido de celdas de una tabla Markdown está repetido en crates/tc2/src/seleccion/tabla.rs:139-144, con variantes en plan/operacion.rs:242 y doctor/capacidades.rs:668
- [ ] 4D-61 (Duplicacion IMPORTANTE, crates/tc2/src/progreso/calculo.rs:70) corregido y comprobado contra el informe: La lista de eventos (commits, coste y transiciones, ordenados y sin repetir) se decide aparte de crates/tc2/src/estimacion/real.rs:265-269
- [ ] 4D-62 (Duplicacion IMPORTANTE, crates/tc2/src/progreso/calculo.rs:21) corregido y comprobado contra el informe: Los nombres de estado se redefinen como constantes en varios sitios (aquí, crates/tc2/src/toma/operacion.rs:47, revision/operacion.rs:38, estimacion/historico.rs:23, grafo.rs:27-29, ciclo/liberar.rs:69) y como literales en roadmap/generar.rs:102-104,...
- [ ] 4D-63 (Duplicacion IMPORTANTE, crates/tc2/src/seleccion/tabla.rs:17) corregido y comprobado contra el informe: CARRILES escrito a mano otra vez; la fuente es Carril::TODOS y Carril::nombre (crates/tc2/src/carril.rs:27-43)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T12:26:01Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T12:35:35Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T12:35:37Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T12:35:34Z | diseno | agente:a761a658a945ad332 | 50 | 98081 | 1610608 | 26523 | 45 | 1735262 | - | - |
