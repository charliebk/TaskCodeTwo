---
formato: 2
id: "TASK-187a"
titulo: "puerto y lecturas (45 min; criterios 7, 8, 9 en su mitad de planificar, 11 y la mitad del hash del 1) (parte a de TASK-187)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-187-transaccion-vuelta-atras-y-reanudacion-d"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1184592
tokens_implementacion: 6965317
tokens_revision: 1875677
creado: "2026-12-11"
actualizado: "2026-12-11"
dependencias: ["TASK-186"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-187 (transaccion, vuelta atras y reanudacion de tc2 actualizar (parte c de TASK-064b)), partes TASK-187a, TASK-187b, TASK-187c, TASK-187d, TASK-187e en la rama feature/task-187-transaccion-vuelta-atras-y-reanudacion-d.

- `Switch` con `--no-guess`, `ejecutar_crudo` de bytes para `ls-tree -z` (R2-1), `Plan::hash` sin estado_real, el gitlink en `planificar` y el test MEN-3 [arquitectura].

Objetivo de la tarea entera:

> Parte c del troceo de TASK-064b (decision de Carlos, 2026-12-11). migrar/aplicar.rs aplica el plan en local con un diario de deshacer: marcador, historia (TASK-186), switch a actualizar/formato-2 y montaje de tareas/. Decisiones de Carlos en el plan-final de TASK-064b: hash de --plan sin estado_real; codigos del contrato (Rechazada con motivo); marcador rico con vuelta atras al entrar; worktree remove sin --force. Todavia sin push ni --deshacer.

## Criterios de aceptacion

- [x] El `switch` del puerto lleva `--no-guess`: con `origin/actualizar/formato-2` y sin la rama local no la crea (MEN-2 de la ronda 1 de TASK-064b).
- [x] Un test con un repo real borra `actualizar/formato-2` con `borrar_rama(RamaPropia::Formato2, ..)` y comprueba que `taskcodetwo/tareas` sigue (MEN-3 de la ronda 1 de TASK-064b).
- [x] Una base con un submodulo (gitlink 160000) planifica: `planificar` no lo lee como blob (IMP-3 de la ronda 1 de TASK-186).
- [x] Una ruta UTF-8 valida con un U+FFFD literal no sale rechazada motivo=ruta-no-utf8: entradas_de_arbol comprueba los bytes crudos de `ls-tree -z` (R2-1 de la ronda 2 de TASK-186).
- [x] `Plan::hash` no incluye las acciones del marcador ni de la rama de estado: dos planes que solo difieren en ellas dan el mismo hash, y la salida de `--simular` no cambia.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-11T15:12:58Z | plan | automatico | persona | 0.22.0 |
| 2026-12-11T15:58:59Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-11T15:59:05Z | start | automatico | persona | 0.22.0 |
| 2026-12-11T19:42:12Z | review | automatico | persona | 0.22.0 |
| 2026-12-11T20:14:23Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-11T15:18:55Z | diseno | agente:aada86e502195c449,a6d644b6ed55943af,a33939edf46d4f17a | 54 | 174388 | 976571 | 33579 | 45 | 1184592 | - | - |
| 2026-12-11T19:42:12Z | implementacion | sesion:1c68ae43-5772-49c4-96a0-247cd70b530c | 4 | 47011 | 85427 | 751 | 0 | 133193 | - | - |
| 2026-12-11T19:42:12Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 2 | 950 | 218366 | 561 | 0 | 219879 | - | - |
| 2026-12-11T19:42:12Z | implementacion | sesion:c7684cd2-c0b7-4cbe-9de1-c2f5fd969e95 | 100 | 149416 | 6438220 | 24509 | 1 | 6612245 | - | - |
| 2026-12-11T19:49:53Z | revision | agente:ad24be0953791577e | 36 | 115467 | 1749876 | 10298 | 5 | 1875677 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 0fb6a4da
- 4D — 0fb6a4da: helper buscado (SalidaCruda, salida, exigida, partir_batch), usos buscados (Subcomando::Switch, entradas_de_arbol, Plan::hash), criterios citados (MEN-2 y MEN-3 de TASK-064b, IMP-3 y R2-1 de TASK-186), 4 tests mutados
- 4D menores — 506fb52a: usos buscados (salida, salida_cruda, ejecutar_crudo), 1 test mutado

## Verificacion ligera

- 2026-12-11T19:49:58Z: ronda 1; commit revisado 7a1504e8e19a991e509b57c9bfc65553e104b2d2; commit verificado 506fb52a71f000c25d0487e8cbd93ad92e410fd9; ficheros: crates/tc2/src/git/puerto.rs; corregidos: MEN-1, MEN-2; pendientes: ninguno

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 255 min
- Paso de la hora: 255 min reales frente a 45 estimados
- Cierre (finish): 1433 s, de 2026-12-11T19:50:30Z a 2026-12-11T20:14:23Z
