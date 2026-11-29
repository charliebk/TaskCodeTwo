# Informe de revision — TASK-114 (ronda 2)

- Commit revisado: b1d973e (la peticion citaba c5328541; el codigo de `plugin/` y `xtask/` es identico desde c532854, y los commits posteriores solo tocan `tareas/`)
- Revisor: code-quality-reviewer (verificacion acotada al diff de las correcciones)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | xtask/src/lanzadores.rs (`RAROS`, `los_argumentos_llegan_intactos_por_los_lanzadores_de_windows`) | implementacion |
| MEN-2 | MENOR | aceptado | xtask/src/lanzadores.rs (`en_windows::plugin`, `lanzar`; limpieza con `let _ = remove_dir_all`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — Los tests de los lanzadores no cubren las barras de `Invoke-Tc2`

- Donde: `xtask/src/lanzadores.rs`, la lista `RAROS` (`"a b"`, `c"d`, `""`, `*`, `x&y`) y el test que la usa.
- Que pasa: la correccion de `Invoke-Tc2` (tc2.ps1) duplica las barras que van antes de una comilla y las barras finales de un argumento entre comillas (`(\\*)"` y `(\\+)$`). Ningun test lo ejercita: `RAROS` no tiene ninguna barra.
- Verificado a mano (ver abajo): el escapado es correcto para `a\`, `p q\`, `z\"w` y `a\\`. Es un hueco de cobertura, no un fallo.
- Sugerencia: anadir a `RAROS` (o a un caso aparte) `p q\` y `z\"w` y comprobar el `n=` y cada argumento.

### MEN-2 — Carpetas `tc2-xtask-lanzador-plugin-*` quedan en TEMP tras una pasada verde

- Donde: `xtask/src/lanzadores.rs`, modulo `en_windows` (`plugin`, y el borrado final de cada test con `let _ = std::fs::remove_dir_all(...)`).
- Que pasa: tras `cargo test -p xtask lanzadores` en verde quedaron 4 carpetas `tc2-xtask-lanzador-plugin-<pid>-<n>` en `%TEMP%` (con `aparte/tc2.exe`, `pwsh7/.../u.psm1` y `local-łódź-猫`). Las borre a mano. La causa no esta determinada: el borrado falla en silencio (`let _ =`) y no se ha comprobado si era un proceso aun abierto. Es higiene de pruebas; no afecta a la correccion.
- Sugerencia: no ignorar el error del borrado en los tests de `en_windows`, o comprobar que queda vacio, para que un fallo de limpieza se vea.

## Verificacion de las correcciones

Lo que la ronda anterior pedia en mi dominio, comprobado en el diff de esta ronda (no hay CRITICO ni IMPORTANTE pendiente en mi tabla de la ronda 1):

- `tc2.cmd`, camino frio con `TC2_LANZADOR_RUTA`: `tc2.ps1` escribe la ruta y el `.cmd` la ejecuta con `%*`. Con binario aparte compatible: argumentos intactos, codigo 7, `TEMP` y cache vacios. Con descarga real a `127.0.0.1` en una `LOCALAPPDATA` con `ł` y `小`: instala, ejecuta y pasa los argumentos bien.
- Validacion de `version` con delayed expansion acotada: `"`, `&`, `%`, `!`, `^`, `(`, `)` y `9.9.9 & echo` salen con 3 y el arreglo, en `tc2.cmd` y en `tc2.ps1`. En ningun caso se ejecuta el texto inyectado (`INYECTADO` no aparece en la salida).
- `Install-EnCache`: un hash que no casa sale con 3 y no deja nada (cubierto por el test `la_descarga_de_ps1_...`). La descarga cortada devuelve el error y el lanzador pasa a `Use-Aparte`. Get-Descarga no emite salida, asi que `$sinRed` no se contamina.
- `PSModulePath`: el arreglo se restaura en `finally` antes de `Invoke-Tc2`; no hay regresion en el camino frio. La prueba real (un `pwsh` 7 con su `Microsoft.PowerShell.Utility`) no se ha podido reproducir aqui: `pwsh` no esta instalado. Solo se ha verificado con el modulo falso del test.
- Mensaje de status line (`tc2` sh y `tc2.ps1`): cambio solo de texto; la ruta relativa se sustituye por `$(cd "$dir" && pwd)`. Verificado por lectura.
- `workflows.rs::leer` delega en `instaladores::leer_del_repo`: mismo resultado, tests verdes.

## Ejecutado y lo que NO se ejecuto

Ejecutado, en un clon de `b1d973e` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-114-r2-calidad` (borrado al terminar):

- `cargo test -p xtask lanzadores`: 13 de 13 OK (115 s, incluye los 5 tests `en_windows`).
- `cargo test -p xtask`: 54 de 54 OK (63 s).
- `cargo fmt --all -- --check`: sin diferencias.
- A mano, con un `eco.exe` propio como `tc2.exe` (imprime sus argumentos y sale con 7):
  - camino caliente con `'a b' '' '*' 'x&y' '!' 'c"d'` por `tc2.cmd` y por `tc2.ps1`: `n=6`, todos los argumentos intactos, codigo 7;
  - camino frio por `tc2.cmd` con binario aparte compatible: igual, `TEMP` y cache vacios;
  - camino frio por `tc2.ps1` sin binario aparte y sin red: codigo 4 con el mensaje y el arreglo;
  - `tc2.ps1` con un array de argumentos desde PowerShell (`'a\'`, `'p q\'`, `'z\"w'`, `'a\\'`): correcto;
  - `tc2.ps1` pasado con `-File` desde `cmd` con `"` o barras: la 5.1 pierde las comillas antes de llegar al `.ps1`. Es la limitacion ya conocida (MEN-1 de la ronda 1), no un fallo de esta correccion.
- No ejecutado: `pwsh` 7 real; codepage distinta de 850 (la maquina esta en 850); `tc2.cmd` con delayed expansion activada en el registro del usuario.

## Regla 4D

- Duplicacion: cumple. Las pistas de `servir`, `plugin` y `lanzar` coinciden en nombre con helpers de `crates/tc2/tests`, pero son de otro crate y solo de prueba; no es duplicacion real. `ficheros` sustituye al bloque repetido de `read_dir`, y `leer` en `workflows.rs` ya no duplica la lectura del repo.
- Desviacion: cumple. El comportamiento de los lanzadores sigue el plan; el cambio de `Invoke-Tc2` y de `PSModulePath` responde a la correccion pedida.
- Diluvio: cumple. Los tests nuevos son amplios (unas 350 lineas) pero cada uno prueba un caso de la lista de correcciones.
- Disfraz: cumple. No hay codigo que parezca hacer algo que no hace; el hash de `Install-EnCache` y la validacion de version se ejecutan de verdad en las pruebas.

## Lecturas fuera del contexto permitido

- `crates/distribucion/src/lib.rs` (`cli_lock`): para entender el formato de `cli.lock` que usan los tests y para reproducir el lock a mano.
- `xtask/src/instaladores.rs` (`leer_del_repo`): para comprobar que `workflows.rs::leer` delegue sin cambiar el resultado.
- `crates/tc2/src/version.rs` y `crates/tc2/src/i18n/catalogo/actualizar.rs`, solo con grep: para comprobar que los valores de `arreglo=` de `docs/distribucion/instalar.md` existen en el codigo.

## Notas (fuera de la tabla)

- Estado del repo de trabajo, no del codigo revisado: al empezar la revision, `git status` estaba limpio. A las 10:58, durante la revision, `plugin/bin/tc2.cmd` y `plugin/bin/tc2.ps1` aparecieron modificados sin commit con mutantes: `if ($false)` en la comparacion del sha256, `$argumentos -join` en lugar de `$partes`, `$null` en lugar de `PSModulePath`, y `rem guardia quitado` en `tc2.cmd`. No los he tocado. Conviene restaurarlos (`git checkout -- plugin/bin/tc2.cmd plugin/bin/tc2.ps1`) una vez confirmado que nadie trabaja sobre ellos. Mis pruebas se hicieron sobre el clon limpio de `b1d973e`, asi que no se ven afectadas.
- La peticion cita `c5328541` como HEAD y el repo esta en `b1d973e`; el codigo es el mismo (ver arriba).
- No he lanzado `taskctl veredicto`; el veredicto queda escrito en este informe.

## Estado de los hallazgos (ronda 2)

- MEN-1: corregido (ad148d0). `RAROS` anade `a\`, `p q\`, `z\"w`, `a\` y `m\\"n o` (barras antes de comilla en medio), por `tc2.cmd` y `tc2.ps1`, frio y caliente. Mutantes en `Invoke-Tc2`, ROJO los dos: sin doblar las barras finales (`n=8`) y sin doblar las barras antes de comilla (`n=9`).
- MEN-2: aceptado: pasa a una tarea aparte; los restos solo quedan en TEMP de la maquina que corre los tests.
