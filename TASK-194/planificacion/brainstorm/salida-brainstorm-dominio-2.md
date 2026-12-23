# Brainstorm dominio — TASK-194, ronda 2

Rol: `brainstorm-dominio`. Pregunta: ¿qué sabe quien va a usar esto que no se deduce leyendo el código?
Punto de partida: `tareas/TASK-194/planificacion/plan-final.md` (ronda 1). Fuentes leídas (solo lectura, develop `1d96b62e`):
`.github/scripts/primera-tarea.sh`, `.github/workflows/release.yml`, `.github/scripts/release-ensayo.sh`,
`instalar/install.sh`, `instalar/install.ps1`, `docs/distribucion/instalar.md`,
`tareas/TASK-071a/revision/informe-revision-1.md`, `tareas/TASK-071a/tarea.md`, `tareas/TASK-071b/tarea.md`,
`crates/tc2/src/plataforma/deteccion.rs` y el estado real de `%LOCALAPPDATA%\taskcodetwo` en esta máquina.

Resumen: confirmo el enfoque de la ronda 1 en MEN-1, MEN-2a y MEN-4b. Cambiaría cinco cosas, dos de ellas con
contenido falso o engañoso para quien lee: la redacción de MEN-5 («ningún job prueba») y el alias fijo `win-x64`
en Windows (más Rosetta en macOS), que hace que los dos canales midan binarios distintos sin avisar.

## Vocabulario e invariantes que el enfoque tiene que respetar

**Vocabulario real (como ya lo usan el repo y las tareas):**

- **Alias P12** (`win-x64`, `win-arm64`, `darwin-x64`, `darwin-arm64`, `linux-x64`, `linux-arm64`): el nombre del
  sistema en la distribución. Lo usan `install.sh` (`alias_p12`, `detectar_alias`, líneas 125-144 y 272),
  `install.ps1` (`Get-AliasP12`, líneas 90-100) y la matriz de `release.yml`. La nota de la release dice «los 6 sistemas de P12».
- **`<sistema>` del script NO es un alias**: es una etiqueta para la línea final (`windows`, `macos`, `linux`,
  `linux-pelado`, `release.yml:247-250`). El criterio 2 dice «el sufijo del sistema en SHA256SUMS»: ahí «sistema»
  significa alias P12. Quien implemente no debe tirar de `$sistema` (no hay ningún binario que termine en `-macos` o `-linux-pelado`).
- **Canal ejecutable** y **canal línea** (la «línea de una sola orden»): los dos canales del script y de la tabla
  sistema × canal de TASK-071b (`tareas/TASK-071b/tarea.md:116-118`), cuyas celdas siguen la fórmula
  «verificado en <runner>» o «no verificado — <motivo>». Esa misma tabla ya remite a esta tarea:
  «primera-tarea no corre ahí (TASK-194)».
- **Release de ensayo**: la servida en `127.0.0.1` con `release-ensayo.sh`; `ensayo_montar` mete solo el binario
  del alias del job, así que en CI `SHA256SUMS` tiene **una línea**. La **release publicada** tiene seis líneas
  (`release.yml:453`) y no lleva los instaladores dentro de `SHA256SUMS` («el contrato de los 6 binarios», `release.yml:454-455`).
- **`alcanzado` / `tope` / `motivo`**: la línea final `primera-tarea ok segundos=N sistema=S alcanzado=O tope=P motivo=M`
  la leen personas en los logs y la reproduce `instalar.md` (tabla y «En todos, `plan` para con `motivo=origin`»).
- **`motivo=origin`** no significa «no hay plataforma» en general: lo emite `plataforma/deteccion.rs:55-57` cuando la
  URL de `origin` no se puede partir en host y proyecto, que es justo lo que pasa con el remoto bare local del script.
  Es el hallazgo N8 de la auditoría externa.

**Invariantes que ningún tipo impone:**

1. **Los dos canales tienen que medir el binario que recibiría esa persona en esa máquina.** El canal línea ya lo
   elige como lo hace el producto (`install.ps1` lee del registro la arquitectura nativa; `install.sh` corrige Rosetta,
   líneas 128-133). Si el canal ejecutable lo elige de otra forma, el verde de un canal no dice nada del otro.
2. **La línea final no cambia de formato.** MEN-1 añade un rojo, no campos nuevos: los rojos nuevos van con el
   prefijo `primera-tarea: ROJO:` de `rojo()`.
3. **Este job mide, no bloquea**: `publicar` no tiene `primera-tarea` en `needs` (`release.yml:427`, MEN-3, que queda
   fuera). Endurecer MEN-1 da más rojos, pero esos rojos informan, no frenan una release. Por RR-08, ninguna nota de
   `instalar.md` debe dar a entender que esto es una garantía.
4. **«No verificado» se dice con su porqué y con quién sí lo cubre**: el estilo de `instalar.md` y de TASK-071b nunca
   deja una casilla en blanco ni promete de más.
5. **El script nunca borra nada fuera de lo suyo** (`release.yml:276-279`: «el script nunca borra nada (también corre
   en máquinas reales)»). El `trap` de MEN-4b borra `$tmp` y nada más. En particular, no deshace la instalación en Windows.

## Donde una solución técnicamente correcta sería incorrecta aquí

1. **MEN-5 tal como lo redacta el plan es falso.** El plan pone «`win-arm64`, `darwin-x64` y `linux-arm64`, que
   `install.sh` detecta y ningún job prueba». Tiene dos errores:
   - Esos tres alias sí se prueban: `humo`, `instaladores-ensayo` (también alpine en arm64), `actualizar-ensayo`,
     `verificar-release` y `verificar-instaladores` los tienen en su matriz (`release.yml:150-155, 191-198, 306-311, 492-497, 543-550`).
     Solo quedan fuera de la matriz de **`primera-tarea`** (`release.yml:247-250`).
   - `win-arm64` no lo detecta `install.sh` (que en Windows falla a propósito, línea 139-141), sino `install.ps1`.

   Redacción que encaja con el dominio y con TASK-071b: «`primera-tarea` no corre en `win-arm64`, `darwin-x64` ni
   `linux-arm64` (ni en alpine). Ahí solo los prueban `instaladores-ensayo` y `actualizar-ensayo`, sin quitar `gh` ni `node`».
   Además, la tabla de `instalar.md:471-476` dice «Windows / macOS / Linux» a secas. Quien tiene un Mac Intel lee
   «macOS sí» y lo da por cubierto. El informe de la 071a ofrecía «una columna alias». Recomiendo poner el alias en la
   columna Sistema (`Windows x64`, `macOS arm64`, `Linux x64`). Es barato y es lo que de verdad cierra el malentendido.

2. **El alias fijo `win-x64` en Windows (plan, MEN-4a) mide el binario equivocado en un Windows ARM64.** El canal
   ejecutable bajaría `win-x64` (que arranca emulado, así que verde), mientras la línea instala `win-arm64`
   (`install.ps1:94-97`). Los dos canales salen en verde y no han probado el mismo producto. En macOS pasa lo mismo
   con un shell bajo Rosetta: `uname -m` da `x86_64`, el canal ejecutable prueba `darwin-x64` y `install.sh` instala
   `darwin-arm64`. En CI no ocurre (ningún runner de la matriz es ARM en Windows ni usa Rosetta), pero el script dice que
   también corre en máquinas reales, y MEN-4 existe precisamente por eso. Para respetar el invariante 1 hay dos opciones
   que decide arquitectura: elegir el alias con la misma fuente que el producto (arquitectura nativa en Windows y la
   corrección de Rosetta de `install.sh:128-133`), o salir en rojo con «no sé qué alias toca» en lugar de adivinar.
   Medir en silencio otro binario es lo único incorrecto.

3. **«Sufijo» frente a «nombre exacto».** Tal como lo pide el criterio, elegir por sufijo `-<alias>[.exe]` es lo
   correcto en este dominio y conviene confirmarlo: una versión con sufijo propio (`0.1.0-rc.1`) puede publicar
   `tc2-0.1.0-<alias>` o `tc2-0.1.0-rc.1-<alias>`, y los instaladores prueban los dos nombres (`install.sh:309-316`,
   `install.ps1:211-219`). El sufijo cubre los dos sin copiar esa lógica. El sufijo tiene que llevar el guion delante y
   el alias completo, porque `-x64` a secas casaría con tres binarios. El criterio de «una sola línea, o rojo» es el
   mismo de `install.sh:317-322`, como propone el plan.

4. **El aviso de la cabecera (MEN-4c) no puede limitarse al `LOCALAPPDATA`.** El criterio pide eso, pero quien lo lea
   en una máquina real necesita saber todo lo que el script le toca:
   - En **Windows**, la línea instala en el `%LOCALAPPDATA%\taskcodetwo\bin` real y **sobrescribe el `tc2.exe` que haya**.
     En esta misma máquina hay uno ahora: `tc2 0.1.0-rc.1`, escrito hoy a las 02:32, junto a `%LOCALAPPDATA%\taskcodetwo\confianza`.
     Sin `TC2_NO_MODIFY_PATH=1`, además cambia el PATH de usuario.
   - El `trap` nuevo **no deshace** esa instalación. Solo en Unix queda dentro de `$tmp` (`HOME="$tmp/home"`, línea 127).
     El código ya es asimétrico y el aviso tiene que decirlo, para que nadie lea «trap de limpieza» como «no deja rastro».
   - En **todos los sistemas**, `init`, `new` y `plan` corren con el HOME real (el cuarto punto de MEN-4, que se deja fuera).
     Arreglarlo queda fuera, pero avisarlo en la misma cabecera no cuesta nada y evita que el aviso mienta por omisión.
   - No recomendaría poner en el aviso «deshazlo con `tc2 desinstalar --maquina`»: también borra el estado de `tc2` del
     usuario (`desinstalar/maquina.rs:325-329`, `confianza`), que es justo lo que se quiere proteger.

5. **MEN-2b se queda a medias.** El informe de la 071a pedía dos cosas: que el canal ejecutable «comprueba el script»
   (lo que recoge el plan) y que «la garantía de "alterado = nada instalado" del producto es la de la línea». Si se
   omite la segunda, quien lea `instalar.md` sigue sin saber dónde está probada la garantía del producto. Concretamente,
   está en `probar-instalador.sh` del job `instaladores-ensayo` (`instalar.md:421`: «con un `SHA256SUMS` alterado, sale
   con error y no queda `tc2`»), no en `primera-tarea`, cuyo canal línea no prueba el hash alterado. La frase tiene que
   remitir a ese job.

6. **MEN-1 acopla el verde a una palabra del producto.** Exigir `motivo=origin` es correcto y lo confirmo, también lo
   de «vacío es rojo». Pero quien mantiene `tc2` tiene que saber que, desde ahora, renombrar ese motivo en
   `deteccion.rs` pone en rojo este job. Recomiendo que la cabecera del script lo diga en una línea, citando
   `plataforma/deteccion.rs`. Y que `instalar.md:466-469` pase de «En todos, `plan` para con `motivo=origin`» (afirmación
   sobre un run) a «el script lo exige» (afirmación sobre el código).

7. **La fecha y el run de `instalar.md` no se tocan hasta que haya run nuevo.** «Verificado el 2026-12-13 (run 49107490333)»
   se refiere al script viejo. Tras el cambio, lo honesto es mantener esa línea tal cual y añadir que la versión de
   TASK-194 queda no verificada en CI hasta el primer push con el job. No hay que reescribirla con un run que no existe.

**Lo que confirmo sin cambios:** MEN-1 (solo `origin` vale con `tope=plan`; `alcanzado=plan` no exige nada), MEN-2a
(2 = descarga, 1 = hash; la prueba negativa exige 1), MEN-4b (`trap` con el patrón de `install.sh:303-304`), derivar el
alias dentro del script sin tocar `release.yml` (la persona que lo lanza en su máquina no sabe ni tiene por qué saber su
alias) y dejar MEN-3 y el cuarto punto de MEN-4 fuera, anotados en el `## Resultado`.

**Un dato que corrige una premisa del plan:** «Riesgos aceptados» dice que la selección por sufijo no se ejerce contra
seis binarios «hasta la release publicada». La release publicada ya existe: la prerelease `v0.1.0-rc.1` (TASK-193b,
`instalar.md:480-481`), con un `SHA256SUMS` real de seis líneas. Cómo usarla en las pruebas es cosa del rol de testing.
Desde el dominio solo advierto que lanzar el script contra ella **en esta máquina Windows** sobrescribe el `tc2.exe` real
(punto 4). Y que `mktemp -d` no respeta la regla de carpetas de prueba de Carlos (`%LOCALAPPDATA%\pruebas-claude\...`)
salvo que se fije `TMPDIR`.

## Lo que hace falta preguntarle a una persona antes de implementar

Modo automático vigente (memoria «Seguir siempre en automático»): si no hay respuesta, se toma lo recomendado,
indicado entre corchetes.

1. **¿MEN-5 cubre solo los tres alias del criterio o también lo demás que pedía el informe de la 071a?** El informe
   también citaba alpine y que los runners son `-latest` (ubuntu 26.04 en el run, contenedor 24.04).
   [Recomendado: los tres alias, más alpine en la misma viñeta, y la columna Sistema con alias. Lo de `-latest`, una
   frase en «No verificado». Son líneas de documentación, sin código.]
2. **En un Windows ARM64 o un Mac con Rosetta, ¿el script debe medir el binario nativo, como el producto, o salir en
   rojo diciendo que no lo sabe elegir?** [Recomendado: el nativo, con la misma fuente que los instaladores. Si arquitectura
   lo ve caro, rojo explícito. Nunca `win-x64` fijo.]
3. **¿`motivo=origin` es un valor estable del producto o se puede renombrar?** Si se considera interno, MEN-1 se queda
   como está pero con el aviso de acoplamiento en la cabecera. [Recomendado: tratarlo como estable mientras exista N8 y
   avisarlo.]
4. **¿El aviso de la cabecera incluye también el HOME real de `init`/`new`/`plan` y la sobrescritura del `tc2.exe`
   existente, aunque el criterio solo nombra `LOCALAPPDATA`?** [Recomendado: sí. Es texto, no cambia el alcance del código.]
5. **Al salir en rojo en una máquina real, ¿se borra `$tmp` (lo que pide MEN-4) aunque se pierda el repo y la salida
   para investigar?** [Recomendado: sí, se borra, igual que en «borrar pruebas al terminar». El script ya imprime las
   tres últimas líneas de cada paso, y eso basta como evidencia.]
