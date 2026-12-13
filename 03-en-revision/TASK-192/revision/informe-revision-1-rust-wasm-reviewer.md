# Informe de revision — TASK-192 (ronda 1)

- Commit revisado: ff736919805cbcad365f42d9e9772d4f1864222c
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (5c4c7011) | crates/tc2/src/git/puerto.rs:858-883 (test `los_hooks_se_buscan_bajo_un_fichero`) | implementacion |
| MEN-1 | MENOR | corregido (5c4c7011) | crates/tc2/src/git/puerto.rs:289-296 y tests/git_binario.rs:92-100 (comentarios); docs/adr/F1-8 (adenda, primer parrafo) | implementacion |
| MEN-2 | MENOR | corregido (5c4c7011) | crates/tc2/tests/git_binario.rs:92-182 | implementacion |

### IMP-1 — el test unitario falla en Linux y macOS

El test no esta limitado a Windows y comprueba `padre.is_file()`. Fuera de
Windows `ruta_sin_hooks()` devuelve `/dev/null`, que es un dispositivo de
caracteres, no un fichero regular. `Path::is_file` es `S_ISREG`, asi que
devuelve `false` y el `assert!` revienta con `/dev/null/pre-commit: el padre no es un fichero`.
`.github/workflows/ci.yml` corre `ubuntu-latest` y `macos-latest` ademas de
`windows-latest`: la CI de esas dos plataformas quedaria en rojo.

Reproduccion:
- `wsl -d docker-desktop -e sh -c 'test -f /dev/null && echo FILE || echo NOT_REGULAR_FILE; ls -l /dev/null'`
  imprime `NOT_REGULAR_FILE` y `crw-rw-rw- 1 root root 1,3 /dev/null`.
- En Windows, con la mutacion `if !cfg!(windows)` -> `if true` (que hace que
  Windows devuelva `/dev/null`, igual que Unix con el codigo del autor), el
  test falla exactamente con ese mensaje (`/dev/null/pre-commit: el padre no es un fichero`).
  Es el mismo camino que recorre Unix con el codigo tal cual.
- No pude ejecutarlo en un Linux real (solo hay `docker-desktop` en WSL, sin
  toolchain): la parte que no ejecute es la llamada a Rust, pero `is_file` y
  `test -f` son ambos `S_ISREG`.

Correccion sugerida: `#[cfg(windows)]` en el test, o comprobar `is_file() || padre == Path::new("/dev/null")`
fuera de Windows.

### MEN-1 — los comentarios afirman como hecho algo que no se reproduce

El doc de `sin_hooks` dice «`rev-parse --git-path` lo resuelve en la raiz de
la unidad (`C:\dev\null\pre-commit`)», el comentario del test de integracion
dice «en Windows `rev-parse` resuelve `core.hooksPath=/dev/null` en la raiz de
la unidad» y el primer parrafo de la adenda lo repite. Con Git 2.56.0.windows.4
(las dos builds que hay en la maquina, `/ucrt64/bin/git` y `/cmd/git`)
`rev-parse --git-path hooks/pre-commit` con `/dev/null` devuelve `/dev/null/pre-commit`
(sin `subst` de por medio, una vez con la ruta en la unidad `Y:` de `subst`
tambien), y `git commit` no ejecuta el hook de `Y:\dev\null`. La adenda si lo
confiesa en su segundo parrafo («El ataque de N3 no se reprodujo en esa
version»), asi que es honesta en conjunto; el defecto es que los comentarios
del codigo y el primer parrafo siguen describiendo el ataque como un hecho.
Reformular como «segun la auditoria / en versiones de git que lo resuelvan asi».

### MEN-2 — el test de integracion solo protege contra un valor que nadie reintroduciria

`un_hook_en_la_raiz_de_la_unidad_no_corre_con_guardar` pasa tambien con el
codigo antiguo (`/dev/null`): con la mutacion que devuelve `/dev/null` en
Windows, `git_binario` sigue en 3/3 verde (el unitario IMP-1 si se pone rojo).
La razon es la que la propia adenda cuenta: git 2.56 no resuelve `/dev/null`
en la raiz de la unidad. Por tanto el criterio 2 de la tarea queda cumplido en
su letra, pero el test no distingue antes de despues; solo se pondria rojo con
un valor con letra de unidad (lo que el autor ya declara). No hay accion
obligatoria: conviene que el informe de cierre no lo presente como prueba del
arreglo, solo como control de no regresion.

## Alcance

Ficheros del diff que casan: `crates/tc2/src/git/puerto.rs`,
`crates/tc2/tests/git_binario.rs`. Sin cambios de firma `#[wasm_bindgen]` ni
de tipos que crucen el limite JS-WASM: no aplica. La adenda de
`docs/adr/F1-8-seguridad-modelo-de-amenazas.md` se leyo para valorar la honestidad.

## Reproduccion

- Clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-192-rev-rust`, `CARGO_TARGET_DIR` hermano; borrados al terminar. `subst Y:` quitada. Nada en `C:\dev`.
- `cargo test -p tc2 --locked --lib git::puerto`: 9 passed (en Windows).
- `cargo test -p tc2 --locked --test git_binario --test seguridad`: 3 + 6 passed (en Windows). No se ejecuto fmt, clippy ni build wasm (restriccion de la peticion: solo esas dos ordenes).
- Ataque N3 en un clon con `subst Y:` (hook `pre-commit` en `Y:\dev\null\`), `git -c core.hooksPath=<v> commit`:
  `/dev/null` no ejecuta (`rev-parse` da `nul/pre-commit` con la shell de MSYS, `/dev/null/pre-commit` desde el binario), `\dev\null` no, `//dev/null` no, `Y:\dev\null` si. El ataque de N3 no se reproduce con Git 2.56.0.windows.4; confirmo lo que cuenta la adenda. La adenda lo cuenta con honestidad (limitada por MEN-1).
- Valor nuevo con ruta con espacios y `ñ` (`Y:\Dir ñ con espacios\tc2 ñ.exe`), con prefijo `\\?\`, y `C:\Windows\System32\ntdll.dll`: `git commit` y `git worktree add` salen con 0, sin salida en stderr y sin ejecutar hooks, con ambas builds de git (`/ucrt64/bin/git` y `/cmd/git`, las dos nativas de Windows; no hay git de MSYS con rutas POSIX en la maquina).
- Precedencia: con `core.hooksPath` local a `Y:\dev\null` y `GIT_CONFIG_COUNT/KEY_0/VALUE_0` con el mismo valor, el `-c core.hooksPath=<exe>` gana (el hook no corre); sin `-c`, el mismo entorno si lo ejecuta (control positivo).
- Mutacion propia: `if !cfg!(windows)` -> `if true` en `ruta_sin_hooks`: el unitario se pone rojo (IMP-1), `git_binario` sigue verde (MEN-2). Revertida.
- `std::env::current_exe` en Windows: `GetModuleFileNameW`, ruta normal; `actualizar --cli` renombra `tc2.exe` a `tc2.exe.old` y pone el nuevo en `tc2.exe`: el `OnceLock` guarda la ruta original, que sigue siendo un fichero (el nuevo) tras la sustitucion, y en la ventana entre los dos renombrados un git lanzado por el mismo proceso apuntaria a algo inexistente, sin hook posible salvo que alguien cree un directorio con ese nombre en la carpeta del binario (ya controlaria `tc2`). Sin hallazgo.

## Revisado sin hallazgos

- `OnceLock<OsString>` con `get_or_init` y tests en paralelo: inicializacion idempotente y sin estado mutable; sin carreras.
- Caida a `ntdll.dll` si `current_exe` falla o no es un fichero; `SystemRoot` ausente cae a `C:\Windows`: coherente.
- Un `-c` gana a config local y a `GIT_CONFIG_*` (medido arriba).
- `.arg("-c").arg(sin_hooks())` conserva el `OsString` sin pasar por `&str`, asi que rutas no UTF-8 viajan intactas.
- Sin `unwrap` nuevo fuera de tests.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-2 (el test de integracion pasa tambien con el codigo antiguo; el propio autor lo declara en la adenda, no se oculta)

## Lecturas fuera del contexto permitido

- `.github/workflows/ci.yml` (matriz de sistemas operativos, para IMP-1), `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` (la adenda, para MEN-1) y `crates/tc2/src/actualizar_cli.rs` / `main.rs` (comentarios sobre `.old`, para el borde de `actualizar --cli`).

## Incidente propio

Por un fallo mio de `cd`, un bucle de prueba corrio unos segundos en el repo original y creo 5 commits `t` y los ficheros `f1`..`f5`. Los deshice con `git reset --mixed 6998ef1b` y borre `f1`..`f5`; la rama volvio a `6998ef1b` y no se empujo nada. El unico cambio sin confirmar que queda es `informe-revision-1-code-quality-reviewer.md` (edicion del otro revisor, que ya estaba en el arbol de trabajo).
