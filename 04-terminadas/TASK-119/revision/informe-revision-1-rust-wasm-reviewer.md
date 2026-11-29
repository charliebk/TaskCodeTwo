# Informe de revision — TASK-119 (ronda 1)

- Revisor: rust-wasm-reviewer
- Commit revisado: 67752b8 (HEAD de la rama; el clon esta en 389c1a1, solo anade la peticion)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Fichero | Descripcion | Estado |
|----|-----------|---------|-------------|--------|
| MEN-1 | MENOR | crates/tc2/src/instalacion.rs (`Shell::de_entorno`) | La shell es una heuristica: en Windows, `MSYSTEM` o `SHELL` no vacios dan `Sh`; si no, `PowerShell`. Un PowerShell lanzado desde un entorno que herede `SHELL`/`MSYSTEM` recibe ordenes con `&&` y comillas de `sh`; cmd.exe recibe sintaxis PowerShell. El propio doc-comment lo declara. Sin escenario fallido real medido. | aceptado |
| MEN-2 | MENOR | crates/tc2/src/desinstalar/mod.rs (`orden_borrar`) | Usa `Shell::de_sistema` (siempre PowerShell en Windows) mientras `init` usa `Shell::del_proceso`. Bajo Git Bash en Windows, `desinstalar` propone `Remove-Item`, que `sh` no tiene, y `init` propone ordenes `sh`: dos criterios para la misma persona. Esta documentado como decision D3 de la tarea. | aceptado |

## Alcance

Ficheros que casan con los patrones: desinstalar/mod.rs, doctor/estado.rs, init/aplicar.rs, init/inventario.rs, init/mod.rs, instalacion.rs, tests/init.rs. Limite JS-WASM: no hay `#[wasm_bindgen]` ni cambios de firma exportada; no aplica.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-119-r1`, rama de la tarea, `CARGO_TARGET_DIR` dentro del clon.
- `cargo fmt --check`: limpio (exit 0).
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio.
- `cargo test -p tc2 --locked --test init`: 30 ok. `--test desinstalar`: 24 ok. `--lib`: 481 ok, 2 ignorados. No ejecute la suite completa del workspace ni build wasm32 (el diff solo toca tc2 nativo).
- Prueba a mano en Windows PowerShell 5.1: repo con commit en `trunk` y ruta con espacio, `’` y `'` (`proy ’x'y`); `tc2 init --simular` produjo `git add -- .taskcode/config.yml .gitignore; if ($?) { git commit -m "chore: configura TaskCodeTwo" }`. Pegada con la primera orden fallando, el commit no se ejecuta (el log sigue con 1 commit). El quoting `'C:/x/proy ’’x''y'` evaluado en PowerShell devuelve la ruta original.
- Mutaciones: (a) quitar las comillas tipograficas del doblado -> `comillas_tipograficas_en_powershell` rojo; (b) `merge-base` con codigo distinto de 0 como `SinRelacion` -> `merge_base_con_error_no_es_sin_relacion` rojo. Una tercera mutacion (cambiar el separador de `Sh`) no llego a aplicarse por un fallo del `sed`; no la cuento. `encadenar_por_shell` compara cadenas exactas.

## Revisado sin hallazgos

- `Shell::comillas` (PowerShell y sh), `encadenar` recursivo y casos vacio/uno.
- `Historia::de_merge_base` (0 con sha, 1, otros, -1, 0 vacio) y su uso en `historia_relacionada`: un error pasa a `NoComprobable` y ya no a `SinRelacion`.
- Sin `unwrap`/`panic` nuevos; sin `unsafe`; `Shell` es `Copy`, sin clones.
- 4D: sin duplicacion (el `comillas` antiguo de `Sistema` se elimina, no se copia); sin diluvio; sin disfraz (los tests comprueban cadenas exactas y fallan al mutar). Los candidatos de la peticion (`Shell` vs `shell` de proceso.rs, `de_entorno`, `de_sistema`) son homonimos con otra funcion, no duplicados.

## Lecturas fuera del contexto permitido

- Ninguna; solo grep de los usos de `orden_borrar` y `Sistema::actual()` en crates/tc2/src para comprobar que no queda otro `comillas`.

## Estado de los hallazgos (ronda 1)

- MEN-1: aceptado: heuristica declarada en el doc-comment y en el plan (riesgo aceptado); sin caso real que falle.
- MEN-2: aceptado: es la decision D3 (A) del plan aprobado.
