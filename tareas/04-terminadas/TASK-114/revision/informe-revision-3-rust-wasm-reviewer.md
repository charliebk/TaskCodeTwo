# Informe de revision — TASK-114 (ronda 3)

- Commit revisado: 9678381 (HEAD de la rama). La peticion indica 1422515: es ancestro de HEAD y entre ambos solo cambian ficheros de `tareas/`; el codigo de `xtask/`, `plugin/` y `crates/` es identico (`git diff` vacio fuera de `tareas/` entre 1422515 y HEAD). El cambio de codigo de esta ronda es ad148d0.
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | xtask/src/lanzadores.rs (fn `plugin` y `los_argumentos_llegan_intactos_por_los_lanzadores_de_windows`, mod `en_windows`) | correccion (ad148d0) |
| MEN-1 | MENOR | corregido | xtask/src/lanzadores.rs (const `RAROS`, `ESPERADO` y `los_argumentos_llegan_intactos_por_los_lanzadores_de_windows`) | correccion (ad148d0) |

Sin hallazgos nuevos. El diff de ad148d0 no abre ningun fallo: el eco y `utility_que_no_carga` se verifican en verde con el codigo real y los mutantes fallan donde deben.

## Verificacion

- IMP-1: el test pasa a ROJO al quitar `$env:PSModulePath = "$PSHOME\Modules"` de `plugin/bin/tc2.ps1` (mutante M1). Resultado: `Cmd frio` sale con `(Some(4), "")` y el error «el comando 'Start-Sleep' se encontro en el modulo 'Microsoft.PowerShell.Utility', pero el modulo no pudo cargarse». Tiempo: 2,4 s. Se cierra IMP-1 de la ronda 2.
- MEN-1: el test pasa a ROJO al romper el escapado de barras finales en `Invoke-Tc2` (mutante M2: se quita `-replace '(\\+)$', '$1$1'` de `plugin/bin/tc2.ps1`). Resultado: `Ps1 frio` sale con `n=8 [a b] [c"d] [] [*] [x&y] [a\] [p q" z\"w a\\ m\\"n] [o]` en lugar de los 10 argumentos esperados. Los casos `a\`, `p q\`, `z\"w`, `a\\` y `m\\"n o` de `RAROS` detectan el fallo. Se cierra MEN-1 de la ronda 2.
- Suite: `cargo test -p xtask lanzadores --locked` sobre el commit 9678381 (codigo identico a ad148d0): 13 pasados, 0 fallidos (136,6 s).
- Mutantes: se aplicaron en el clon con rutas absolutas y el clon se borro al terminar. El repo de trabajo no se toco.

## Regla 4D

- Duplicacion, desviacion, diluvio, disfraz: sin hallazgos nuevos en el diff de ad148d0. `utility_que_no_carga` copia el manifiesto de serie en lugar de reescribirlo a mano, y el test de PSModulePath ya no se queda en verde sin el aislamiento (ver IMP-1).

## Alcance

- Ficheros revisados: `xtask/src/lanzadores.rs` (diff de ad148d0) y `plugin/bin/tc2.ps1` (funcion `Invoke-Tc2` y linea 284, como objeto de los mutantes).
- Limite JS-WASM: sin cambios. El diff no toca `#[wasm_bindgen]` ni tipos que crucen el limite.
- No ejecutado: CI de Windows desde `pwsh`, `cargo fmt`/`clippy` (no se pidieron en esta ronda), `probar-lanzador.sh`.

## Lecturas fuera del contexto permitido

- `plugin/bin/tc2.ps1` (lineas 261-291): para localizar `Invoke-Tc2` y la linea de `PSModulePath` que mutan M1 y M2. Es el fichero que el test lee con `leer_del_repo`, no parte de la lista permitida.

## Lecturas de la tarea

- `tareas/03-en-revision/TASK-114/tarea.md` y `planificacion/`: no leidos en esta ronda (verificacion acotada a IMP-1 y MEN-1).
