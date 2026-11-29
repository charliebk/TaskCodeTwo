# Informe de revision — TASK-114 (ronda 1)

- Commit revisado: 68c163bd8a991a72c346bd3d964eabdfea5797d2
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

Alcance: lanzadores del plugin (`plugin/bin/tc2`, `tc2.cmd`, `tc2.ps1`), `.github/scripts/probar-lanzador.sh`, jobs `cli-lock-ensayo` y `lanzador-ensayo` de `release.yml`, cambios de `install.sh`/`install.ps1`, `.gitattributes` y el texto de arreglo de `version.rs`. Pase generico completo (no llegue por exceso de dominios).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | plugin/bin/tc2.ps1:1085 (y tc2.cmd:832, tc2/sh en Windows) | implementacion |
| MEN-2 | MENOR | aceptado | plugin/bin/tc2:707, plugin/bin/tc2.ps1:887 | implementacion |
| MEN-3 | MENOR | corregido | plugin/bin/tc2:771 | implementacion |
| MEN-4 | MENOR | corregido | plugin/bin/tc2.cmd:824 | implementacion |
| MEN-5 | MENOR | aceptado | .github/scripts/probar-lanzador.sh:40 | implementacion |
| MEN-6 | MENOR | corregido | plugin/bin/tc2.ps1:1058 / xtask/src/lanzadores.rs | implementacion |
| MEN-7 | MENOR | aceptado | crates/tc2/src/version.rs:150-160 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — El camino PowerShell no conserva comillas ni argumentos vacios
- Donde: `plugin/bin/tc2.ps1:1085` (`& $tc2.Exe @args`) y la cadena `-File tc2.ps1 %*` de `tc2.cmd:832` y de `plugin/bin/tc2:758`.
- Que pasa: la cabecera de los tres lanzadores promete "los mismos argumentos", pero en Windows PowerShell 5.1 una comilla doble dentro de un argumento se pierde y un argumento vacio se descarta (limitacion conocida de la 5.1 al llamar a un nativo). Solo afecta al primer uso de cada version (camino frio: lo hace `tc2.ps1`) y a quien invoque `tc2.ps1` directamente; el camino caliente de `tc2.cmd` y del sh es correcto.
- Reproduccion: con un `eco.exe` (imprime sus argumentos entre corchetes y sale con 7) como `tc2.exe` de la cache y cli.lock apuntando a su sha256, servido en 127.0.0.1:
  - caliente via cmd `tc2.cmd 'a b' 'c"d' '' '*' 'x&y'` da `n=5 [a b] [c"d] [] [*] [x&y]`, salida 7 (correcto);
  - caliente via sh de Git: igual, correcto;
  - frio via cmd, `tc2.ps1` directo y `tc2.ps1` caliente: `n=2 [a b] [cd  * x&y]`, salida 7. Desde un `t.ps1` en PowerShell con `& tc2.ps1 'a b' 'c"d' '' 'x y"z' 'plain'` da `n=4 [a b] [cd  x] [yz] [plain]`; llamando a `eco.exe` directamente desde PowerShell sale lo mismo, es decir, es la 5.1, no el codigo.
- Impacto: un argumento con `"` (p. ej. un JSON pasado por argv) o `''` cambia de significado solo en el primer uso de una version. Poco probable, pero silencioso.
- Sugerencia: documentar la limitacion en la cabecera de `tc2.ps1` (y quitar "los mismos argumentos" del camino frio), o lanzar con `System.Diagnostics.Process` y los argumentos escapados a mano. No justifica ronda 2.

### MEN-2 — La descarga no tiene limite de espera
- Donde: `plugin/bin/tc2:707` (`descargar`, `curl -fsSL ... --retry 3` sin `--connect-timeout`/`--max-time`) y `plugin/bin/tc2.ps1:887` (`Invoke-WebRequest` con 3 intentos y 2 s entre ellos).
- Que pasa: son copia literal del instalador, pensado para una persona delante; aqui se ejecuta desde un hook del plugin. Con una red que no responde (portal cautivo, filtrado silencioso) el primer uso de una version espera lo que tarden los tiempos por defecto de curl o de la 5.1.
- Reproduccion: no verificado (necesita una red que descarte paquetes). Lo que si se comprobo: con conexion rechazada (127.0.0.1:9) falla al instante y sale con 4 y el arreglo (`rc=4`), y con un tc2 aparte que rechaza `compatible` sale con 3 y su linea.
- Impacto: un hook colgado hasta el tiempo maximo del hook, solo en la primera ejecucion de cada version y sin red util.
- Sugerencia: si se quiere acotar, hacerlo en `install.sh`/`install.ps1` y en el lanzador a la vez (la copia byte a byte lo exige) en una tarea aparte.

### MEN-3 — El mensaje de la status line promete un hook que aun no existe y muestra una ruta relativa
- Donde: `plugin/bin/tc2:771-772` y `plugin/bin/tc2.ps1:1017`.
- Que pasa: con la cache vacia y sin tc2 aparte, `tc2 estado --stdin` sale con 3 y dice "arreglo: lo baja el primer hook de la sesion, o ejecuta: 'pl/bin/tc2' version". En esta tarea no hay ningun hook en `plugin/` y la ruta sale tal como se invoco (relativa si se invoco asi).
- Reproduccion: `XDG_CACHE_HOME=<vacia> sh pl/bin/tc2 estado --stdin` (con `uname` falseado a Linux) imprime esa linea y sale con 3.
- Impacto: el texto depende de una tarea posterior; hasta entonces la unica via que funciona es la segunda.
- Sugerencia: dejar solo "ejecuta: <ruta absoluta> version" hasta que exista el hook, o anotar la dependencia en la tarea que lo cree.

### MEN-4 — `tc2.cmd` con una version que lleve `&` o `"` muere en cmd en vez de delegar en `tc2.ps1`
- Donde: `plugin/bin/tc2.cmd:824` (`set "tc2_v=%%~b"`).
- Que pasa: la cabecera dice que cualquier version fuera de `[0-9A-Za-z.-]` se delega en `tc2.ps1` para validarla y dar el mensaje. Con `version: "9.9.9" & echo PWNED` cmd aborta con "No se esperaba & en este momento." y salida 255 (no se ejecuto `echo PWNED`).
- Reproduccion: cli.lock con esa linea, `cmd /d /c tc2.cmd hola` da `rc=255`. Con CRLF en cli.lock y con ruta del plugin con espacios y parentesis funciona (`n=1 [hola]`, salida 7).
- Impacto: el cli.lock lo escribe `cargo xtask cli-lock`, que valida la version; solo un fichero editado a mano lo provoca, y no hay ejecucion. Solo cambia el mensaje de error.
- Sugerencia: aceptarlo (documentar) o reescribir la lectura con `set /p` sobre una linea ya acotada; no merece complicar el .cmd.

### MEN-5 — Tercera copia de `rojo()` en los ensayos
- Donde: `.github/scripts/probar-lanzador.sh:40` (iguales: `probar-actualizar.sh:34`, `probar-instalador.sh:42`; `release-ensayo.sh` ya tiene `ensayo_rojo`).
- Que pasa: la misma funcion de tres lineas con solo el prefijo del mensaje distinto. No se puede nombrar una incoherencia concreta que produzca tocar una sola copia, asi que es duplicacion sin consecuencia demostrable.
- Impacto: ninguno hoy.
- Sugerencia: si se toca `release-ensayo.sh`, una `ensayo_rojo` con prefijo parametrizable. Se propone no corregir en esta tarea.

### MEN-6 — La comparacion del hash de `tc2.ps1` no la ve ninguna prueba local
- Donde: `plugin/bin/tc2.ps1:1058-1061` (`if ($real -cne $lock.sha256)`).
- Que pasa: mutacion hecha. En `plugin/bin/tc2` sustituir `if [ "$ic_real" != "$2" ]` por `if false` pone en rojo `la_descarga_solo_deja_en_la_cache_un_binario_comprobado` (1 fallo de 9, bien). Pero sustituir en `tc2.ps1` `if ($real -cne $lock.sha256)` por `if ($false)` deja las 9 pruebas de xtask en verde, y con ese lanzador mutado un cli.lock con hash alterado instala el binario (`c7/taskcodetwo/cli/9.9.9/tc2.exe` presente, salida del binario). Solo `lanzador-ensayo` (seccion "Hash alterado" de `probar-lanzador.sh`, que en Windows ejercita `cmd`->`tc2.ps1`) lo cazaria, y solo en la CI.
- Impacto: la proteccion central del lanzador de Windows depende de un unico ensayo de CI; no hay red de regresion en `cargo test`.
- Sugerencia: una prueba de xtask que ejecute el tramo de descarga de `tc2.ps1` con `Get-Descarga` falsa (como ya se hace con `Get-FileHash` falso) o aceptar que la cubre la CI. El guion de CI esta verde segun `tarea.md`, asi que es red de segunda linea.

### MEN-7 — Dos vocabularios en la clave `arreglo` de `compatible`
- Donde: `crates/tc2/src/version.rs:150-160`.
- Que pasa: `arreglo` toma `tc2 actualizar --cli` (un comando, con espacios codificados) en un caso y `actualizar-el-plugin` / `actualizar-con-el-gestor` (identificadores) en los otros. Quien consuma la linea con `motivo=protocolo-incompatible` tiene que reconocer ambas formas.
- Reproduccion: `la prueba el_arreglo_depende_de_la_direccion_y_del_modo` fija las cuatro formas tal cual; el ensayo C2 espera la del comando (`arreglo=tc2%20actualizar%20--cli`).
- Impacto: ninguno hoy (el lanzador solo reenvia la salida); el texto humano del diagnostico si es coherente (comillas con el comando o la accion).
- Sugerencia: documentar en la tarea de la 2.0 que la clave es mixta, o unificarla en una tarea de hooks cuando haya un consumidor.

## Que se ejecuto y lo que NO se ejecuto

Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-114-r1-calidad` (borrado al terminar), `CARGO_TARGET_DIR` dentro del clon, Windows 11 con el sh de Git y PowerShell 5.1; no hay `pwsh`.

- `cargo test -p xtask lanzadores`: 9 pruebas, 9 ok. Es solo el modulo de los lanzadores, no la suite entera (la peticion no traia verificacion de la ronda y no corri la suite completa del workspace; la puerta completa build/clippy/fmt no la ejecute, solo compile `tc2` y `xtask`).
- Mutacion en `plugin/bin/tc2` (hash comparado siempre igual): rojo en 1 prueba, restaurado con `git checkout`. Mutacion equivalente en `tc2.ps1`: sobrevive a xtask (MEN-6), copia mutada solo en la carpeta de pruebas.
- Con `uname` falseado a Linux/x86_64 y un "binario" `sh` servido por `python -m http.server` en 127.0.0.1, el lanzador sh: primer uso baja a `cli/<v>/tc2` sin temporales (`find -type f`), argumentos `'a b' 'c"d' '' '*' 'x&y' "it's"` llegan intactos y sale con el codigo 7; segunda ejecucion caliente; hash alterado: salida 3, "no casa con cli.lock", ningun fichero en la cache; CRLF en cli.lock y sin salto final: funcionan; versiones `9.9`, `9.9.9.9`, `../../x`, `9.9.9-`, `1234567890.0.0`, `9.9.9;id`, `9.9.9-a/b`: todas salida 3 sin tocar la cache; `formato: 2`, `base_url` http, cli.lock sin la fila del target, cli.lock vacio: salida 3 con mensaje; `TC2_BASE_URL` con `@`: salida 3; sin red con tc2 aparte que rechaza `compatible`: sale con 3 y reenvia su linea; sin red y sin aparte: salida 4 con URL y ruta; invocacion relativa `cd bin; sh tc2`: bien.
- Windows: `tc2.cmd` con una ruta de plugin con espacios y parentesis, cli.lock con CRLF, version con `&` (MEN-4), hash alterado (salida 3, nada en la cache), camino frio con el eco.exe servido en 127.0.0.1 (descarga, comprueba y ejecuta con salida 7), camino caliente con argumentos raros (MEN-1), `tc2.ps1` directo y desde un `.ps1`, y el sh de Git en Windows (caliente).
- `.gitattributes`: `git check-attr` y `git ls-files --eol` dan `tc2` lf, `tc2.ps1` lf y `tc2.cmd` crlf en el arbol de trabajo (i/lf, w/crlf); correcto.
- NO verificado: `.github/scripts/probar-lanzador.sh` entero en esta maquina. Lo lance con 6 builds falsos y un `cli.lock` de `cargo xtask cli-lock`; el primer caso (`tc2.cmd` -> `tc2.ps1` -> tc2.exe real de debug, 19 MB) se quedo colgado minutos con el `tc2.exe` recien escrito en `%TEMP%`, sin consumir CPU, tambien al ejecutarlo a mano desde la cache de ese ensayo; el mismo binario descargado a una carpeta de mi clon corrio en 9,7 s. Lo atribuyo a la maquina (analisis del antivirus de un ejecutable nuevo en `%TEMP%`), no al codigo, pero no lo he demostrado. Por eso las secciones 1-4 del guion no se vieron correr completas aqui; las he sustituido por los casos manuales de arriba, que cubren las mismas condiciones salvo "no queda ningun temporal tras el camino frio de ps1" (comprobado a mano para sh y para cmd con `find` en la cache). Para las plataformas macOS y Linux reales y la CI no hay evidencia propia: me apoyo en que `tarea.md` cita las tres ejecuciones de `lanzador-ensayo` en verde (46246375508), sin verificarlas.
- Lectura estatica sin hallazgo: `usar_aparte` (bucle de PATH con `set -f`, salto de la carpeta propia, `TC2_LANZADOR_APARTE` contra bucles), `instalar_en_cache` (temporal con pid junto al destino, `mv -f` atomico, trap de INT/TERM), `release.yml` (los dos jobs nuevos, `needs` de `publicar`, `paths` con `plugin/**`, sparse-checkout con `.github/scripts` y `plugin`), instaladores (`base_admitida`, validacion de 64 hex y la barra invertida de GNU).
- Detalle sin hallazgo propio: tras un fallo de descarga quedan carpetas vacias `cli/<v>/` en la cache (el ensayo cuenta ficheros, no carpetas); inocuo.

## Regla 4D

- Duplicacion: MEN-5 (rojo); las copias de funciones entre `install.sh`/`install.ps1` y los lanzadores, y los cuatro lectores de `cli.lock` y de la regla de version, estan acotados por las pruebas de igualdad byte a byte y de contrato de xtask (que pasan); candidatos `leer_del_repo` ~ `leer`: es un envoltorio, no duplicacion; `lanzar`/`leer`/`Fallo`/`temporal`/`powershell` de la lista de candidatos: nombres que coinciden con otros de crates distintos, sin misma decision escrita dos veces.
- Desviacion: cumple (el cambio de `version.rs`, `grafo.rs`, `github.rs` y los tests previos de CI aparecen como commits propios de la tarea con motivo; los de `crates/` no estan en mi dominio y no los juzgo).
- Diluvio: cumple.
- Disfraz: MEN-6 (la proteccion del hash de `tc2.ps1` no tiene prueba local que se ponga roja); el resto de pruebas mutadas o leidas aseveran el comportamiento.

## Lecturas fuera del contexto permitido

- `xtask/src/lanzadores.rs`, `xtask/src/instaladores.rs`, `crates/tc2/src/version.rs` y su catalogo `actualizar.rs`: para entender que cubren las pruebas y el texto de arreglo, que la peticion cita en el foco pero no en la lista.
- `.github/scripts/release-ensayo.sh`, `probar-actualizar.sh`, `probar-instalador.sh`: para el candidato 4D `rojo` y para montar el ensayo.
- `tareas/03-en-revision/TASK-114/tarea.md`: solo para confirmar que no hay `plugin/cli.lock` por la decision D4.
- `~/.claude/plugins/.../task-workflow/revision.md`: formato de informe.

## Veredicto

Aprobada con correcciones: ningun CRITICO ni IMPORTANTE; 7 MENOR documentados (MEN-1 a MEN-7), ninguno bloquea el cierre.

## Estado de los hallazgos (ronda 1)

- MEN-1: corregido (ea573cc, 1d40b1c)
- MEN-2: aceptado: la descarga es copia byte a byte de la del instalador, atada por test; acotarla cambia las dos y queda fuera de esta tarea; la status line nunca descarga
- MEN-3: corregido (ea573cc)
- MEN-4: corregido (ea573cc)
- MEN-5: aceptado: tercera copia de rojo() en un guion de CI autonomo, sin incoherencia demostrable
- MEN-6: corregido (ea573cc)
- MEN-7: aceptado: es la convencion existente (ciclo y dueno usan `tc2 actualizar`, doctor usa identificadores); unificarla seria otra tarea
