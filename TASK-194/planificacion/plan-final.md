# Plan final â€” TASK-194: primera-tarea.sh, MENORES de la revision de TASK-071a (ronda 2, carril riesgo-alto)

Duracion estimada: 70 min
Senales: 2 ficheros (`.github/scripts/primera-tarea.sh`, `docs/distribucion/instalar.md`); `release.yml` no cambia. Sin Rust de producto. Script POSIX sh de 170 lineas: unas 35 lineas nuevas o cambiadas. Lo que sube respecto a la ronda 1 (45 min) es la verificacion: dos arneses locales aislados (A con el `tc2.exe` real compilado en un target propio, B con dobles de `uname`, `reg`, `sysctl`, `curl` y `tc2`), unos 20 casos con su mutacion y el job de CI tras el push. Complejidad simple (declarada y heuristica coinciden). No se trocea: no pasa de 60 min y la memoria "ciclo corto" pide no alargarla.

Entradas consolidadas: las cuatro salidas de la ronda 2 (arquitectura, riesgos, testing, dominio), todas presentes y rellenas, y el plan de la ronda 1. No existe `brainstorm/cambios-pedidos-1.md`: no hay cambios pedidos por la persona que atender. Este plan sustituye entero al de la ronda 1.

## Que cambia respecto a la ronda 1

1. **MEN-5 estaba mal redactado** (lo detectan los cuatro roles por separado, con citas distintas): `win-arm64`, `darwin-x64` y `linux-arm64` SI los prueban `humo`, `instaladores-ensayo`, `actualizar-ensayo`, `verificar-release` y `verificar-instaladores` (`release.yml:150-155, 190-198, 306-311, 492-497, 543-550`); solo faltan en la matriz de `primera-tarea` (`release.yml:247-250`). Y `win-arm64` no lo detecta `install.sh` (que rechaza Windows, `install.sh:139-141`), sino `install.ps1`. La vineta dice ahora "fuera de la matriz de `primera-tarea`" (dominio, testing, riesgos, arquitectura).
2. **El alias ya no es `win-x64` fijo ni `uname` a secas**: se copia la regla de Rosetta de `install.sh:128-133` y, en Windows, la arquitectura nativa del registro como `install.ps1:90-99`; un sistema sin alias da rojo (arquitectura, riesgos, dominio, testing).
3. **El `trap` hace `cd /` antes de borrar**, porque el script termina dentro de `$tmp/repo` (linea 138) y en Windows no se borra el directorio de trabajo vivo (arquitectura, riesgos; testing lo deja a la prueba P9c).
4. **La rama `return 2` de `ejecutable` borra el fichero a medias** (riesgos 4) y la captura del codigo usa `codigo=0; ejecutable ... || codigo=$?` (arquitectura, riesgos), no `; codigo=$?` (con `set -eu` aborta).
5. **El plan de pruebas se rehace**: receta de aislamiento obligatoria (la ronda 1 no la tenia y la prueba local habria machacado el `tc2.exe` real y el PATH de usuario: riesgos 1, testing 4, dominio 4), fixture de `SHA256SUMS` con la linea del host en medio, casos nuevos P4, P5, P7 sin descarga, P8 con nombres `rc.1`, P8b sistema sin alias, P9c en Windows, P12b descarga a medias.
6. **La premisa "la seleccion se ejerce en la release publicada" se corrige**: en CI el `SHA256SUMS` del job tiene una sola linea (`release.yml:258-261` baja solo `bin-${{ matrix.alias }}`; `release-ensayo.sh:26` concatena un `.sha256`), asi que el job verde no demuestra MEN-4a. La release publicada `v0.1.0-rc.1` ya existe con seis lineas y se usa (aislada) en P16 (dominio, testing, arquitectura).
7. **Documentacion ampliada** con lo que el dominio pide y no cuesta codigo: segunda frase de MEN-2b, alias en la tabla, "el script lo exige" en lugar de "en todos para", y aviso de cabecera completo.

## Enfoque

Se edita lo que existe; no se crean ficheros, funciones publicas, jobs ni parametros. Orden: MEN-1, MEN-4b, MEN-4a, MEN-2a, MEN-4c, documentacion (MEN-2b, MEN-5). Antes de tocar el script se corre P0 (salida literal de `tc2 plan` real) para fijar el texto que MEN-1 exige.

### `.github/scripts/primera-tarea.sh`

- **MEN-1** (lineas 166-168). Tras la comprobacion de `alcanzado` y antes de la de `LIMITE`, una comprobacion: si `tope=plan`, `motivo` tiene que ser exactamente `origin`; si no, se imprime `$tmp/salida` entera a stderr y `rojo "plan fallo por otra causa (tope=$tope motivo=${motivo:-ninguno})"`. Forma propuesta por arquitectura:
  `[ "$tope" != plan ] || [ "$motivo" = origin ] || { tr -d '\r' <"$tmp/salida" >&2; rojo "..."; }`.
  Basta mirar `tope`: si `new` falla, `alcanzado=init` y ya es rojo en la 167; si `plan` pasa, `tope` queda vacio y no se exige nada. El valor lo emite `crates/tc2/src/plataforma/deteccion.rs:55-57` (`.con("motivo", "origin")`, operacion `detectar-plataforma`) y `paso()` lo extrae en la linea 157. Si P0 muestra que `plan` escribe otra ` motivo=` antes de la de `detectar-plataforma` (riesgos 2), el `sed` de la linea 157 se acota a las lineas con `detectar-plataforma` (sin anclar a `^plan `, que no casaria); si no, la linea 157 no cambia.
- **MEN-4b** (tras `tmp=$(mktemp -d)`, linea 37): `trap 'cd / && rm -rf "$tmp"' EXIT` y `trap 'cd / && rm -rf "$tmp"; exit 1' INT TERM` (patron de `instalar/install.sh:303-304` mas el `cd /`). El `trap` borra `$tmp` y nada mas: no deshace la instalacion de Windows (invariante 5 del dominio, `release.yml:276-279`).
- **MEN-4a** (linea 91): sustituye `head -n 1` por seleccion por sufijo.
  - Alias: en `so=unix`, copia de la tabla de `install.sh:detectar_alias` (125-138) con el caso de Rosetta (`sysctl -n sysctl.proc_translated`). En `so=windows`, la arquitectura nativa del registro, la misma fuente que `install.ps1:93-94`: `reg query 'HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment'` sin modificadores `/x` (evita la conversion de rutas de MSYS) y `awk '$1 == "PROCESSOR_ARCHITECTURE" {print $3}'` con `tr -d '\r'`; `AMD64` da `win-x64`, `ARM64` da `win-arm64`, y se anade `.exe`. Cualquier otro caso, o `reg` que falla: `rojo "sistema sin alias: <so>/<arq>"`, sin valor por defecto. Se llama `reg` (no `reg.exe`) para que el doble de P6 lo pueda sustituir. Comentario de origen que remite a `install.sh:125` e `install.ps1:90`.
  - Seleccion: `awk` que normaliza el nombre igual que la linea 96 (quita el `*` inicial) y se queda con los nombres que terminan en `-<alias><ext>` comparando con `substr`, no con regex (el alias lleva guiones y el `.exe` un punto). Si no hay exactamente una linea: `rojo "SHA256SUMS no trae exactamente un binario para <alias><ext> (N)"`, antes de bajar nada. Mismo criterio que `install.sh:317-322` y `release.yml:511-512`.
  - `$sistema` (la etiqueta `windows/macos/linux/linux-pelado`) NO es un alias y no se usa para esto (dominio).
- **MEN-2a** (lineas 93-114): `ejecutable()` pasa a 0/1/2: `bajar ... || { rm -f "$2/$binario"; return 2; }` y el hash que no casa sigue en `return 1`. Los dos usos cambian juntos con el patron de `.github/scripts/probar-lanzador.sh:122,140,154,172` (`codigo=0; ejecutable ... || codigo=$?; case $codigo in ...`):
  - caso bueno (104): 2 â†’ `rojo "no se pudo bajar el binario"`; 1 â†’ `rojo "el hash del binario no casa con SHA256SUMS"`.
  - prueba negativa (111): exige exactamente 1; 0 â†’ `rojo "con un SHA256SUMS alterado el binario quedo ejecutable"`; 2 â†’ `rojo "la prueba del hash alterado no pudo bajar el binario"`. Cierra la mutacion M2 del informe.
- **MEN-4c** (cabecera, lineas 1-26). Un bloque "En una maquina real" que absorbe el comentario de las lineas 38-39 (no dos textos sobre lo mismo, arquitectura):
  - en Windows la linea instala en el `%LOCALAPPDATA%\taskcodetwo\bin` real y sobrescribe el `tc2.exe` que haya; sin `TC2_NO_MODIFY_PATH=1` cambia el PATH de usuario;
  - receta para ensayar sin tocar nada: `LOCALAPPDATA`, `USERPROFILE`, `HOME` y `TMPDIR` propios y `TC2_NO_MODIFY_PATH=1` (riesgos);
  - el `trap` solo borra `$tmp`: no deshace esa instalacion; `init`, `new` y `plan` corren con el HOME del entorno (cuarto punto de MEN-4, sin arreglar);
  - el verde depende de que `tc2 plan` diga `motivo=origin` sin plataforma (`plataforma/deteccion.rs`): renombrar ese motivo pone el job en rojo (dominio 6).
  - NO se recomienda `tc2 desinstalar --maquina` para deshacerlo: tambien borra el estado del usuario (dominio 4).

### `docs/distribucion/instalar.md`

- **MEN-2b** (vineta **Ejecutable**, lineas 460-461): comprueba el script (que baja el binario de su sistema, que el hash casa con `SHA256SUMS` y que arranca), no el producto; la garantia del producto "alterado = no queda `tc2`" la prueba `probar-instalador.sh` en `instaladores-ensayo` (remite a la linea 421) (dominio 5).
- **Parrafo de evidencia** (466-469): se mantiene "Verificado el 2026-12-13 (run 49107490333)" porque se refiere al script anterior; "En todos, `plan` para con `motivo=origin`" pasa a "el script exige que `plan` pare con `motivo=origin`", y se anade que la version de TASK-194 queda no verificada en CI hasta el primer run del job (dominio 7). No se escribe un run que no existe.
- **Tabla** (471-476): la columna Sistema lleva el alias (`Windows x64`, `macOS arm64`, `Linux x64`) para que un Mac Intel no lea "macOS si" (dominio 1).
- **MEN-5** (bloque "No verificado", 478-484): vineta "`primera-tarea` no corre en `win-arm64`, `darwin-x64` ni `linux-arm64`, ni en alpine; ahi la instalacion la prueban `instaladores-ensayo` y `actualizar-ensayo`, sin quitar `gh` ni `node`". Y una frase: los runners son `-latest` y cambian de imagen sin aviso (dominio, pregunta 1).
- Ningun texto nuevo puede nombrar `actualizar --simular`, `--taskcode` ni lo que vigila `crates/tc2/tests/referencia.rs:465` (testing).

## Reutilizacion (Regla 4D)

- `rojo()` (`primera-tarea.sh:42-45`) para todos los rojos nuevos; `paso()` (147-159) sin cambios salvo que P0 obligue a acotar el `sed` de la 157.
- `ejecutable()` (93-102) se extiende, no se duplica; sus dos unicos usos (104 y 111) se actualizan juntos. `bajar` y `hash_de` sin cambios.
- Captura del codigo de una funcion con `set -eu`: patron ya usado en `.github/scripts/probar-lanzador.sh:122,140,154,172`.
- `trap`: patron de `instalar/install.sh:303-304`. "Exactamente una linea o rojo": `install.sh:317-322` y `release.yml:511-512`.
- Normalizacion del nombre en `SHA256SUMS` (quitar `*`): la misma de la linea 96.
- **Duplicacion consciente y acotada**: la tabla de alias existe en `install.sh:125-144` (`detectar_alias`) y en `install.ps1:90-100` (`Get-AliasP12`); el script la necesita suelto (`curl | sh`, sin `install.sh` al lado). Es la tercera copia, unas 15 lineas, con comentario de origen. Se copian las dos reglas especiales (Rosetta y registro nativo) para que los dos canales midan el mismo binario (invariante 1 del dominio).
- Arneses de prueba: `release-ensayo.sh` (`ensayo_servir <dir> <puerto> <ruta>`, deja el pid en `ENSAYO_SERVIDOR`) para servir la release; no se crea nada en el repo.
- Descartado: pasar el alias por argumento desde `release.yml` (cambia el contrato `Uso:` y el workflow); nombre exacto `tc2-$version-<alias>` (obligaria a copiar tambien `version_bin` y el caso prerelease de `install.sh:266-268, 309-316`; el sufijo cubre `tc2-0.1.0-<alias>` y `tc2-0.1.0-rc.1-<alias>`); variables `PROCESSOR_ARCHITEW6432`/`PROCESSOR_ARCHITECTURE` (ver Desacuerdos 1).

## Desacuerdos entre roles y como se resuelven

1. **Fuente de la arquitectura en Windows.** Arquitectura propone `${PROCESSOR_ARCHITEW6432:-$PROCESSOR_ARCHITECTURE}`; dominio y riesgos piden "la misma fuente que el producto". **Gana el registro** (`reg query`), porque `install.ps1:91-92` lee el registro precisamente porque un proceso x64 emulado en Windows ARM64 ve `AMD64` en su entorno: con la variable, un sh de Git x64 en ARM64 elegiria `win-x64` y la linea instalaria `win-arm64`, el caso exacto que se quiere evitar.
2. **Validar la equivalencia de canales comparando hashes** (alternativa de arquitectura: tras la linea, el hash del `tc2` instalado igual al del binario del canal ejecutable). **No entra**: fuera de los criterios, en macOS habria que confirmar antes que el instalador no modifica el binario y no hay Mac en local. Se propone como seguimiento en el `## Resultado`. La copia fiel de la tabla mas P6 cubren el riesgo en esta tarea.
3. **Evidencia al salir en rojo.** Dominio: borrar `$tmp` y bastan las 3 ultimas lineas de cada paso. Riesgos: imprimir `$tmp/salida` entera antes del rojo de MEN-1. **Gana riesgos solo para MEN-1**: es una linea, el `trap` borra la salida justo cuando mas falta (un `plan` que cambia de motivo en CI) y el resto de rojos sigue como dice dominio. `$tmp` se borra siempre (dominio, pregunta 5).
4. **Guardia de MEN-5: prueba en `xtask` (P15 de testing) o `grep`.** Testing la considera la unica prueba de doc que vale y ofrece el `grep` como alternativa. **Gana el `grep` acotado** (tres alias, alpine y la palabra `primera-tarea` dentro del bloque "No verificado"): tarea simple sin Rust, ciclo corto, y `leer_yaml` nunca ha leido `release.yml` entero. El envejecimiento (ampliar la matriz sin tocar la doc) queda como riesgo aceptado y como seguimiento.
5. **`cd /` en el `trap`.** Arquitectura y riesgos lo ponen ya; testing prefiere que lo decida P9c. **Se pone desde el principio** (es inocuo en Unix) y P9c lo justifica con su mutacion; si P9c muestra que sin `cd /` tambien borra, se deja igual y se anota.
6. **Alcance de la documentacion.** El criterio 4 solo nombra tres alias; dominio pide ademas alpine, `-latest`, alias en la tabla y la segunda frase de MEN-2b. **Gana dominio** en todo: son lineas de texto que evitan que `instalar.md` prometa de mas (RR-08), sin codigo.

Sobre la convergencia: los cuatro roles coinciden en corregir MEN-5, el alias fijo y la falta de aislamiento. No es la alarma de "mismo contexto": cada uno llega por un camino distinto (matrices citadas por lineas distintas, `install.ps1` frente a `install.sh`, el `tc2.exe` real de la maquina medido por riesgos y dominio) y discrepan en lo que se resuelve arriba. Lo que se confirma es que el plan de la ronda 1 tenia esos tres fallos.

## Fuera de alcance

- MEN-3 (`primera-tarea` fuera de `needs` de `publicar`) y el arreglo del cuarto punto de MEN-4 (`init`, `new` y `plan` con el HOME real): no estan en los criterios; el cuarto punto solo se avisa en la cabecera. Se anotan como no cerrados en el `## Resultado`.
- Que el job de CI baje los seis `bin-*` para ejercer la seleccion (cambia `release.yml`; arquitectura, correccion 3).
- Comparacion de hashes entre canales (Desacuerdo 2) y la prueba `xtask` de MEN-5 (Desacuerdo 4): seguimientos.
- Meter el script en `cargo test` (`run_del_paso`/`bash` de `xtask/src/workflows.rs`): no encaja (puerto, servidor, `powershell.exe` contra `%LOCALAPPDATA%` en cada PR; testing).

## Riesgos aceptados

- **Tercera copia de la tabla de alias**: comentada con su origen; si `install.sh` gana un alias y el script no, falla cerrado (cero lineas â†’ rojo, P7).
- **La seleccion por sufijo no se ejerce en CI** (una linea en el `SHA256SUMS` del job): la cubren P6-P8 en local y P16 contra la release publicada, aislada. Se dice en el `## Resultado` y en `instalar.md`.
- **MEN-1 acopla el verde al texto `motivo=origin` de `deteccion.rs:57`**: avisado en la cabecera; un rojo de este job no bloquea `publicar` (`release.yml:427`) y el `## Resultado` dira que se mira antes de publicar.
- **`mkdir -p` que falla dentro de `ejecutable`** (contexto `||`, sin `set -e`) acaba como "no se pudo bajar": mensaje impreciso, sin verde falso (riesgos 4).
- **CRLF en `SHA256SUMS`**: cero lineas â†’ rojo (falla cerrado). Hoy `xtask empaquetar` escribe LF.
- **dash, macOS y Linux reales**: no hay en local; los cubre el job tras el push (contenedor `ubuntu:24.04` con `sh` = dash). Hasta verlo verde, no verificado.
- **Senales en dash (P9d)**: si no se ejecuta, no verificado.
- **La vineta de MEN-5 envejece** si se amplia la matriz de `primera-tarea` sin tocar la doc (sin P15 en `xtask`).

## Plan de pruebas

### Aislamiento obligatorio (receta fija)

Ninguna prueba local puede tocar `%LOCALAPPDATA%\taskcodetwo\bin\tc2.exe` real (es el que gobierna esta tarea) ni el PATH de usuario. Raiz de todo: `C:\Users\nullcad2025\AppData\Local\pruebas-claude\taskcodetwo\task-194\` (en adelante `<raiz>`), que se borra al terminar tras comprobar que no queda nada que conservar.

1. **Antes de nada**, desde PowerShell, y guardado en `<raiz>\testigo-antes.txt`:
   - `Get-FileHash "$env:LOCALAPPDATA\taskcodetwo\bin\tc2.exe" -Algorithm SHA256`, su tamano y `LastWriteTime`;
   - `[Environment]::GetEnvironmentVariable('Path','User')`;
   - el listado de `%LOCALAPPDATA%\taskcodetwo` (con `confianza`).
2. **Cada ejecucion del script** lleva, exportado dentro del propio sh antes de llamarlo:
   - `LOCALAPPDATA='<raiz>\aislado\localappdata'` (forma Windows: la lee `install.ps1:192` y la linea 124 la pasa por `cygpath -u`);
   - `USERPROFILE='<raiz>\aislado\perfil'`, `HOME=/c/Users/nullcad2025/AppData/Local/pruebas-claude/taskcodetwo/task-194/aislado/home`, `APPDATA='<raiz>\aislado\appdata'` (`tc2` lee `USERPROFILE`/`HOME`/`LOCALAPPDATA` del entorno, `crates/tc2/src/instalacion.rs:263-269`);
   - `TMPDIR=<raiz POSIX>/aislado/tmp` (vacio; `mktemp -d` lo respeta y P9 lo observa);
   - `TC2_NO_MODIFY_PATH=1`.
   Un envoltorio `<raiz>\correr.sh` exporta todo eso y falla si alguna variable falta o si `LOCALAPPDATA` no empieza por `<raiz>`. Ninguna prueba llama al script sin el envoltorio.
3. **Despues de cada arnes y al final**, el mismo testigo en `<raiz>\testigo-despues.txt`; si el hash, el tamano, la fecha, el PATH de usuario o el listado cambian, se para, se avisa a la persona en el momento y la tarea no sigue.
4. **Prohibido** lanzar el script contra la release publicada `v0.1.0-rc.1` (o cualquier URL de GitHub) sin el envoltorio: sin aislamiento, `install.ps1` sustituye el `tc2.exe` real. P16 solo se corre con el envoltorio y con el testigo antes y despues.
5. **Shell**: el Bash de Git puede no arrancar desde la sesion del agente. Se invoca desde PowerShell `& 'C:\Program Files\Git\bin\sh.exe' '<raiz>\correr.sh' ...` (o `bash.exe` de la misma carpeta). Rutas en el script con forma POSIX (`/c/Users/...`) o Windows con barras, nunca `/tmp`.
6. **Servidor**: puerto propio `18194` (no el 8765 de CI ni el de otro agente; regla "no solapar verificaciones"). Antes de arrancar, `Get-NetTCPConnection -LocalPort 18194` vacio; si esta ocupado, se elige otro libre y se anota. El envoltorio arranca `ensayo_servir <dir> 18194 /SHA256SUMS` con `trap 'kill "$ENSAYO_SERVIDOR"' EXIT`; al acabar, desde PowerShell se comprueba que nadie escucha en 18194 y, si queda, se detiene ese proceso por su pid (solo el nuestro).
7. **Compilacion**: el `tc2.exe` de develop para el arnes A se compila con `CARGO_TARGET_DIR=<raiz>\target` (nunca el `target` del repo ni uno compartido) y sin otro `cargo` en marcha. Nunca se acaba el turno con `cargo` corriendo.
8. **Antivirus**: si bloquea un `tc2*.exe` del arnes o el borrado de `<raiz>`, se avisa a la persona en el momento.

### Arneses

- **A â€” Windows nativo, `tc2.exe` real de develop.** Release de ensayo en `<raiz>\release-a` con seis nombres: `tc2-<V>-win-x64.exe` es el `tc2.exe` compilado (su `--version` da `tc2 <V>`), `tc2-<V>-win-arm64.exe` es una copia del mismo, y los otros cuatro (`darwin-x64`, `darwin-arm64`, `linux-x64`, `linux-arm64`) son ficheros basura con su hash correcto. Mas `install.sh` e `install.ps1` del worktree. `SHA256SUMS` escrito a mano con la linea del host en tercera o cuarta posicion, nunca primera ni ultima (el publicado va ordenado y esconde `head -n 1` o `tail -n 1`; testing 2).
- **B â€” dobles en un directorio al principio del PATH** (sin `gh`, `node` ni `npm`, asi el filtro de las lineas 54-67 lo conserva): `uname` (responde `FALSO_SO`/`FALSO_ARQ`), `sysctl` (`FALSO_ROSETTA`), `reg` (`FALSO_REG`, solo para P6 en Windows), `curl` que delega en el real y falla, o escribe medio fichero y falla, cuando los argumentos contienen `FALSO_CURL_FALLA`, y los seis `tc2-*` sin `.exe` como el mismo script sh con shebang que responde a `--version`, `doctor`, `init`, `new` y `plan` segun `FALSO_PLAN` (`origin`, `panic`, `otro`, `origin2`, `ok`). El texto de `plan` con `motivo=origin` se copia literal de P0, no se inventa (testing, trampa 4).

### P0 â€” precondicion (antes de editar el script)

Arnes A con el script de develop sin cambios: guardar la salida literal de `tc2 plan TASK-001` (de `$tmp/salida`, con `TMPDIR` aislado) y la ultima linea. Decide si `paso()` sirve tal cual o hay que acotar el `sed` (Enfoque, MEN-1). Si `plan` ya no llega a detectar la plataforma (otra precondicion falla antes), se para y se replantea MEN-1 con la persona en el plan, no en el codigo.

### Criterio 1 (MEN-1): 5 pruebas

Toda asercion de rojo exige codigo 1 **y** el mensaje exacto (testing, trampa 1).

- **P1** `plan` falla con `motivo=origin` (B con `FALSO_PLAN=origin`; y A con el `tc2` real) â†’ salida 0, ultima linea `alcanzado=new tope=plan motivo=origin`. Mutacion: invertir la comparacion o exigir `tope` vacio â†’ rojo.
- **P2** `plan` hace panic sin `motivo=` (sale 101) â†’ salida 1, `ROJO: plan fallo por otra causa (tope=plan motivo=ninguno)` y la salida de `plan` entera en stderr. Mutacion: quitar la comprobacion (codigo de hoy) â†’ verde. Mutacion 2: quitar el volcado de `$tmp/salida` â†’ falta la linea `panicked` en stderr.
- **P3** `plan` falla con `motivo=plataforma` â†’ salida 1 con ese motivo en el mensaje. Mutacion: `[ -n "$motivo" ]` â†’ verde.
- **P4** `motivo=origin2` â†’ rojo. Mutacion: `case $motivo in origin*)` â†’ verde.
- **P5** `plan` pasa (sale 0) â†’ salida 0, `alcanzado=plan tope=ninguno motivo=ninguno`. Mutacion: exigir `motivo=origin` sin mirar `tope` â†’ rojo.

### Criterio 2 (MEN-4): 10 pruebas

- **P6** elige el binario del sistema (7 casos): A en `win-x64` (registro real); A con `reg` doble que dice `ARM64` â†’ `binario=` nombra `win-arm64.exe`; B con `Linux/x86_64`, `Linux/aarch64`, `Darwin/x86_64`, `Darwin/arm64` y `Darwin/x86_64` con `FALSO_ROSETTA=1` (â†’ `darwin-arm64`). Se mira la linea `canal=ejecutable ok ... binario=`. Mutaciones: `head -n 1` o `tail -n 1` â†’ otro binario; casar por `x64` sin el prefijo del sistema â†’ dos lineas â†’ rojo; olvidar `.exe` â†’ cero lineas en A; tabla sin `aarch64` â†’ rojo; quitar el bloque de Rosetta â†’ `darwin-x64`; leer la variable de entorno en vez del registro â†’ `win-x64` con `reg` diciendo `ARM64`.
- **P7** cero lineas (sin el alias del host) â†’ salida 1 con el mensaje de seleccion **y ninguna peticion del binario** en el log del `curl` doble. Mutacion: caer a `head -n 1` si no hay ninguna â†’ rojo mas tarde con otro mensaje y con descarga.
- **P8** dos lineas `tc2-<V>-linux-x64` y `tc2-<V>-rc.1-linux-x64` â†’ rojo "no trae exactamente un binario ... (2)". Mutacion: quedarse con la primera â†’ verde.
- **P8b** sistema sin alias (`Linux/riscv64`; y `reg` doble con `x86`) â†’ `ROJO: sistema sin alias: ...`, sin descargar. Mutacion: valor por defecto `linux-x64`/`win-x64` â†’ sigue y no sale ese rojo.
- **P9a** exito (P1 en B) â†’ `TMPDIR` vacio. Mutacion: quitar `trap ... EXIT` â†’ queda `tmp.*`.
- **P9b** rojo temprano (P7) y tardio (P2) â†’ `TMPDIR` vacio. Misma mutacion.
- **P9c** exito en A (el script acaba en `$tmp/repo`) â†’ `TMPDIR` vacio. Mutacion: quitar el `cd /` del `trap` â†’ si queda `tmp.*/repo`, el `cd /` queda justificado; si no queda, se anota y el `cd /` se mantiene por dash/macOS.
- **P9d** (opcional) `kill -TERM` al script con un `curl` doble que duerme â†’ `TMPDIR` vacio. Mutacion: quitar `trap ... INT TERM`. Solo significativo en dash; si no se hace, no verificado.
- **P10** `sed -n '1,/^set -eu/p' primera-tarea.sh` contiene `LOCALAPPDATA`, `TC2_NO_MODIFY_PATH` y `deteccion.rs` (hoy `LOCALAPPDATA` y `TC2_NO_MODIFY_PATH` ya salen fuera de la cabecera, lineas 38 y 124; por eso se acota). Mutacion: borrar el aviso â†’ rojo.
- **P16** release publicada `v0.1.0-rc.1` (seis lineas reales), **solo con el envoltorio y el testigo antes y despues** â†’ `binario=tc2-...-win-x64.exe`. El script entero contra la release instala en el `LOCALAPPDATA` aislado y llega donde llegue `plan`; lo que se valida es la linea `binario=`. Mutacion: `head -n 1` â†’ `darwin-arm64` (el primero del orden publicado, riesgos 6) y `--version` falla. Si GitHub no responde, no verificado.

### Criterio 3 (MEN-2): 5 pruebas

- **P11** descarga fallida en la prueba negativa (B, `FALSO_CURL_FALLA=exe-malo/`) â†’ salida 1, "la prueba del hash alterado no pudo bajar el binario". Hoy sale verde (mutacion M2 del informe). Mutacion: quitar `|| { ...; return 2; }` o tratar 2 como 1 â†’ verde.
- **P12** descarga fallida en el caso bueno (`FALSO_CURL_FALLA=/exe/`) â†’ "no se pudo bajar el binario", no "el hash no casa". Mutacion: no distinguir 2 de 1 â†’ mensaje de hash.
- **P12b** descarga a medias (el `curl` doble escribe medio fichero y sale con error) â†’ no queda `exe-malo/<binario>` ni `exe/<binario>` en `TMPDIR` justo antes del rojo (se observa con el `trap` mutado a no borrar). Mutacion: quitar el `rm -f` de la rama `return 2` â†’ queda el fichero.
- **P13** hash alterado de verdad (ruta normal) â†’ `ejecutable` devuelve exactamente 1 y sale `canal=ejecutable con hash alterado: no queda nada`. Mutacion: devolver 2 tambien por hash â†’ rojo. Red de regresion de lo que ya funcionaba.
- **P14** (MEN-2b, texto) la frase "comprueba el script" y la remision a `instaladores-ensayo` estan dentro de la vineta **Ejecutable**. Mutacion: borrarla â†’ rojo. Solo comprueba texto y se dice asi.

### Criterio 4 (MEN-5): 1 prueba

- **P15** en el bloque "No verificado" de `instalar.md`, una vineta con `win-arm64`, `darwin-x64`, `linux-arm64`, `alpine` y `primera-tarea`, y sin "ningun job" (un `grep win-arm64` suelto pasaria con la frase falsa; testing, trampa 6). Mutacion: quitar un alias o volver a "ningun job prueba" â†’ rojo.

### Regresion y CI

- `cargo test -p tc2 --test referencia migracion_legado_no_sale_en_referencia_ni_guias` con `CARGO_TARGET_DIR=<raiz>\target` (lee `instalar.md`).
- Job `primera-tarea` de `release.yml` tras el push: verde en los cuatro sistemas (incluido el contenedor con dash) antes de cerrar; si no corre en el PR, se dice que la nueva version del script queda no verificada en CI. Su verde NO demuestra MEN-4a (una linea en `SHA256SUMS`).
- Al terminar: testigo despues igual al de antes, servidor parado, y `<raiz>` borrada (salvo este plan y las salidas del brainstorm si aun hacen falta para `tc2 plan guardar`).

## Decisiones (tomadas con lo recomendado, modo automatico)

1. MEN-3 y el arreglo del cuarto punto de MEN-4 quedan fuera y se anotan en el `## Resultado`; el cuarto punto se avisa en la cabecera (dominio, pregunta 4).
2. Con `tope=plan`, solo `motivo=origin` vale; vacio es rojo. `origin` se trata como valor estable mientras exista N8 y el acoplamiento se avisa en la cabecera (dominio, pregunta 3).
3. El alias se deriva dentro del script, con Rosetta y con el registro nativo en Windows; sistema desconocido â†’ rojo, nunca valor por defecto. `release.yml` no cambia (dominio, pregunta 2; Desacuerdo 1).
4. Seleccion por sufijo `-<alias>[.exe]` con comparacion literal; exactamente una linea o rojo antes de descargar.
5. `trap` con `cd /` desde el principio (Desacuerdo 5).
6. `$tmp` se borra tambien en rojo; solo el rojo de MEN-1 vuelca antes la salida de `plan` (dominio, pregunta 5; Desacuerdo 3).
7. Documentacion: los tres alias mas alpine, `-latest`, alias en la tabla, segunda frase de MEN-2b y "el script lo exige"; la fecha y el run de 2026-12-13 no se tocan hasta que haya run nuevo (dominio, preguntas 1 y 7; Desacuerdo 6).
8. Guardia de MEN-5 por `grep` acotado, no por prueba `xtask` (Desacuerdo 4). Comparacion de hashes entre canales, seguimiento (Desacuerdo 2).
9. Si P0 muestra que `plan` falla antes de detectar la plataforma, no se fuerza MEN-1: se para y se re-planifica.

Checkpoint humano: este plan no vale hasta que la persona lo apruebe con `tc2 approve`.

## Correccion tras P0 (ronda 2b, modo automatico)

P0, ejecutado con el `tc2` de develop 1d96b62e y aislado, desmiente la premisa de MEN-1. El motivo que da `plan` sin plataforma depende de la forma de la ruta del remoto bare:

- Con una ruta Windows normal (`C:/Users/.../remoto.git`), `partir_url` (`crates/tc2/src/plataforma/deteccion.rs:148-178`) la lee como scp, con host `c`, y sale `plan rechazada id=TASK-001 motivo=plataforma`.
- Con la forma corta 8.3 (`NULLCA~1`), el `~` invalida la ruta y sale `motivo=origin`.
- En Linux y macOS (`/tmp/...`) sale siempre `origin`.
- Hipotesis no verificada: el runner Windows de CI ve `origin` por el `RUNNER~1` del TEMP.

**Decision 10 (sustituye a la Decision 9 para este caso).** El script deja de depender de la forma de la ruta. Tras crear el remoto bare, `origin` se fija con una URL `file://`; `partir_url` devuelve `None` con cualquier URL `://` que no sea https ni ssh, asi que el motivo es `origin` en todos los sistemas. MEN-1 y la Decision 2 quedan como estan escritas.

- **Forma en Windows (MSYS sh).** Ruta mixta `file:///C:/...`, obtenida con `cygpath -m` si existe; en los demas sistemas, `file://$ruta`. Antes de tocar el resto, el implementador comprueba con P0b que `git clone`, `push` y `fetch` funcionan con esa URL en el sh de Git y que `plan` da `motivo=origin` con la ruta normal (sin 8.3).
- **Si P0b falla** (git de Windows no acepta la forma): se cae a la opcion 2. Con `tope=plan` se acepta `motivo` en {`origin`, `plataforma`}, las dos variantes de "sin plataforma" de N8; cualquier otro motivo o vacio es rojo. La desviacion se anota en el `## Resultado`.
- **Pruebas nuevas:**
  - **P0b:** la del punto anterior, con el `tc2` de develop en el arnes A y la ruta normal: debe dar `motivo=origin`. Mutacion: quitar el `set-url`/`file://`, que lleva de nuevo a `motivo=plataforma` y al rojo de MEN-1.
  - **P1 en el arnes A:** pasa a exigir `motivo=origin` con la ruta normal de `TMPDIR`.
- **Documentacion.**
  - La cabecera del script y `instalar.md` explican por que el remoto va por `file://`: la ruta `C:/` se leeria como scp.
  - La frase "En todos, `plan` para con `motivo=origin`" se corrige: "el script fija origin por `file://` y exige `motivo=origin`".
- **Seguimiento (fuera de esta tarea):** `partir_url` acepta `C:/...` como scp con host `c`. Seria mas exacto tratar una letra de unidad como ruta local; tarea aparte del producto.
- **Duracion:** +10 min por P0b y la documentacion, 70 min. No se trocea: la parte nueva es una linea de script, una prueba y dos frases.