# Brainstorm arquitectura — TASK-194 (ronda 2, carril riesgo-alto)

Punto de partida: `tareas/TASK-194/planificacion/plan-final.md` (ronda 1). Confirmo su forma (editar lo que existe, sin ficheros ni helpers nuevos, `release.yml` sin cambios) con **tres correcciones** y dos precisiones. Todo lo citado está leído en `develop` (1d96b62e).

## Enfoque propuesto, con rutas y nombres concretos

Orden: MEN-1, MEN-4b (trap), MEN-4a (selección), MEN-2a, MEN-4c y documentación (MEN-2b, MEN-5). Solo dos ficheros: `.github/scripts/primera-tarea.sh` y `docs/distribucion/instalar.md`.

1. **MEN-1** (`primera-tarea.sh:166-168`). Se confirma. Una línea más tras la comprobación de `alcanzado` y antes de la de `LIMITE`:
   `[ "$tope" != plan ] || [ "$motivo" = origin ] || rojo "plan fallo por otra causa (tope=$tope motivo=${motivo:-ninguno})"`.
   Basta con mirar `tope`: si `new` falla, `alcanzado=init` y ya sale rojo en la 167; si `plan` pasa, `tope` queda vacío. El valor `origin` no se lo inventa el script: lo emite `crates/tc2/src/plataforma/deteccion.rs:57` (`.con("motivo", "origin")`) y `paso()` (línea 157) lo extrae con `sed 's/.* motivo=\([^ ]*\).*/\1/p'`.

2. **MEN-4b, trap** (tras `tmp=$(mktemp -d)`, línea 37). Se confirma el patrón de `instalar/install.sh:303-304`, con un cambio: **`cd /` antes del `rm`**. El script hace `cd "$tmp/repo"` en la línea 138 y termina dentro de `$tmp`. En Windows (Git sh) no se puede borrar el directorio de trabajo del propio proceso. Forma: `trap 'cd / && rm -rf "$tmp"' EXIT` y `trap 'cd / && rm -rf "$tmp"; exit 1' INT TERM`.

3. **MEN-4a, selección del binario** (línea 91). Se confirma que se elige por sufijo y se rechaza si no hay exactamente una línea, igual que `install.sh:317-322` y que el `grep -F` con `wc -l -eq 1` de `release.yml:511-512`. **Corrección 1, la derivación del alias:** el plan de la ronda 1 pone `win-x64` fijo en Windows y usa `uname` sin más en Unix. Eso no es lo que hacen los instaladores, y el canal `linea` del mismo script instala con ellos:
   - `instalar/install.ps1:90-99` (`Get-AliasP12`) lee la arquitectura **nativa** y en un Windows ARM64 baja `win-arm64`.
   - `instalar/install.sh:128-133` (`detectar_alias`) convierte `Darwin/x86_64` en `arm64` bajo Rosetta.
   
   Si `primera-tarea.sh` no hace lo mismo, en esas máquinas el canal `ejecutable` prueba un binario y el canal `linea` otro, y nada lo detecta. Propongo copiar la tabla de `detectar_alias` (líneas 128-138) **con el caso de Rosetta**. En Windows, el alias sale de `${PROCESSOR_ARCHITEW6432:-$PROCESSOR_ARCHITECTURE}` (`AMD64` da `win-x64`, `ARM64` da `win-arm64`, cualquier otro valor da `rojo`) y se añade `.exe`. Un comentario de origen remite a las dos funciones. La coincidencia se ancla por el final con el guion delante (`-<alias>` o `-<alias>.exe`), para que `-x64` no case con otra cosa. El nombre exacto `tc2-$version-<alias>`, como en `install.sh:273`, queda descartado porque obligaría a copiar también la lógica de `version_bin` y prerelease (`install.sh:266-268` y `309-316`). El sufijo la evita.

4. **MEN-2a** (líneas 93-114). Se confirma el contrato 0/1/2 de `ejecutable()` (`bajar ... || return 2`). La captura del código va con el precedente interno de `.github/scripts/probar-lanzador.sh:122,140,154,172`: `codigo=0; ejecutable ... || codigo=$?; case $codigo in ...`. No vale `ejecutable ...; codigo=$?`, porque con `set -eu` (línea 27) aborta antes de leer el código. Tampoco `if ejecutable`, que pierde la distinción entre 1 y 2. Los dos usos (104 y 111) cambian juntos.
   El fallo de raíz viene de aquí: `ejecutable` se llama dentro de `if` o de `||`, y en ese contexto `set -e` no actúa. Por eso hoy un `bajar` que falla deja un fichero vacío, el hash no casa y la prueba negativa pasa en verde.

5. **MEN-4c** (cabecera). El aviso se escribe junto al comentario que ya existe en las líneas 38-39 sobre `TC2_NO_MODIFY_PATH`, o se sube a la cabecera (1-26) y se remite a él, para no tener dos textos sobre lo mismo. Contenido: en Windows, la línea instala en el `%LOCALAPPDATA%\taskcodetwo\bin` real (`install.ps1:192`, porque el script hace `unset TC2_INSTALL_DIR` en la línea 40). La línea 124 depende de esa ruta.

6. **MEN-2b** (`instalar.md:460-461`). Se confirma: el canal ejecutable comprueba el script (hash contra `SHA256SUMS` y arranque), no lo que hace el instalador.

7. **MEN-5** (`instalar.md:478-484`). **Corrección 2:** el plan dice "que install.sh detecta y ningún job prueba", y es falso. `win-arm64`, `darwin-x64` y `linux-arm64` están en las matrices de `humo` (`release.yml:150-155`), `instaladores-ensayo` (190-198) y `actualizar-ensayo` (306-311). Solo faltan en la de `primera-tarea` (247-250). La viñeta debe decir eso: "la primera tarea no se recorre en `win-arm64`, `darwin-x64` ni `linux-arm64`; su instalación sí la prueban `instaladores-ensayo` y `actualizar-ensayo`". Si se escribe "ningún job", se documenta como no verificado algo que sí está verificado.

## Qué se extiende y qué se crea

- **Nada nuevo.** No se crean ficheros, funciones públicas, jobs ni parámetros.
- **Se extienden en `primera-tarea.sh`:**
  - `ejecutable()` pasa de 0/1 a 0/1/2.
  - La comprobación final (166-170) gana una línea.
  - La línea 91 sustituye `head -n 1` por la selección por alias.
  - Se añaden dos `trap`.
- **La duplicación es consciente y está acotada.** La tabla de alias aparece ya en `install.sh:125-144` y en `install.ps1:90-100`. Esta sería la tercera copia, porque el script tiene que funcionar suelto. Llevará el comentario de origen.
- **No se toca:** `release-ensayo.sh`, `bajar`, `hash_de`, `paso`, `release.yml` ni la línea final `primera-tarea ok ...`.
- **Corrección 3, sobre lo que demuestra MEN-4a:** en CI, el job `primera-tarea` descarga solo `bin-${{ matrix.alias }}` (`release.yml:258-261`). `ensayo_montar` (`release-ensayo.sh:22-27`) junta un único `.sha256`. Así que el `SHA256SUMS` del job tiene **una línea** y la selección por alias no se ejerce nunca en CI. Solo cuenta cuando el script corre contra una release completa (seis binarios). Para que la CI lo ejerciera habría que bajar todos los `bin-*` (`pattern: bin-*`, `merge-multiple`), y eso cambia `release.yml`. Mi recomendación es **no hacerlo** en esta tarea y anotarlo como no verificado en CI, como ya hace el plan.

## Límites que cruza

- **Contrato de salida de `tc2 plan`:** el token `motivo=origin` de `plataforma/deteccion.rs:57`. MEN-1 convierte una convención de log en un contrato del que depende la CI. Si se renombra el motivo, el job sale en rojo. Esta tarea no lo cambia, pero pasa a depender de él.
- **Formato de `SHA256SUMS`:** `<hash>  <nombre>`, con o sin `*` delante del nombre (líneas 91 y 96). Los nombres siguen la forma `tc2-<version>-<alias>[.exe]` que fijan `release.yml:172` y los instaladores.
- **Tabla de alias P12:** es un contrato implícito compartido por `install.sh`, `install.ps1`, la matriz de `release.yml` y ahora el script.
- **Contrato `Uso:`** (línea 5) y línea final (25, 170): no cambian. Nada fuera del script analiza la línea final (`grep` en el repo: solo la cita `instalar.md:467`, en prosa).
- **Efectos fuera de `$tmp` en Windows** (`%LOCALAPPDATA%` y PATH de usuario): no se cambian, solo se documentan (MEN-4c).

## La decisión de diseño que más me preocupa

**Cómo deriva el alias el canal `ejecutable`.** La ronda 1 lo trató como una duplicación inocua de `detectar_alias`, con `win-x64` fijo. Pero el script mide **dos canales que deben probar el mismo binario**, y el canal `linea` delega la elección en `install.sh` y en `install.ps1`, que tienen reglas propias: la arquitectura nativa del registro en Windows ARM64 y Rosetta en macOS. Una tercera copia que diverja rompe la equivalencia de los canales en silencio. Además, justo en esos sistemas (win-arm64, darwin-x64 bajo Rosetta) no corre ningún `primera-tarea`, según MEN-5.

Recomendación: copiar las dos reglas, Rosetta y nativa en Windows, con un comentario que remita a `install.sh:125` y `install.ps1:90`. Alternativa más fuerte, que dejo a la unificación: tras el canal `linea`, comprobar que el hash del `tc2` instalado coincide con el del binario que eligió el canal `ejecutable`. Así se valida la equivalencia sin fiarse de la copia. Tiene un coste: en macOS habría que confirmar antes que el instalador no modifica el binario.
