---
formato: 2
id: "TASK-217b"
titulo: "tc2 no actua en un proyecto sin migrar (parte b de TASK-217)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 11568140
tokens_revision: 860786
creado: "2026-12-18"
actualizado: "2026-12-19"
dependencias: ["TASK-217a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-217 (Convivencia de tc2 y TaskCode 0.23 en la misma maquina), partes TASK-217a, TASK-217b en la rama feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la.

Entrega: la status line de tc2 queda vacia fuera del formato 2 y un test fija que el plugin de tc2 no declara hooks, de modo que en un proyecto sin migrar solo actua la 0.23.

## Criterios de aceptacion
- [x] `tc2 estado --stdin` imprime una linea vacia y sale con 0 en un repo cuya config no es de formato 2 o no existe; en uno de formato 2 sigue imprimiendo `tc2 · sin tarea en curso` (test)
- [x] El plugin de tc2 no declara hooks: no existe `plugin/hooks/` y `plugin.json` no tiene la clave `hooks` (test)

## Resultado

Implementado en 13feed69 (status line vacia fuera del formato 2) y f4cd48a6 (test de que el plugin no declara hooks). `cargo fmt`, `cargo clippy --workspace --all-targets -D warnings` y `cargo xtask verificar --perfil rapida` en verde.

- C1: `progreso::sin_formato_2(comun)` lee `<comun>/../.taskcode/config.yml` (con `lectura::con_tope`, tope `LIMITE_CONFIG` de 1 MiB) y lo pasa por `config::leer`: sin fichero o con `Motivo::Formato`, `linea_en` devuelve `""` (el binario imprime una linea vacia y sale con 0, sin subprocesos); con otro error (YAML roto, formato nuevo, config invalida) se mantiene la linea. Desviacion del plan: el principal se calcula con `comun.join("..")` y no con `parent()`, que en un worktree (`.git/worktrees/X/../..`) quitaria solo el ultimo `..` (mutacion M4 lo confirma).
- C2: `tests/plugin.rs::el_plugin_no_declara_hooks`: existe `plugin.json`, no existe `plugin/hooks/` y el JSON no tiene `hooks`, con control positivo sobre una copia con `hooks`.
- Tests nuevos: `progreso::tests::calla_fuera_del_formato_2` (sin config, 0.16, `formato: 1` vacios; `formato: 2`, `formato: 3` y YAML roto con linea; worktree mira la config del principal), `tests/progreso.rs::t217b_status_line_vacia_fuera_del_formato_2` (con el binario) y `el_plugin_no_declara_hooks`.
- Tests existentes: ninguno cambia lo que espera; cambia su fixture a un proyecto de formato 2 (prueban tc2 en su propio proyecto): `c3_transiciones_reales_reescriben_el_progreso`, `m4_reasignar_borra_el_progreso`, `repo_con` (c1, c8, stdin_no_utf8), `c7_sin_tarea_o_fuera_de_un_repo`, `c9_status_seguir_como_proceso`, `tests/ciclo.rs::c12_pausa_guarda...` y unitarios de `progreso/mod.rs` (helper `formato_2`); `principal_y_worktree` gana el `commondir` que deja `git worktree add`. Constante compartida `CONFIG_FORMATO_2` en `tests/comun/remoto.rs`.
- Mutaciones (7, en rojo y restauradas): quitar la puerta; cualquier error calla; sin config no calla; principal con `parent()`; crear `plugin/hooks/`; `hooks` en `plugin.json`; `declara_hooks` siempre `false`.

Revision (ronda 1, rust-wasm-reviewer): aprobada con correcciones. MENOR-1 aceptado: en un proyecto de formato 2 con `--separate-git-dir` o en un submodulo la status line sale vacia (la config se busca en `comun/..`, fuera del arbol); caso raro, solo calla la linea.

Riesgos: `tc2 status --seguir` tambien queda vacio fuera del formato 2 (misma `linea_en`); fuera de un repo sigue saliendo `tc2 · sin tarea en curso`; un worktree sin `commondir` (no lo crea git) saldria vacio; cada llamada valida la config (el test de rendimiento c1 sigue en verde).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T00:38:16Z | plan | automatico | persona | 0.22.0 |
| 2026-12-19T00:38:33Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-19T00:38:34Z | start | automatico | persona | 0.22.0 |
| 2026-12-19T01:31:14Z | review | automatico | persona | 0.22.0 |
| 2026-12-19T02:20:11Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — f4cd48a6
- 4D — f4cd48a6: helper buscado (config::leer y Motivo::Formato, lectura::con_tope, tests/plugin.rs existente, fixtures de tests/comun), usos buscados (linea_en la usan estado y status --seguir; CONFIG_FORMATO_2 compartida en tests/comun/remoto.rs), criterios citados, 7 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-19T01:31:14Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 8 | 7644 | 730476 | 3556 | 0 | 741684 | - | - |
| 2026-12-19T01:31:14Z | implementacion | agente:ab6df053886aae4c0 | 136 | 190112 | 10600887 | 35321 | 33 | 10826456 | - | - |
| 2026-12-19T01:38:48Z | revision | agente:a72ab8f1ff602ad21 | 18 | 108192 | 745373 | 7203 | 4 | 860786 | 1 | rust-wasm-reviewer |

## Duracion

- Estimada: 25 min
- Real (de la rama abierta al cierre con merge, sin pausas): 102 min
- Paso de la hora: 102 min reales frente a 25 estimados
- Cierre (finish): 2477 s, de 2026-12-19T01:38:54Z a 2026-12-19T02:20:11Z
