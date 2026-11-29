# Plan — TASK-119: Seguimiento de F3-1: menores aceptados de tc2 init

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 150 min (de la rama abierta al merge; senales: 2 ficheros de produccion, `instalacion.rs` e `init/inventario.rs`, 3 puntos que construyen `init::Contexto`, 4 criterios con 2-3 tests, uno que ejecuta `powershell.exe` de verdad). Trocear: no (criterios 1 y 3 comparten la pieza nueva; el 4 ya esta resuelto y solo falta su test; el 2 son ~10 lineas).

1. **`Shell` en `instalacion.rs`**, junto a `Sistema`: `enum Shell { PowerShell, Sh }` con
   - `fn de_entorno(sistema, leer: impl Fn(&str) -> Option<String>) -> Shell`: en Windows `Sh` si hay `MSYSTEM` o `SHELL` (Git Bash/MSYS), si no `PowerShell`; en Unix siempre `Sh`. Pura, con el entorno inyectado como `Entorno::de_variables`.
   - `fn de_sistema(sistema) -> Shell` (comportamiento de hoy, para `desinstalar`).
   - `fn comillas(self, s)`: se **traslada** aqui `Sistema::comillas` (`instalacion.rs:150`) y se borra de `Sistema`. En `PowerShell` dobla `'` y tambien U+2018, U+2019, U+201A y U+201B.
   - `fn encadenar(self, pasos: &[String])`: `Sh` da `a && b && c`; `PowerShell` da `a; if ($?) { b; if ($?) { c } }` (vale en 5.1 y para en el primer fallo).
2. **`init::Contexto` recibe `shell: Shell`** (`init/mod.rs:206`); `orden()` (`mod.rs:439`) la rellena con `Shell::de_entorno(Sistema::actual(), |k| std::env::var(k).ok())`. Los tests la fijan.
3. **`init/inventario.rs`**: `:194` usa `c.shell.comillas(...)`; las 6 ordenes con `&&` (`:635`, `:648`, `:655`, `:660`, `:697`, `:726`) pasan por `c.shell.encadenar(&[...])`; el `push_str(" && git push ...")` de `:660` acumula pasos en un `Vec`.
4. **merge-base** (`historia_relacionada()`, `inventario.rs:544-553`): clasificacion pura de `git merge-base A B`: codigo 0 con sha relacionada, 1 sin ancestro, otro no comprobado (mismo indicador que `falta_alguna` -> `Historia::NoComprobable`).
5. **Separadores**: sin codigo nuevo (TASK-117 dejo `plan_dato::t` sobre `Sistema::ruta`); solo el test del criterio 4.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `Sistema::ruta` via `plan_dato::t` para el criterio 4.
- `Sistema::comillas` se traslada a `Shell::comillas` (no se duplica); sus llamadores `init/inventario.rs:194` y `desinstalar/mod.rs:298,300` (`orden_borrar`, con `Shell::de_sistema`) se actualizan. El test `comillas_para_sh_y_powershell` (`instalacion.rs:306`) se reescribe sobre `Shell`.
- `git::es_ancestro` (`git/mod.rs:136`) no sirve para el criterio 2 (es `--is-ancestor` y convierte el error en `Err`, que abortaria `init`): se crea una clasificacion pura pequena.
- `SalidaGit::codigo` (`git/puerto.rs:137`) da el codigo; no se toca el puerto.
- `Entorno::de_variables` como patron de lectura inyectable.
- Tests: `Fixture`, `correr()`, `de_clase()` de `tests/init.rs`; `head_en_master_queda_para_la_persona` (`tests/init.rs:535`); el test de la ruta `"con espacios"` (~975).
- Duplicacion existente que no se arregla: `puertas_a_aplicar` (`inventario.rs:324-333`) repite un `--is-ancestor` a mano (D4).

## Lo que el rol no cubrio

- C1: otras comillas que PowerShell acepte (U+201C-U+201E no importan dentro de comillas simples: lectura, no verificado); que shell usa de verdad la persona (cmd.exe, pwsh 7, WSL): la deteccion es heuristica.
- C2: el caso real de `merge-base` fallando no se ha construido.
- C3: `$?` en PowerShell 5.1 con `$ErrorActionPreference=Stop` y stderr de un nativo.
- C4: en Linux/macOS el test no detecta una regresion solo de Windows.
- Plan de pruebas sin rol de testing.

## Riesgos aceptados y que los contiene

- Deteccion de shell equivocada (cmd.exe y pwsh 7 salen `PowerShell`): la forma funciona en 5.1 y 7; en cmd ya fallaba; funcion pura probada caso a caso.
- Tests de `init` dependientes del entorno (Git Bash pone `MSYSTEM`): `correr()` fija `Shell::Sh` explicito.
- `desinstalar` sigue eligiendo por sistema: `Shell::de_sistema` conserva lo de hoy (D3).
- `encadenar` en PowerShell se lee peor: un test la ejecuta en `powershell.exe`.
- Test de separadores ciego en Unix: corre en Windows; `Sistema::ruta` tiene test unitario de TASK-117.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1: `comillas_tipograficas_en_powershell` (unitario; mutante: no doblar U+2019/U+2018); `shell_segun_el_entorno` (unitario: Windows sin variables PowerShell, con `MSYSTEM=MINGW64` o `SHELL=/usr/bin/bash` Sh, Unix siempre Sh; mutante: mirar solo el sistema); `orden_de_worktree_move_por_shell` (integracion, ruta con `'`: `'\''` en Sh, `''` en PowerShell; mutante: volver a `Sistema::actual().comillas`).
- C2: `merge_base_con_error_no_es_sin_relacion` (unitario: (0, sha) relacionada, (1, "") sin ancestro, (128, "") no comprobado; mutante: todo distinto de 0 como sin ancestro).
- C3: `encadenar_por_shell` (unitario; mutante: PowerShell con `&&`); `con_powershell_ninguna_orden_lleva_and_and` (integracion; mutante: un `&&` literal en `:697`); `orden_de_head_funciona_en_powershell_51` (`#[cfg(windows)]`, ejecuta la orden con `powershell.exe -NoProfile -Command` y comprueba HEAD en `develop` y worktree limpio; mutante: `&&` en vez de `if ($?)`).
- C4: `rutas_de_init_con_un_solo_separador` (integracion; `ruta=` sin `/` en Windows ni `\` en Unix, salvo refs `rama`, `ruleset`, `head`; mutante: `plan_dato::t` con `display()`, rojo solo en Windows).
- Los tests que parten la orden por `" && "` (`tests/init.rs:561`) siguen verdes porque `correr()` fija `Shell::Sh`.

## Lo que necesita decision de una persona

- D1 como se indica la shell: A deteccion por entorno inyectada en `Contexto` [recomendada]; B opcion `--shell`; C ambas.
- D2 test de integracion de merge-base con objeto borrado: A solo el unitario [recomendada]; B ademas el de integracion.
- D3 `desinstalar` (`orden_borrar`): A sin cambio de comportamiento con `Shell::de_sistema` y anotado [recomendada]; B llevar la shell detectada.
- D4 duplicacion de `puertas_a_aplicar`: A no se toca y se anota [recomendada]; B usar `git::es_ancestro` (cambia comportamiento).
- D5 forma de `encadenar` en PowerShell: A `a; if ($?) { b }` anidado [recomendada]; B pasos por separado; C `;` sin comprobacion.

## Respuestas de la persona (consigna 2026-11-28: «terminamos todas las de H0», opcion recomendada; 2026-11-29: ciclo corto)

- D1: A. D2: A. D3: A. D4: A. D5: A.
- Trocear: no.
- Ciclo corto: los MENOR de revision se aceptan o pasan a tarea nueva salvo correccion trivial; solo la CI `ci`.
