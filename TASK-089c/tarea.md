---
formato: 2
id: "TASK-089c"
titulo: "el acierto en el informe por version (parte c de TASK-089)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-089-f8-6-medicion-del-acierto-de-skills-agen"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 3586760
tokens_revision: 2297372
creado: "2026-12-08"
actualizado: "2026-12-09"
dependencias: ["TASK-089b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-089 (F8-6 Medicion del acierto de skills, agentes y modelo), partes TASK-089a, TASK-089b, TASK-089c en la rama feature/task-089-f8-6-medicion-del-acierto-de-skills-agen.

Toca `metricas/informe.rs`, `metricas/mod.rs`, i18n; la mitad de `--informe` del test 3. Parte de la formula de la parte b.

## Criterios de aceptacion
- [x] `tc2 metricas --informe X.Y.Z` incluye el bloque de acierto (linea `peor=`, tabla y JSON) calculado solo con las tareas de esa version
- [x] Cumple lo que pide la tarea F8-6 del plan y los requisitos que cita (RF-15, RR-05, RR-17)

## Resultado

- **Implementado:**
  - `tc2 metricas --informe X.Y.Z` lleva el bloque de acierto de F8-6, calculado solo con las tareas que cierran en esa version (`de_version`, dentro de `salida_informe`). Las cifras se cuentan sobre las tareas terminadas:
    - la linea gana `peor=` y `escapados=`;
    - en texto, detras de la tabla del informe, van las tablas de grupos, veredictos y escapados con la nota;
    - con `--json`, el hermano `acierto` junto a `informe`.
  - `bloque_acierto`, extraido de `salida_acierto`, sirve a `--acierto` y a `--informe` sin duplicar.
  - Documentacion de la cabecera de `metricas` y enlace no ambiguo en `acierto.rs`.
  - Sobre este repo:
    - `--informe 0.20.0` da `peor=revisora:rust-wasm-reviewer:revision:016/fix/-` (n=21 frente a 82 en `--acierto`);
    - `--informe 0.19.0` da `sin-datos-suficientes`.
- **Criterio 2:** F8-6 queda entera:
  - hallazgos por revisora y por rol, coste y resultado por modelo (RF-15), en `metricas --acierto` (089b) y en el informe por version (089c);
  - mide la eleccion anotada en la tarea (RR-17, 089a);
  - cifras por version (RR-05).
- **Tests:** `acierto_del_informe_solo_con_su_version`, que mezcla dos versiones con escapados y pasa por `salida_informe`, y la ampliacion de `informe_de_punta_a_punta`. Las mutaciones salen en rojo.
- **Revision, ronda 1** (cambios-solicitados):
  - IMP-1, el filtro de version no estaba probado en el camino real: corregido, el filtro pasa dentro de `salida_informe`.
  - MEN-1, escapados distintos de 0 sin test: corregido.
- **Aceptado sin corregir:** MEN-2, la linea en blanco antes del bloque, que es solo formato.
- **Revision, ronda 2:** aprobada, sin hallazgos. Nota del revisor: el paso de `&filas` de `orden` no tiene test propio.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T01:29:04Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T01:29:53Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-09T01:29:54Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T01:51:54Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T02:19:39Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T02:40:46Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — baef8181
- code-quality-reviewer — baef8181
- 4D — baef8181: helper buscado (bloque_acierto extraido de salida_acierto y usado por las dos salidas; peor_de, medir, escapados_de de 089b; fila_vacia), usos buscados (los 3 llamadores de salida_informe en tests), criterios citados (criterio 1 en el doc-comment de los tests), 4 tests mutados (filtro de version, JSON, texto y linea: los 4 en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T01:51:54Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 30 | 17646 | 3558644 | 10440 | 0 | 3586760 | - | - |
| 2026-12-09T01:59:22Z | revision | agente:a0dd26a36599b16e5 | 28 | 101145 | 1146452 | 8862 | 3 | 1256487 | 1 | rust-wasm-reviewer |
| 2026-12-09T02:24:13Z | revision | agente:a103338a69f92222a | 24 | 99079 | 932085 | 9697 | 5 | 1040885 | 2 | rust-wasm-reviewer |
- rust-wasm-reviewer — fa75fad2
- code-quality-reviewer — fa75fad2
- 4D ronda 2 — fa75fad2: helper buscado (de_version, informes_de con raiz inexistente), usos buscados (los 4 llamadores de salida_informe), criterios citados (IMP-1 y MEN-1 en el doc-comment), 2 tests mutados (M3 y M9 en rojo)

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 71 min
- Paso de la hora: 71 min reales frente a 45 estimados
- Cierre (finish): 985 s, de 2026-12-09T02:24:21Z a 2026-12-09T02:40:46Z
