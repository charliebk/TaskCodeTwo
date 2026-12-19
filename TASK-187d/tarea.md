---
formato: 2
id: "TASK-187d"
titulo: "comprobar HEAD, switch y montaje (55 min; criterio 4, y 2 y 3 desde el switch) (parte d de TASK-187)"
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
tokens_diseno: 896485
tokens_implementacion: 5140638
tokens_revision: 2707798
creado: "2026-12-11"
actualizado: "2026-12-12"
dependencias: ["TASK-187c"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte d del troceo de TASK-187 (transaccion, vuelta atras y reanudacion de tc2 actualizar (parte c de TASK-064b)), partes TASK-187a, TASK-187b, TASK-187c, TASK-187d, TASK-187e en la rama feature/task-187-transaccion-vuelta-atras-y-reanudacion-d.

- HEAD frente al SHA del marcador antes del switch; `montar_bajo(git, dir, &Cerrojo)` **con el cerrojo de aplicar ya tomado** [riesgos y arquitectura]; un resultado que no es exito cuenta como fallo; la vuelta atras quita el worktree sin `--force` y vuelve a la rama previa [arquitectura].

## Criterios de aceptacion
- [x] Antes del switch, si HEAD ya no es el SHA del marcador, aborta con la vuelta atras sin tocar la rama de la persona.
- [x] Hace el switch a actualizar/formato-2 y monta tareas/ con `montar_bajo`, con el cerrojo de aplicar ya tomado; un resultado que no es exito cuenta como fallo.
- [x] Un fallo desde el switch lanza la vuelta atras: quita el worktree sin --force y vuelve a la rama previa sin moverla, ademas de lo de la parte c; quedan 0 refs nuevas, git status limpio y el mismo plan.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T14:26:57Z | plan | automatico | persona | 0.22.0 |
| 2026-12-12T14:50:25Z | approve | automatico | persona | 0.22.0 |
| 2026-12-12T14:50:27Z | start | automatico | persona | 0.22.0 |
| 2026-12-12T15:05:25Z | review | automatico | persona | 0.22.0 |
| 2026-12-12T15:40:33Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-12T14:50:18Z | diseno | agente:a3ce50ebde2175059 | 32 | 76558 | 802263 | 17632 | 24 | 896485 | - | - |
| 2026-12-12T15:05:25Z | implementacion | sesion:c7684cd2-c0b7-4cbe-9de1-c2f5fd969e95 | 72 | 64045 | 5047333 | 29188 | 14 | 5140638 | - | - |
| 2026-12-12T15:14:05Z | revision | agente:a5bcc6d7b10d682c5 | 22 | 105903 | 946574 | 8015 | 1 | 1060514 | 1 | rust-wasm-reviewer |
| 2026-12-12T15:14:05Z | revision | agente:a3d2ad47ba9b7b8aa | 34 | 108726 | 1529942 | 8582 | 5 | 1647284 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — f1c70df0
- code-quality-reviewer — f1c70df0
- 4D — f1c70df0: helper buscado (quitar_worktree de desinstalar subido a git::quitar_en; montar/montar_con comparten bajo_cerrojo con montar_bajo), usos buscados (Subcomando::Switch, worktree remove, rama_actual, worktrees), criterios citados (C1, C2, C3), 5 tests mutados
- 4D menores — 56294327: usos buscados (ruta_texto solo en git::rama y ahora quitar_en; quitar_en de progreso es homonimo sin relacion), 0 tests nuevos que mutar; MEN-2 de code-quality aceptado como decision (sin codigo)

## Verificacion ligera

- 2026-12-12T15:15:58Z: ronda 1; commit revisado 0d47a97858f5bac0942f928ed1919d62e4e7a44f; commit verificado 56294327e2f485be6fad2bf744d4b908ec3a7752; ficheros: crates/tc2/src/git/rama.rs, crates/tc2/src/git/worktree.rs, crates/tc2/src/migrar.rs, crates/tc2/src/migrar/aplicar.rs; corregidos: MEN-1, MEN-2, MEN-1, MEN-2; pendientes: ninguno

## Duracion

- Estimada: 75 min
- Real (de la rama abierta al cierre con merge, sin pausas): 50 min
- Cierre (finish): 1461 s, de 2026-12-12T15:16:12Z a 2026-12-12T15:40:33Z
