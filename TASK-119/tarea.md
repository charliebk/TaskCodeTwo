---
formato: 2
id: "TASK-119"
titulo: "Seguimiento de F3-1: menores aceptados de tc2 init"
tipo: "fix"
sprint: 0
etiquetas: ["init", "tests"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-119-seguimiento-de-f3-1-menores-aceptados-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1126520
tokens_implementacion: 10809386
tokens_revision: 1070005
creado: "2026-11-17"
actualizado: "2026-11-29"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar los MENORES aceptados en TASK-028.

## Criterios de aceptacion
- [x] comillas() escapa tambien las comillas tipograficas que PowerShell trata como comillas y las ordenes no dependen de cfg!(windows) sino de la shell indicada (test por shell)
- [x] Un git merge-base que falla por otro motivo que no sea 'sin ancestro' da no-comprobado, no sin-relacion (test)
- [x] Las ordenes encadenadas funcionan en Windows PowerShell 5.1 o se dan por separado (test)
- [x] Rutas de salida con un solo separador por sistema (test)

## Resultado

Un commit de codigo, `7c4adaf`; D1..D5 = A, sin trocear.

- **C1.** `instalacion.rs`: nuevo `enum Shell { PowerShell, Sh }` con
  `de_entorno` (pura, entorno inyectado: Windows con `MSYSTEM` o `SHELL` no
  vacias -> `Sh`, si no `PowerShell`; Unix siempre `Sh`), `del_proceso`,
  `de_sistema` y `comillas`, trasladada desde `Sistema::comillas` (que se
  borra; no queda ningun uso). En PowerShell dobla `'` y U+2018, U+2019,
  U+201A, U+201B. `init::Contexto` lleva `shell`; `init::orden()` y
  `doctor/estado.rs` (que reutiliza las ordenes de `init` como `arreglo`)
  usan `Shell::del_proceso()`; la orden `git worktree move` usa
  `c.shell.comillas`. Tests: `comillas_tipograficas_en_powershell`,
  `shell_segun_el_entorno` (unitarios), `comillas_para_sh_y_powershell`
  reescrito sobre `Shell`, y `tests/init.rs::orden_de_worktree_move_por_shell`
  (ruta con `'` y `;`: `'\''` con `Sh` y `''` con `PowerShell` en el mismo
  sistema).
- **C2 (D2 = A).** `Historia::de_merge_base(codigo, stdout)`: 0 con sha ->
  relacionada; 1 -> sin relacion; otro (128, -1, 0 vacio) -> no
  comprobado, que en `historia_relacionada` cuenta como `falta_alguna`
  (`motivo=no-comprobado`). Test `merge_base_con_error_no_es_sin_relacion`.
- **C3 (D5 = A).** `Shell::encadenar`: `a && b` en `sh`;
  `a; if ($?) { b; if ($?) { c } }` en PowerShell. Las seis ordenes con
  `&&` de `init/inventario.rs` (merge-base, en-el-remoto, rama desde otra
  con push, HEAD, versionar) pasan por ella. Tests: `encadenar_por_shell`
  (unitario), `con_powershell_ninguna_orden_lleva_and_and` (tres repos que
  dan ordenes de `head`, `rama` y `versionar`; ninguna con `&&` y cada una
  igual a los pasos de `sh` encadenados) y `orden_de_head_funciona_en_powershell_51`
  (`#[cfg(windows)]`: ejecuta la orden de HEAD con `powershell.exe
  -NoProfile -NonInteractive -Command`; HEAD queda en `develop` y el
  worktree limpio).
- **C4.** Sin codigo nuevo (TASK-117). Test
  `rutas_de_init_con_un_solo_separador`: tras `init` y con la rama de
  estado movida, la orden `worktree move` lleva la ruta con el separador
  del sistema y ninguna `ruta=` (salvo `rama`, `ruleset`, `head`) tiene el
  ajeno.
- **D3 = A.** `desinstalar::orden_borrar` usa `Shell::de_sistema(sistema)`:
  sin cambio de comportamiento (anotado en su doc).
- **D4 = A.** `puertas_a_aplicar` (`--is-ancestor` a mano) no se toca.

**Verificacion local (Windows 11, `CARGO_TARGET_DIR` propio):** `cargo fmt
--all --check` ok; `cargo clippy --workspace --all-targets --locked -- -D
warnings` ok; `cargo test --workspace --locked --no-fail-fast`: 51 suites,
980 pasados, 0 fallidos, 13 ignorados (972 de TASK-117 + 8 nuevos).

**CI `ci`** run 46299519822 sobre `7c4adaf`: `codigo (windows-latest)`,
`codigo (ubuntu-latest)`, `codigo (macos-latest)` y `comprobar-repo` success.

## Autorrevision

- 4D — 7c4adaf: helper buscado, usos buscados, criterios citados, 8 tests mutados
- **Detalle 4D:** helper buscado (Sistema::comillas trasladada a Shell::comillas, Entorno::de_variables como patron, SalidaGit::codigo, plan_dato::t/Sistema::ruta reutilizados; git::es_ancestro descartado porque convierte el error en Err), usos buscados (Sistema::comillas en init/inventario.rs y desinstalar/mod.rs, sin otros en crates/; los 4 constructores de init::Contexto: init/mod.rs, doctor/estado.rs, init/aplicar.rs, tests/init.rs x2; las 6 ordenes con && de inventario.rs), criterios citados (C1-C4, D1-D5), 8 tests mutados
- **Mutantes** (copia en el scratchpad, aplicar, test concreto, restaurar y
  `cmp` ok; todos ROJO): M1 sin las tipograficas
  (`comillas_tipograficas_en_powershell`); M2 `de_entorno` = `de_sistema`
  (`shell_segun_el_entorno`); M3 comillas por `Sistema::actual()`
  (`orden_de_worktree_move_por_shell`); M4 todo codigo distinto de 0 como
  sin relacion (`merge_base_con_error_no_es_sin_relacion`); M5 PowerShell
  con `&&` (`encadenar_por_shell`); M6 `&&` literal en la orden de HEAD
  (`con_powershell_ninguna_orden_lleva_and_and`); M7 el mismo
  (`orden_de_head_funciona_en_powershell_51`: el parser de 5.1 rechaza
  `&&`); M8 `plan_dato::t` con `display()`
  (`rutas_de_init_con_un_solo_separador`).
- **4D.** Duplicacion: ninguna nueva; la de `puertas_a_aplicar` queda
  (D4). Desviacion: `Sistema` ya no entrecomilla; las comillas viven solo
  en `Shell`. Diluvio: un enum y una funcion pura privada
  (`Historia::de_merge_base`); en tests, `correr_con`, `mover_estado`,
  `orden_de_estado`, `planes_encadenados`, `ordenes`. Disfraz: ninguno.
- **No verificado:** la deteccion de shell es heuristica (cmd.exe y pwsh 7
  salen `PowerShell`; PowerShell lanzado desde Git Bash hereda `MSYSTEM` y
  sale `Sh`); el caso real de `merge-base` con codigo 128 no se ha
  construido (solo unitario, D2 = A); `$?` con `$ErrorActionPreference =
  Stop` no probado; solo la orden de HEAD se ha ejecutado en PowerShell
  5.1 (las de `fetch`/`push` necesitan remoto); en Linux/macOS el test de
  separadores no detecta una regresion solo de Windows; U+201C-U+201E no
  se doblan (no cierran comillas simples: lectura, no verificado).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:23Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T18:31:18Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T18:31:22Z | start | automatico | persona | 0.20.0 |
| 2026-11-29T19:51:28Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T20:18:51Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:30:58Z | diseno | agente:a65cb356c468e07ba | 36 | 84991 | 1025098 | 16395 | 25 | 1126520 | - | - |
| 2026-11-29T19:51:28Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 30 | 25709 | 3351576 | 12508 | 0 | 3389823 | - | - |
| 2026-11-29T19:51:28Z | implementacion | agente:a0e9fc4904d0cab57 | 6 | 3781 | 220956 | 6366 | 2 | 231109 | - | - |
| 2026-11-29T19:51:28Z | implementacion | agente:abb78f10c790c5e40 | 130 | 726168 | 6417719 | 44437 | 8 | 7188454 | - | - |
| 2026-11-29T19:58:05Z | revision | agente:adca3db56aaef2663 | 26 | 92075 | 969640 | 8264 | 3 | 1070005 | 1 | rust-wasm-reviewer |

## Duracion

- Estimada: 150 min
- Real (de la rama abierta al cierre con merge, sin pausas): 107 min
- Paso de la hora: 107 min reales frente a 150 estimados
- Cierre (finish): 1240 s, de 2026-11-29T19:58:11Z a 2026-11-29T20:18:51Z
