---
formato: 2
id: "TASK-181"
titulo: "helper comun del parseo del id de tarea en las ordenes"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-181-helper-comun-del-parseo-del-id-de-tarea"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 3184438
tokens_revision: 7406321
creado: "2026-12-02"
actualizado: "2026-12-10"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

MEN-3 de TASK-054b: review, auto, toma, ciclo y finish repiten el parseo del argumento [id].

## Criterios de aceptacion
- [x] un unico helper parsea el [id] y lo usan review, auto, toma, ciclo y finish
- [x] los tests de cada orden siguen en verde sin cambiar su comportamiento

## Resultado

- `tarea::id_primero(args)` da `sin-id`, `id-invalido`, o el id con el resto. `tarea::id_unico(args)` da ademas `argumentos-de-mas`, que se comprueba antes del id, como en el `match` original.
- Las usan:
  - `id_unico`: review, auto, start, finish y liberar;
  - `id_primero`: descartar, resultado, autorrevision, reasignar, pausa, reanudar, plan y plan guardar.
- `approve` se queda con su comprobacion propia: mira `HITO` entre el id y el resto.

Revision en dos rondas, aprobada:
- Ronda 1, IMP-1: con un id invalido y argumentos de mas, el motivo cambiaba a `id-invalido` respecto a develop. Corregido.
- Ronda 1, MEN-1: quedaban las copias de pausa, reanudar y plan. Corregido.
- Ronda 2: comparadas con develop 8 ordenes x 6 entradas; todas las salidas son identicas.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T06:49:55Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T06:50:15Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T06:50:17Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T07:29:56Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T08:05:22Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T08:30:22Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — d88216ca
- 4D — d88216ca: helper buscado (id_valido reutilizado), usos buscados (las diez copias de [] => sin-id: review, auto, start, finish, liberar, descartar, resultado, autorrevision, reasignar y plan guardar), criterios citados (TASK-181), 2 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T07:29:56Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 20 | 11803 | 3166411 | 6204 | 1 | 3184438 | - | - |
| 2026-12-10T07:44:32Z | revision | agente:a66f0d9c411103b07 | 120 | 143709 | 5760846 | 25987 | 7 | 5930662 | 1 | rust-wasm-reviewer |
| 2026-12-10T08:10:54Z | revision | agente:a4d4ed3fac03791c0 | 34 | 99877 | 1361985 | 13763 | 1 | 1475659 | 2 | rust-wasm-reviewer |
- rust-wasm-reviewer — bcc30dab
- 4D ronda 1 — bcc30dab: helper buscado (id_primero reutilizado en pausa y plan), usos buscados (args.first y split_first seguidos de id_valido: pausa, reanudar, plan; approve queda por HITO), criterios citados (IMP-1 y MEN-1 de la ronda 1), 1 test mutado

## Duracion

- Estimada: 40 min
- Real (de la rama abierta al cierre con merge, sin pausas): 100 min
- Paso de la hora: 100 min reales frente a 40 estimados
- Cierre (finish): 1168 s, de 2026-12-10T08:10:54Z a 2026-12-10T08:30:22Z
