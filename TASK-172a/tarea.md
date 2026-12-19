---
formato: 2
id: "TASK-172a"
titulo: "pausa con worktree, push, nota y reanudar (parte a de TASK-172)"
tipo: "feature"
sprint: 3
etiquetas: []
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-172-f3-14-parar-una-tarea-guardando-todos-su"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1193448
tokens_implementacion: 28707164
tokens_revision: 28296702
creado: "2026-12-01"
actualizado: "2026-12-01"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-172 (F3-14 Parar una tarea guardando todos sus datos), partes TASK-172a, TASK-172b en la rama feature/task-172-f3-14-parar-una-tarea-guardando-todos-su.

Objetivo: parar guarda el trabajo en la rama y lo publica, con nota y SHA, fallando cerrado ante secretos y estado roto; reanudar lo restaura.

Objetivo de la tarea entera:

> Peticion de Carlos (2026-12-01): un comando de TaskCodeTwo para parar una tarea en cualquier fase sin perder nada, para retomarla despues (otro dia, otra maquina u otra persona). Hoy tc2 pausa (TASK-034, F3-7) solo anota una fila de pausa en ## Transiciones: el trabajo sin commitear del worktree, el coste de la sesion, el progreso en vivo y lo que estaba haciendo el agente se pierden o quedan solo en local. El comando (extender tc2 pausa o uno nuevo, a decidir en el diseno, sin duplicar lo de TASK-034) guarda en un solo paso: los cambios del worktree en un commit de trabajo en la rama de la tarea y su push; el coste registrado hasta ese momento (registrar-coste); la fase y el paso en que estaba, con una nota de retomada; la fila de pausa; y deja el progreso en vivo como pausado. Reanudar restaura todo y dice por donde seguir. No pierde datos aunque falle la red (lo pendiente se publica al volver) y nunca toca develop.

## Criterios de aceptacion

- [x] Con cambios sin commitear, parar deja un commit de trabajo publicado en origin y el worktree limpio; reanudar en otra copia los recupera (test)
- [x] Ignorados, patrones de secreto, tamano excesivo o estado roto hacen fallar cerrado sin commit, push ni fila (test)
- [x] La fila lleva nota validada y SHA; `reanudar` muestra nota y fase, y falla cerrado si origin no tiene el SHA (test)
- [x] Sin red guarda en local y avisa de que queda sin publicar; repetir `tc2 pausa` o `tc2 reanudar` con red publica el push pendiente (test)
- [x] Reutiliza `Cuerpo::en_pausa` y `Pausar` sin duplicarlos; la status line muestra «pausada» (test)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T15:52:31Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T15:59:44Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T15:59:46Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T16:35:18Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T17:34:50Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T17:52:27Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T18:28:53Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T15:59:32Z | diseno | agente:a11aa6b636682821e,a17a576cd8de8706b,a3f5be549e3b21854 | 60 | 136819 | 1031449 | 25120 | 47 | 1193448 | - | - |
| 2026-12-01T16:35:15Z | implementacion | agente:aa3cf58f5a522adb0 | 202 | 314871 | 23226479 | 96585 | 30 | 23638137 | - | - |
| 2026-12-01T16:35:18Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 16 | 16269 | 5048938 | 3804 | 1 | 5069027 | - | - |
| 2026-12-01T17:17:16Z | revision | agente:ac1485c4b476e74cc | 136 | 216321 | 11567946 | 39974 | 15 | 11824377 | 1 | rust-wasm-reviewer |
| 2026-12-01T17:52:25Z | revision | agente:ad0dc83d620acb3a1 | 184 | 270419 | 15068831 | 55488 | 21 | 15394922 | 2 | rust-wasm-reviewer |
| 2026-12-01T17:56:09Z | revision | agente:aac87640379a58596 | 20 | 121022 | 941307 | 15054 | 4 | 1077403 | 3 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 6cbb7f58
- 4D — 6cbb7f58: helper buscado (guardar_paso, entradas_status, push, rama_de_tarea, Pausar, git::reanudar, motivo_valido), usos buscados (guardar_todo solo en pausa_en; Pausar ampliada, sin segunda operacion), criterios citados (C1-C5), 3 tests mutados
- rust-wasm-reviewer — da1fb49e
- 4D ronda 1 — da1fb49e: usos buscados (es_secreto solo en guardar_todo; con_push en pausa y reanudar; retomada() en ciclo y operacion), 7 tests mutados
- 4D ronda 2 — 32bf36c7: usos buscados (DIRECTORIOS_SECRETO solo en es_secreto), 1 test mutado (raiz nunca, rojo)

## Rondas extra

- Ronda 3: orquestador con la consigna de Carlos (opcion recomendada); IMP-4 de la ronda 2 corregido en 32bf36c7 sin verificar por un revisor

## Resultado

**Implementado (F3-14, parte a del troceo aceptado por Carlos).** `tc2 pausa TASK-NNN [--nota "<texto>"]`, con el worktree de la tarea en el clon: (1) pausa en seco sobre el estado conocido (los rechazos salen antes de tocar nada); (2) `git::guardar_todo` hace el commit de trabajo `wip(TASK-NNN): trabajo guardado por tc2 pausa` con lista explicita de `status` (nunca `add -A` ni ignorados) y falla cerrado ante estado roto (merge, rebase, cherry-pick o revert a medias), HEAD suelto o rama protegida, patrones de secreto (`PATRONES_SECRETO`, carpetas `DIRECTORIOS_SECRETO` en cualquier nivel y `DIRECTORIOS_SECRETO_RAIZ` solo en la raiz) o ficheros de mas de `TAMANO_MAX` (5 MiB); (3) `push` sin force; (4) la fila por la transaccion con `Pausar` ampliada, con nota y SHA en `## Retomada` y en la anotacion (compatible hacia atras). Sin red el commit queda en local (`publicado=no`); con el push rechazado, denegado o con error la orden toma ese resultado y el diagnostico `TRABAJO_SIN_PUBLICAR`. Pausar en revision avisa con `revision=desfasada revisado=`. `tc2 reanudar` falla cerrado si el commit de la pausa no esta en la rama local ni en origin (`commit-no-publicado`, `rama-local-atrasada`) o si la retomada no tiene un SHA valido (`retomada-ilegible`); despues muestra `fase=` y `nota=`, recupera rama y worktree con `git::reanudar` y reintenta el push pendiente (decision de Carlos: solo `pausa` y `reanudar` reintentan).

**Criterios.** C1 `c12`; C2 `c13` y `patrones_de_secreto`; C3 `c12`, `c14`, `c21` y unitarios de `operacion.rs` y `cuerpo.rs`; C4 `c15` y `c16`; C5 `c12` y `progreso::c3`. Mas `c17` (renombrado y borrado), `c18` (rama local atrasada), `c19` (revision), `c20` (tarea de otra persona).

**Revision (2 rondas y 1 extra, rust-wasm).** Ronda 1: IMP-1 filtro de secretos corto, IMP-2 push rechazado salia `ok`, IMP-3 cuatro protecciones sin test, MEN-1 retomada sin validar el SHA: corregidos. Ronda 2: IMP-4 `secrets` bloqueaba `src/secrets/mod.rs` (corregido: solo en la raiz); IMP-5 aceptado (el codigo de salida del push rechazado es intencionado: el commit de trabajo no esta en origin aunque la fila con su SHA si; `reanudar` en otra copia falla cerrado por eso). Ronda 3: aprobada.

**No cubierto / para despues.** Sin red la status line no muestra «pausada» hasta que se publica (el progreso lee el estado publicado). Sin test un hook real que rechace el commit. Con unas 650 rutas cambiadas `git add -- <rutas>` no se puede lanzar en Windows (falla cerrado). El coste es la parte b (TASK-172b).

## Duracion

- Estimada: 75 min
- Real (de la rama abierta al cierre con merge, sin pausas): 149 min
- Paso de la hora: 149 min reales frente a 75 estimados
- Cierre (finish): 1963 s, de 2026-12-01T17:56:10Z a 2026-12-01T18:28:53Z
