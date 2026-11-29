# Informe de revision — TASK-114 (ronda 2)

- Commit revisado: b1d973e (HEAD de la rama). La peticion indica c5328541: es ancestro de HEAD y entre ambos solo cambian ficheros de `tareas/`; el codigo es identico (`git diff --stat` vacio fuera de `tareas/`).
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | xtask/src/lanzadores.rs (fn `plugin` y `los_argumentos_llegan_intactos_por_los_lanzadores_de_windows`, mod `en_windows`) | correccion |

### IMP-1 — El fixture del PSModulePath no ejercita el aislamiento: el test sigue verde sin el (Disfraz)

La correccion de `tc2.ps1` (1d40b1c, c532854) anade `$env:PSModulePath = "$PSHOME\Modules"` mientras se elige el binario, y el test nuevo `plugin()` pone un `Microsoft.PowerShell.Utility` falso en `pwsh7/` delante del PSModulePath. Quitando la linea del aislamiento (mutante M1, aplicado en disco y comprobado), `los_argumentos_llegan_intactos_por_los_lanzadores_de_windows` sigue en verde (1 ejecucion valida, 137 s). Es decir: el test no distingue el comportamiento corregido del revertido.

Lo que sí consta: con ese mismo modulo falso, `Get-FileHash` falla con `powershell.exe -File` y con `-Command` (reproduccion manual con el PSModulePath del fixture), asi que el fixture seria capaz de detectar el fallo. No he aislado por que el test no lo llega a ejercitar. La justificacion de la propia prueba ("el caso real lo prueba la CI de Windows, que corre estas pruebas desde pwsh") no la he verificado: la CI no se ha ejecutado aqui.

Arreglo: que el test falle sin el aislamiento (por ejemplo, comprobar en el lanzador que el modulo cargado es el de serie, o que `Get-FileHash` resuelve a `$PSHOME`), y repetir M1 para ver el rojo.

## Regla 4D

- Duplicacion: sin duplicacion nueva relevante. `ficheros` extrae el helper repetido de las pruebas. `Install-EnCache` de `tc2.ps1` es la copia del `instalar_en_cache` de `tc2` (sh); no he comprobado si la atan los tests de copias.
- Desviacion: no.
- Diluvio: `mod en_windows` anade unas 350 lineas de infraestructura de prueba (eco compilado, servidor HTTP local, fixture de plugin). Es proporcionado a lo que prueba y no es una capa de produccion: no se marca.
- Disfraz: IMP-1. El test existe, pero pasa con el comportamiento revertido.

## Alcance

- Ficheros del diff de la ronda 2 que casan con los patrones: `xtask/src/lanzadores.rs`, `xtask/src/workflows.rs` (cuerpo de `leer`, que delega en `leer_del_repo`). Los lanzadores `plugin/bin/tc2.cmd` y `plugin/bin/tc2.ps1` entran por su contenido de Windows (y el cambio de `tc2` sh es solo un texto de mensaje). `docs/distribucion/instalar.md` es doc, no codigo.
- Limite JS-WASM: sin cambios. El diff no toca firmas `#[wasm_bindgen]` ni tipos que crucen el limite, y el crate no se compila a `wasm32` en esta tarea.
- Hallazgos MENOR de la ronda 1: no reverificados, como indica la peticion. MEN-2 y MEN-3 los cubren ademas los tests de xtask, que estan verdes.

## Reproduccion

- Clon del repo local en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-114-r2-rust`, rama de la tarea, `CARGO_TARGET_DIR` dentro del clon. Carpeta borrada al terminar.
- `cargo fmt --all --check`: OK.
- `cargo clippy -p xtask --all-targets --locked -- -D warnings`: OK. Solo `xtask`: esta ronda no cambia codigo de otros crates.
- `cargo test -p xtask lanzadores --locked`: 13 pasados, 0 fallidos (113 s). Incluye los 9 tests de la ronda 1 y los 4 de Windows (`tc2.cmd` y `tc2.ps1`, frio y caliente, con `"`, `&`, `%` y `!` en `cli.lock`).
- Mutaciones (en el clon, rutas absolutas, comprobadas en disco; el clon se restauro con `git checkout` tras cada una):
  - M1: quitar `$env:PSModulePath = "$PSHOME\Modules"` de `tc2.ps1`: `los_argumentos_llegan...` **verde** (IMP-1).
  - M2: `Invoke-Tc2` sin escapado (`$info.Arguments = $argumentos -join ' '`): **rojo** (85 s).
  - M3: quitar la comprobacion de sha256 en `Install-EnCache`: **rojo** en 3 de 3 ejecuciones (`la_descarga_de_ps1_solo_deja_en_la_cache_un_binario_comprobado`). Sobre el clon sin mutar, 3 de 3 verdes.
  - M4: quitar la guardia `if defined tc2_mal goto frio` de `tc2.cmd`: **rojo** (`tc2_cmd_con_una_version_rara_delega_en_tc2_ps1`).
- Observaciones no reproducidas (no las trato como hallazgo): (a) una vez, sobre el clon sin mutar, `la_descarga_de_ps1` salio en rojo; en seis ejecuciones posteriores sin mutar salio en verde. (b) Una ejecucion de `los_argumentos_llegan` tardo mas de 8 minutos; con M2 aplicada termina en 85 s. No lo he reproducido en limpio.
- Incidencia de la propia revision: las primeras escrituras de mutacion usaron rutas relativas en `[IO.File]`, que .NET resuelve contra el directorio del proceso, no contra el `Set-Location`. Esas escrituras cayeron en el repo de trabajo y no en el clon, asi que aquellas primeras M1, M3 y M4 probaron codigo sin mutar y no valen; se repitieron con rutas absolutas (resultados de arriba). El repo de trabajo quedo con esos mutantes y se restauro con `git checkout -- plugin/bin/tc2.cmd plugin/bin/tc2.ps1`: su diff era solo esos cambios. El otro fichero pendiente del repo (`informe-revision-2-code-quality-reviewer.md`) no es mio y no lo he tocado.
- No ejecutado: CI de Windows (`pwsh`), `probar-lanzador.sh`, compilacion a `wasm32` (no aplica).

## Lecturas fuera del contexto permitido

- `xtask/src/instaladores.rs` (`leer_del_repo`): para comprobar que las pruebas leen los ficheros del repo en tiempo de ejecucion y que las mutaciones llegan a los tests.
- `tareas/03-en-revision/TASK-114/revision/informe-revision-1-rust-wasm-reviewer.md`: para la lista de pendientes de la ronda 1, que la peticion no trae en su tabla.
- `tareas/03-en-revision/TASK-114/tarea.md`: no leido en esta ronda.

## Revisado sin hallazgos

- `tc2.ps1`, `Install-EnCache`: `Get-Descarga` no emite salida al pipeline (`return` sin valor, `Invoke-WebRequest -OutFile`), asi que el retorno de la funcion no se contamina. Los errores de descarga y de sha256 siguen su camino.
- `tc2.ps1`, `Invoke-Tc2`: el escapado de comillas, de barras antes de comilla y de barras finales es correcto (revisado a mano); M2 lo detecta.
- `tc2.cmd`: la expansion retardada solo en la lectura de `cli.lock` y la guardia de version funcionan; M4 lo detecta.
- Hallazgo MENOR de la ronda 1 sobre `cli.lock` con `"` o `&` (MEN-3): `tc2_cmd_con_una_version_rara_delega_en_tc2_ps1` pasa con cinco versiones y sale con 3 y el arreglo.
- `cargo fmt` y `cargo clippy` sobre `xtask`: sin avisos.

## Estado de los hallazgos (ronda 2)

- IMP-1: corregido (ad148d0). Causa: el `Microsoft.PowerShell.Utility` falso solo exportaba `Get-FileHash`, `Invoke-WebRequest` y `New-Object`; en el camino frio fallaba el primer `Invoke-WebRequest`, el `Start-Sleep` del reintento de `Get-Descarga` (que el falso no exportaba) autocargaba el `Utility` de serie y con el ya funcionaban la descarga y `Get-FileHash`. Ahora `utility_que_no_carga` copia el manifiesto de serie de la 5.1 (exporta lo mismo) con `NestedModules` cambiado por un `u.psm1` que lanza un error, y el eco imprime `pwsh7=true` si su PSModulePath empieza por la carpeta de quien lanza. Mutantes, todos ROJO: sin `$env:PSModulePath = "$PSHOME\Modules"` (Cmd frio sale con 4: «'Start-Sleep' ... el modulo no pudo cargarse»), sin devolver `$psModulePath` en el `finally` (Ps1 frio, `pwsh7=false`).
