---
id: TASK-068b
titulo: "verificacion, comparacion, barrido y seguimientos (parte b de TASK-068)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-068-f9-6-auditoria-externa-repetida-con-el-m
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 9157723
tokens_revision: null
creado: 2026-12-13
actualizado: 2026-12-13
dependencias: [TASK-068a]
---
## Objetivo

Parte b del troceo de TASK-068 (F9-6 Auditoria externa repetida con el mismo encargo), partes TASK-068a, TASK-068b en la rama feature/task-068-f9-6-auditoria-externa-repetida-con-el-m.

Objetivo: verificar cada hallazgo CRITICO y ALTO con un comando reproducible, completar la columna «Verificado», escribir la comparacion H1..H27 y los hallazgos nuevos, hacer el barrido adicional de F9-5 con el test E, anotar el resultado de cada pregunta en `## Resultado`, abrir las tareas de seguimiento por hallazgo y borrar la carpeta temporal tras comprobar que no queda nada sin subir.

## Criterios de aceptacion
- [ ] Cada hallazgo CRITICO y ALTO tiene su fila en «Comprobado por quien lo encargo» con el comando y la salida que lo reproduce o lo descarta
- [ ] La comparacion tiene una fila por H1..H27 de la auditoria del 2026-11-13 (resuelto, sigue o ya no aplica, con evidencia) y los hallazgos nuevos
- [ ] Un test en `crates/tc2/tests/seguridad.rs` falla si `crates/tc2/src` lanza procesos fuera de la lista cerrada de modulos (mutacion: un `Command::new` en otro modulo da rojo)
- [ ] `## Resultado` dice el si o el no de cada pregunta y las tareas de seguimiento abiertas por CRITICO o ALTO verificado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T10:27:50Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T10:28:13Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T10:28:17Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T10:35:52Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — cfe8543f
- code-quality-reviewer — cfe8543f
- 4D — cfe8543f: helper buscado (sin_red_ni_modelo de seleccion/mod.rs busca nombres en el fuente con include_str de tres ficheros; el barrido recorre todo src y no cabe ahi, va en tests/seguridad.rs sin copiarlo), usos buscados (todos los Command::new y process::Command de crates/tc2/src, 10 ficheros), criterios citados (1: N1 y N2 reproducidos; 2: H1..H27; 3: barrido; 4: Resultado y TASK-190..192), 2 tests mutados (Command::new en tablero.rs y entrada de la lista sin lanzamientos: los dos en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T10:35:52Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 70 | 48131 | 9082877 | 26645 | 7 | 9157723 | - | - |
