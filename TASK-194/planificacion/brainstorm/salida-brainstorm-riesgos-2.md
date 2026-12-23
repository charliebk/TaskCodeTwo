# Brainstorm riesgos — TASK-194, ronda 2

Pregunta: ¿por dónde se rompe esto? Punto de partida: `planificacion/plan-final.md` de la ronda 1. Todo lo que afirmo sale de leer `develop` (1d96b62e): `.github/scripts/primera-tarea.sh`, `.github/scripts/release-ensayo.sh`, `.github/workflows/release.yml`, `instalar/install.sh`, `instalar/install.ps1`, `docs/distribucion/instalar.md` y `crates/tc2/src/plataforma/deteccion.rs`. No he ejecutado el script: lo que depende de ejecutarlo lo marco como **por comprobar**.

## Modos de fallo, ordenados por gravedad

1. **La prueba local en Windows machaca el `tc2.exe` real de la persona y su PATH de usuario.** El canal línea en Windows (`primera-tarea.sh:122-124`) lanza `irm install.ps1 | iex` sin `TC2_INSTALL_DIR`, porque la línea 40 lo borra con `unset`. `install.ps1:190-192` instala entonces en `%LOCALAPPDATA%\taskcodetwo\bin`. En esta máquina hay un `tc2.exe` ahí (9 687 040 bytes, escrito el 2026-12-23 a las 02:32): es el que gobierna esta tarea. El plan de pruebas de la ronda 1 dice "release de ensayo" en local. Si se corre el script entero en Windows, ese `tc2.exe` se sustituye por el build de ensayo y `install.ps1:122` modifica el PATH de usuario, salvo con `TC2_NO_MODIFY_PATH=1`. Si en ese momento hay otro `tc2.exe` en marcha (otra sesión o el panel), la sustitución puede fallar a medias. MEN-4c solo pone un aviso en la cabecera y no impide nada. Escenario: el implementador verifica el criterio 2 en local y, a partir de ahí, `tc2 review` y `tc2 finish` de la TASK-194 corren con otro binario.
   - **Cambio al plan:** en local, correr siempre con `LOCALAPPDATA=<carpeta de pruebas>` y `TC2_NO_MODIFY_PATH=1`. El script usa `$LOCALAPPDATA` en la línea 124 y `powershell.exe` hereda la variable, así que las dos rutas se desvían a la vez. El aviso de MEN-4c debería dar justo esa receta, no solo advertir. Hay que comprobar antes y después que el hash de `%LOCALAPPDATA%\taskcodetwo\bin\tc2.exe` no cambia. **Por comprobar:** si `tc2 doctor/init` escribe además en `%APPDATA%` o en el perfil real. Es el cuarto punto de MEN-4, fuera de alcance, pero afecta a la prueba.

2. **MEN-1 lee el `motivo` equivocado y da un rojo falso, o un verde falso si se relaja.** `paso` toma el primer ` motivo=` de toda la salida (`primera-tarea.sh:157`, `sed ... | head -n 1`). Hoy `motivo=origin` no lo emite `plan`, sino `detectar-plataforma` (`deteccion.rs:19` y `:57`), cuando no entiende la URL del `origin` (un remoto bare local). La línea con el motivo empieza, por tanto, por `detectar-plataforma`, no por `plan`.
   - Si `plan` escribe antes una línea de aviso con ` motivo=`, MEN-1 da rojo aunque el fallo sea el N8 esperado. El formato `instalacion <id> aviso motivo=...` existe en `doctor` (`tests/doctor.rs:270`), y el día que `plan` haga una comprobación previa parecida pasará esto.
   - Si `plan` gana una precondición nueva que falle antes de detectar la plataforma (credenciales, carril, brainstorm), el job se pone en rojo en el primer push. Eso es lo que se busca, pero desde el run 49107490333 (2026-12-13) `plan` ha cambiado mucho (carril, brainstorm, TASK-255).
   - **Cambio al plan:** antes de tocar el script, correr el `tc2` actual de `develop` contra un remoto bare y guardar la salida literal de `plan`. Con esa evidencia se decide si basta el primer ` motivo=` o hay que buscar el de la línea `detectar-plataforma rechazada`. No se debe anclar a `^plan `, porque no casaría.

3. **El `trap` de MEN-4b no borra `$tmp` en Windows porque el shell está dentro.** La línea 138 hace `cd "$tmp/repo"` y nunca vuelve. En el sh de Git, `rm -rf "$tmp"` con el directorio actual dentro de `$tmp` puede fallar ("Device or resource busy"). El fallo es silencioso: el estado de salida del trap `EXIT` no cambia el del script. El caso del plan "`$tmp` borrado en rojo y en éxito" daría verde en bash o dash sobre Linux y fallaría en Windows. **Por comprobar** en el sh de Git. El arreglo barato es `cd /` dentro del trap, antes del `rm`. Un antivirus que aún escanea `$tmp/exe/tc2.exe`, recién bajado, da el mismo síntoma. Si pasa, hay que decírselo a la persona en el momento.

4. **Con MEN-2a, la descarga fallida deja un fichero a medias que en Windows ya es "ejecutable".** Si `ejecutable` hace `bajar ... || return 2` sin borrar nada, `curl -fsSL -o` puede dejar una descarga parcial (`primera-tarea.sh:79`). En Windows, el `chmod +x` de la línea 101 no significa nada: cualquier `.exe` en disco se puede ejecutar. La garantía de "no queda nada" descansa solo en el `rm -f`, así que la rama `return 2` también tiene que hacer `rm -f "$2/$binario"`.
   - Al implementar hay otra trampa. Con `set -eu` (línea 27), algo como `ejecutable ...; r=$?` mata el script antes de llegar a `rojo`: sale con 1 o con 2, sin mensaje. El patrón seguro es `r=0; ejecutable ... || r=$?`.
   - Ojo también con lo contrario: dentro de una función llamada en contexto `||`, `set -e` está desactivado. Un `mkdir -p` que falla en la línea 94 acabaría como "no se pudo bajar el binario", un mensaje que engaña, aunque solo sea eso.

5. **El alias derivado no coincide con el de la matriz y el canal ejecutable prueba otro binario.** El plan mapea `$so=windows` siempre a `win-x64`. En un `windows-11-arm`, o con el Git nativo de arm64 (`uname -m` = `aarch64`), se elegiría el binario x64. Correría bajo emulación y la comprobación `tc2 --version` (línea 106) daría verde con el binario que no toca. En macOS, `install.sh:128-133` corrige Rosetta y el plan no copia esa corrección: un shell x64 en un Mac arm64 elegiría `darwin-x64` en el canal ejecutable y `darwin-arm64` en el canal línea. Hoy no muerde, porque el job `primera-tarea` solo corre en `win-x64`, `darwin-arm64` y `linux-x64` (`release.yml:247-250`). Basta que mañana se amplíe la matriz.
   - **Cambio al plan:** un `uname` que no esté en la tabla, o Windows con un `uname -m` que no sea `x86_64`, tiene que dar `rojo "sistema sin alias: $(uname -s)/$(uname -m)"`. No debe caer en un valor por defecto.

6. **La selección por sufijo nunca se ejerce en CI con más de una línea.** El job baja solo `bin-${{ matrix.alias }}` (`release.yml:258-261`) y `ensayo_montar` concatena sus `.sha256` (`release-ensayo.sh:26`). El `SHA256SUMS` del job tiene, por tanto, una sola línea, y con ella `head -n 1` y el sufijo dan lo mismo. La ronda 1 ya lo acepta como riesgo; lo confirmo con la evidencia de dónde sale esa línea única. El `SHA256SUMS` real son los 6 `.sha256`, ordenados con `LC_ALL=C sort -k 2` (`release.yml:451`). Con el `head -n 1` de hoy, contra una release publicada, saldría siempre `darwin-arm64`. Ese es el bug real que cierra MEN-4.

7. **MEN-5 publica una afirmación falsa.** El plan escribe "`win-arm64`, `darwin-x64` y `linux-arm64`, que `install.sh` detecta y ningún job prueba". Las dos mitades fallan:
   - `install.sh:139-141` rechaza Windows. `win-arm64` lo instala `install.ps1`.
   - `instaladores-ensayo` (`release.yml:191-198`) y `actualizar-ensayo` (`:306-311`) sí prueban la línea en los seis alias.

   Lo que no se prueba en esos tres sistemas es la primera tarea, es decir, el job `primera-tarea`. Un doc falso en "No verificado" deja `instalar.md` peor que antes.

## Estados intermedios y fallos parciales

- **Muere entre las líneas 123 y 131 (Windows).** `tc2.exe` queda sustituido en `%LOCALAPPDATA%` y el PATH de usuario cambiado, y nada lo revierte: el `trap` de MEN-4b solo cubre `$tmp`. En el runner da igual porque se tira; en una máquina real, no. Hay que dejarlo dicho en el aviso de MEN-4c.
- **`SIGKILL` o `timeout-minutes: 20` del job.** El `trap` no corre y quedan `$tmp` y el servidor Python del paso del workflow. En CI no importa. En local, `ensayo_servir` deja el `python` en segundo plano (`release-ensayo.sh:40-72`) y el script de prueba tiene que hacer `kill "$ENSAYO_SERVIDOR"`. Si no, en Windows ese proceso bloquea el borrado de la carpeta de pruebas al cerrar la tarea.
- **Dos ejecuciones a la vez en la misma máquina.**
  - Puerto 8765: `ensayo_servir` solo espera a que `/SHA256SUMS` responda (`release-ensayo.sh:73-77`). Si otro agente o revisor ya sirve otra release en 8765, la prueba usa el `SHA256SUMS` ajeno y da un verde o un rojo que no le corresponden. En local hay que usar un puerto propio por ejecución (regla "no solapar verificaciones").
  - `%LOCALAPPDATA%\taskcodetwo\bin\tc2.exe`: dos instalaciones sobre el mismo fichero, una de ellas con el `.exe` en marcha.
  - `$tmp` no choca, porque lo crea `mktemp -d`.
- **`trap` en `INT`.** El patrón `install.sh:303-304` hace `exit 1` dentro del trap de `INT`, y eso vuelve a disparar el de `EXIT`. El `rm -rf` corre dos veces y no pasa nada. Confirmo el patrón. Solo falta el `cd /` del punto 3.
- **El `trap` borra la evidencia.** Con `$tmp` borrado en rojo, se pierde `$tmp/salida` (la salida completa de `init`, `new` o `plan`). Solo quedan las 3 líneas del `tail -n 3` (`:151`, `:155`). Para depurar un MEN-1 rojo en CI interesa imprimir entera `$tmp/salida` antes de `rojo` cuando `tope=plan` y el motivo no casa.

## Compatibilidad hacia atrás

- **Contrato `Uso:` y `release.yml`.** Sin cambios: siguen los 3 argumentos (`primera-tarea.sh:29-32`; llamadas en `release.yml:274` y `:286`). Confirmo que la ronda 1 hace bien en descartar pasar el alias por argumento.
- **Línea final `primera-tarea ok ... motivo=M`.** Nadie la lee con máquina: solo aparece en `instalar.md`, `PLAN-CIERRE.md`, `release.yml` y el propio script, y no hay parser. Si se mantiene el formato, no se rompe nada.
- **Runs anteriores.** La tabla de `instalar.md:471-476` cita el run 49107490333, que corrió la versión anterior del script. Tras el cambio, esa evidencia ya no cubre MEN-1 ni MEN-4. Hay que decirlo, o actualizar el run cuando el job pase.
- **Releases ya publicadas (`v0.1.0-rc.1`).** Tienen nombres como `tc2-0.1.0-rc.1-<alias>` (TASK-193b, `install.sh:309-316`). La coincidencia por sufijo `-<alias>[.exe]` también los encuentra. Si algún `SHA256SUMS` trajera a la vez `tc2-0.1.0-<alias>` y `tc2-0.1.0-rc.1-<alias>`, saldrían dos líneas y el script daría rojo. Es un fallo seguro.

## Vuelta atrás

- Todo el cambio son dos ficheros de texto en una rama. Se deshace con `git revert` y nada queda inservible: ni datos, ni formato, ni migración.
- Un MEN-1 en rojo no bloquea una release: `publicar` depende de `humo`, `instaladores-ensayo`, `actualizar-ensayo` y `lanzador-ensayo`, no de `primera-tarea` (`release.yml:427`). Tampoco hay ningún ruleset en el repo que nombre `primera-tarea` (el grep fuera de `tareas/` solo da los 4 ficheros citados). La contrapartida es que el rojo se puede ignorar en un tag. El `## Resultado` debería decir que un rojo de este job se mira antes de publicar.
- Lo único que no se deshace con un revert es lo del punto 1: un `tc2.exe` o un PATH machacados en una máquina real durante una prueba. Para eso no hay vuelta atrás, solo prevención: antes de la prueba se copia el `tc2.exe` y se guarda su hash.

## El riesgo que más me preocupa

**El punto 1: verificar en local en Windows con el script entero sustituye el `tc2.exe` de `%LOCALAPPDATA%\taskcodetwo\bin`, que es el que gobierna esta misma tarea, y toca el PATH de usuario.** El `unset TC2_INSTALL_DIR` de la línea 40 impide redirigirlo de la forma obvia. Así que la prueba se corre con `LOCALAPPDATA=<carpeta de pruebas>` y `TC2_NO_MODIFY_PATH=1`, comprobando el hash de ese `tc2.exe` antes y después. Esa misma receta va en el aviso de MEN-4c.
