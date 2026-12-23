# Brainstorm testing (ronda 2) — TASK-194

Pregunta: ¿cómo se demuestra que esto funciona y cómo envejece?
Punto de partida: `planificacion/plan-final.md` (ronda 1). Lo confirmo en lo
esencial, pero corrijo cuatro cosas que cambian el plan de pruebas:

1. **En CI la selección por sufijo no se ejerce nunca.** El job `primera-tarea`
   baja solo `bin-${{ matrix.alias }}` (`release.yml:258-261`) y
   `ensayo_montar` hace `cat bin/*.sha256 > SHA256SUMS` (`release-ensayo.sh:26`):
   en CI el `SHA256SUMS` tiene **una sola línea**, y `head -n 1` acierta
   siempre. Toda la evidencia de MEN-4a sale de la prueba local; el job de CI
   solo demuestra que la derivación del alias no rompe los tres sistemas de la
   matriz.
2. **El `SHA256SUMS` publicado va ordenado** (`release.yml:451`,
   `sort -k 2`): `darwin-arm64` primero y `win-x64` último. Con las seis
   líneas en ese orden, la mutación "volver a `head -n 1`" no se ve en un Mac
   arm64 y la mutación "`tail -n 1`" no se ve en Windows x64 (la máquina de
   desarrollo). El fixture tiene que poner la línea del host **en medio**, a
   mano; no vale montarlo con `ensayo_montar` sobre los seis ficheros.
3. **MEN-5: "ningún job prueba" es falso.** `win-arm64`, `darwin-x64` y
   `linux-arm64` están en las matrices de `humo` (151-155),
   `instaladores-ensayo` (192-198), `actualizar-ensayo` (307-311),
   `verificar-release` (493-497) y `verificar-instaladores` (544-550). Solo
   faltan en la de `primera-tarea` (247-250). La viñeta de `instalar.md` debe
   decir "fuera de la matriz de `primera-tarea`", y la prueba de la
   documentación lo tiene que comprobar (abajo, P15).
4. **En Windows, el script instala en el `%LOCALAPPDATA%` real y quita
   `TC2_INSTALL_DIR`** (`primera-tarea.sh:40`, `:123-124`;
   `install.ps1:190-192`). Una prueba local "tal cual" en la máquina de Carlos
   pisa su `tc2.exe` de `%LOCALAPPDATA%\taskcodetwo\bin` y, sin
   `TC2_NO_MODIFY_PATH=1`, le cambia el PATH de usuario. El plan de la
   ronda 1 no lo prevé (ver "Arnés" abajo).

---

## Qué es observable sin llamar a ningún agente

Todo es observable desde fuera del script, sin leer su código:

| Observable | Dónde | Contra qué recurso real |
|---|---|---|
| Código de salida (0/1/2) | proceso | — |
| Mensaje exacto de `ROJO:` en stderr | `rojo()`, `primera-tarea.sh:42-45` | — |
| Línea `canal=ejecutable ok ... binario=<nombre>` | `:107` | qué binario eligió de verdad |
| Última línea `primera-tarea ok ... alcanzado= tope= motivo=` | `:170` | el `tc2 plan` real (en CI y en la prueba A) |
| Contenido de `TMPDIR` al terminar | `mktemp -d` respeta `TMPDIR` (GNU, BSD y el sh de Git) | sistema de ficheros |
| Peticiones que llegan al servidor de ensayo / a un `curl` interpuesto | log del doble de `curl` | si llegó a bajar el binario o no |
| Cabecera del script (líneas antes de `set -eu`) | `:1-26` | — |
| Viñetas de `instalar.md` (canal ejecutable, "No verificado") | `docs/distribucion/instalar.md:459-461`, `:478-484` | matrices de `release.yml` |
| Log del job `primera-tarea` en GitHub Actions | tras el push | runners `windows-latest`, `macos-latest`, `ubuntu-latest` y contenedor `ubuntu:24.04` (este último con `sh` = dash) |

El recurso real que más vale: el **`tc2` real** respondiendo a `plan` sin
plataforma. La cadena exacta del motivo la decide el binario, no el script:
el fixture falso de `tc2` no se inventa el texto, se copia de una ejecución
real (prueba A o el log del run 49107490333 que cita `instalar.md:466`).

### Arnés local (no se crea en el repo; vive en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-194` y se borra al terminar)

Dos montajes, porque la máquina es Windows y hay que cubrir alias que no son
el suyo:

- **A — Windows nativo, `tc2.exe` real.** Release de ensayo con seis nombres:
  `tc2-<V>-win-x64.exe` es el `tc2.exe` compilado en local (su `--version`
  da `tc2 <V>`) y los otros cinco son ficheros basura con su hash correcto.
  Se sirve con `ensayo_servir` de `release-ensayo.sh` (necesita python y
  curl). Se lanza con **`LOCALAPPDATA`, `HOME` y `USERPROFILE` apuntando a
  carpetas del arnés y `TC2_NO_MODIFY_PATH=1`**; `install.ps1` lee
  `$env:LOCALAPPDATA` (línea 192) y el script no lo toca, así que basta con
  el entorno. Antes y después: hash de `%LOCALAPPDATA%\taskcodetwo\bin\tc2.exe`
  real y valor del PATH de usuario, iguales. Demuestra: sufijo con `.exe`,
  motivo real de `plan`, y el `trap` en Windows.
- **B — doble de `uname` y `tc2` falso de shell.** Un directorio al principio
  del PATH con un `uname` que responde lo que diga `FALSO_SO`/`FALSO_ARQ`
  (`Linux`/`x86_64`, `Linux`/`aarch64`, `Darwin`/`x86_64`, `Darwin`/`arm64`).
  Ese directorio no lleva `gh`, `node` ni `npm`, así que el filtro del PATH
  (`:54-67`) lo conserva. Con `so=unix` el script va por `install.sh` con
  `HOME=$tmp/home` y no toca `%LOCALAPPDATA%`; `install.sh` también usa
  `uname` (`detectar_alias`, 125-144) y elige el mismo nombre. Los seis
  `tc2-*` sin `.exe` son el mismo script sh (con shebang), que responde a
  `--version`, `doctor`, `init`, `new` y `plan` según `FALSO_PLAN`
  (`origin`, `panic`, `otro`, `ok`). En el mismo directorio, opcionalmente,
  un `curl` que delega en el real y falla cuando sus argumentos contienen
  `FALSO_CURL_FALLA` (p. ej. `exe-malo/`). Demuestra: tabla de alias para
  valores que el host no tiene, MEN-1 y MEN-2.

Los dos se ejecutan con el `sh` de Git (bash en modo POSIX). **dash no se
prueba en local**: lo demuestra el contenedor `ubuntu:24.04` del job
(`release.yml:273-274`, `sh` = dash), y se dice así en el `## Resultado`.

---

## Plan de pruebas, cada una con su mutación

Formato: caso → lo que se exige → **mutación que la pone roja**.

### MEN-1 (criterio 1)

- **P1. `plan` falla con `motivo=origin`** (B, `FALSO_PLAN=origin`, texto
  copiado del `tc2` real; y A con el `tc2` real) → salida 0, última línea
  con `alcanzado=new tope=plan motivo=origin`.
  Mutación: comprobar `motivo=origin` con `!=` invertido, o exigir que
  `tope` esté vacío → rojo.
- **P2. `plan` hace panic sin `motivo=`** (`FALSO_PLAN=panic`: escribe
  `thread 'main' panicked` y sale 101) → salida 1 y stderr con
  `ROJO: plan fallo por otra causa (motivo=)`.
  Mutación: quitar la comprobación nueva (es el código de hoy:
  `alcanzado=new` basta y sale verde) → la prueba pasa a verde y falla.
- **P3. `plan` falla con otro motivo** (`FALSO_PLAN=otro`, `motivo=plataforma`)
  → salida 1, mismo mensaje con `motivo=plataforma`.
  Mutación: aceptar cualquier `motivo` no vacío (`[ -n "$motivo" ]`) → verde.
- **P4. Motivo que empieza por `origin` pero no lo es** (`motivo=origin2`)
  → rojo. Mutación: `case $motivo in origin*)` → verde.
- **P5. `plan` pasa** (`FALSO_PLAN=ok`, sale 0) → salida 0, `alcanzado=plan
  tope=ninguno motivo=ninguno`. Este caso no está en la ronda 1 y hace falta.
  Mutación: exigir `motivo=origin` sin mirar `tope` (incondicional) → rojo.

### MEN-4a, selección por sufijo (criterio 2)

Fixture común: `SHA256SUMS` de seis líneas **escrito a mano**, con la línea del
host en tercera o cuarta posición (ni primera ni última; ver punto 2 del
principio).

- **P6. Elige el del sistema** (A con `win-x64`; B con `Linux/x86_64`,
  `Linux/aarch64`, `Darwin/x86_64`, `Darwin/arm64`) → la línea
  `canal=ejecutable ok ... binario=` nombra exactamente el del alias, y la
  última línea es `ok`.
  Mutaciones: `head -n 1` o `tail -n 1` → nombra otro binario (y en A el
  `--version` falla); casar por `x64$` en vez de `-linux-x64$` → dos líneas
  (`darwin-x64` y `linux-x64`) → rojo; olvidar el `.exe` en Windows → cero
  líneas → rojo en A; tabla sin `aarch64` (solo `arm64`) → rojo en B con
  `Linux/aarch64`.
- **P7. Cero líneas** (`SHA256SUMS` sin el alias del host) → salida 1 con el
  **mensaje propio de la selección** y **ninguna petición del binario** en el
  log del `curl` interpuesto o del servidor.
  Mutación: si no hay ninguna, caer a `head -n 1` → el script también sale
  rojo, pero más tarde ("el ejecutable dice ..."); solo el mensaje exacto y
  la ausencia de descarga la delatan.
- **P8. Dos líneas** con el mismo sufijo; el caso realista es
  `tc2-<V>-linux-x64` y `tc2-<V>-rc.1-linux-x64` (los nombres con sufijo de
  versión existen desde TASK-193b, `install.sh:309-316`) → rojo con el
  mensaje de "no hay exactamente una".
  Mutación: quedarse con la primera de las que casan → verde.

### MEN-4b, `trap` (criterio 2)

Se observa con `TMPDIR` apuntando a una carpeta vacía del arnés.

- **P9a. Éxito** (P1) → `TMPDIR` vacío al terminar. Mutación: quitar
  `trap ... EXIT` → queda `tmp.XXXX`.
- **P9b. Rojo temprano** (P7) y **rojo tardío** (P2) → `TMPDIR` vacío.
  Misma mutación.
- **P9c. En Windows (A), en éxito.** El script hace `cd "$tmp/repo"`
  (`:138`) y el `trap` de EXIT corre en ese mismo proceso: Windows no deja
  borrar el directorio de trabajo de un proceso vivo, así que es probable que
  `rm -rf "$tmp"` deje `tmp.XXXX/repo` (y el `rm` fallido no cambia el código
  de salida, así que nadie lo ve). No lo he ejecutado: la prueba lo decide.
  Si queda, el `trap` necesita salir del directorio antes de borrar.
  Mutación (si se añade el `cd`): quitarlo → `TMPDIR` no vacío en A.
- **P9d (opcional). Señal.** Con un `curl` interpuesto que duerme, `kill
  -TERM` al script → `TMPDIR` vacío. Mutación: quitar el `trap ... INT TERM`.
  Solo significativo en dash (en dash el EXIT no corre al morir por señal);
  en local con el sh de Git no prueba lo mismo. Si no se hace, se anota
  como no verificado.

### MEN-4c, aviso en la cabecera (criterio 2)

- **P10.** `sed -n '1,/^set -eu/p' primera-tarea.sh` contiene `LOCALAPPDATA`
  **y** `TC2_NO_MODIFY_PATH`. Mutación: borrar el aviso → rojo.
  Ojo: un `grep LOCALAPPDATA` sobre todo el fichero ya pasa hoy (línea 124),
  y `TC2_NO_MODIFY_PATH` ya sale en la línea 38; por eso se acota a la
  cabecera.

### MEN-2 (criterio 3)

- **P11. Descarga fallida en la prueba negativa** (B,
  `FALSO_CURL_FALLA=exe-malo/`) → salida 1 con el mensaje de "no se pudo
  bajar" del canal negativo. Hoy sale **verde**: dentro de `if ejecutable`,
  `set -e` no actúa, `bajar` falla, `hash_de` de un fichero que no existe da
  vacío, el hash "no casa", `return 1`, y la línea 114 pasa porque no hay
  fichero. Es la mutación M2 del informe.
  Mutación: quitar el `|| return 2` tras `bajar` (o tratar 2 como 1) → verde.
- **P12. Descarga fallida en el caso bueno** (`FALSO_CURL_FALLA=/exe/`) →
  salida 1 con "no se pudo bajar el binario", **no** "el hash no casa".
  Mutación: el caso bueno no distingue 2 de 1 → mensaje de hash → rojo de la
  prueba (que mira el mensaje).
- **P13. Hash alterado de verdad** (la ruta normal: es lo que ya hace el
  script en cada ejecución) → `ejecutable` devuelve exactamente 1 y la línea
  `canal=ejecutable con hash alterado: no queda nada`. Mutación: devolver 2
  también por hash (o `return` sin código) → rojo. Es la red de regresión
  de lo que ya funcionaba.

### Documentación (criterios 3 y 4)

- **P14 (MEN-2b).** La frase "comprueba el script, no el producto" (o la que
  se elija) está **dentro de la viñeta `**Ejecutable**`** (`instalar.md:460-461`),
  no en cualquier sitio del fichero. Es una comprobación de texto: la mutación
  es borrarla; no demuestra nada más y hay que decirlo así.
- **P15 (MEN-5), la que de verdad vale.** Una prueba que lea las matrices de
  `release.yml` y compare: alias de `build` (6) − alias de `primera-tarea` (3
  distintos) = alias de la viñeta nueva de "No verificado" (3). Encaja en
  `xtask/src/workflows.rs`: `yaml()` ya entiende los mapas en flujo
  `{ alias: ..., runner: ... }` (`escalar_o_flujo`, 302-332), y el patrón de
  leer un `.md` del repo con `include_str!` ya existe (`carril.md`,
  `revision-ia.md`, 3498 y 3595). `run_del_paso` y `bash` **no** hacen falta
  para esto.
  Mutaciones: añadir `win-arm64` a la matriz de `primera-tarea` sin tocar la
  doc → rojo; quitar un alias de la viñeta → rojo.
  Por confirmar: ningún test de `xtask` lee hoy `release.yml` (solo lo
  nombran comentarios en `main.rs:13` y `lanzadores.rs:10`); si `leer_yaml`
  no traga el fichero entero, se ve en la primera ejecución. Si no se quiere
  esta prueba nueva (tarea "simple", ciclo corto), queda P15 como `grep` de los
  tres alias en el bloque "No verificado" **más** que la viñeta diga
  "`primera-tarea`", y el envejecimiento se anota como riesgo.

### ¿Encajan `run_del_paso` y `bash` de `xtask` para el script?

Mirado `xtask/src/workflows.rs:1108-1183`. Mi recomendación: **no** meter el
arnés A/B en `cargo test` en esta tarea.

- `bash()` ejecuta un trozo de script con un entorno; sirve para un `run:` o
  una función pura. `primera-tarea.sh` no es una biblioteca: es de punta a
  punta, necesita servidor HTTP en un puerto fijo (8765 en CI), python, curl,
  git, y en Windows nativo llama a `powershell.exe` contra `%LOCALAPPDATA%`.
  Llevarlo a `cargo test` mete un puerto y un servidor en la suite que corre
  en cada PR (choca con "no solapar verificaciones") y, en Windows, el
  peligro del punto 4 en cada `cargo test`.
- Probar solo la selección con `bash()` obligaría a sacar el `awk` a una
  función cargable o copiarlo en Rust; lo primero es decisión de
  arquitectura y lo segundo es una copia (Regla 4D, Duplicación) que prueba
  la copia y no el script.
- `run_del_paso` sí serviría para una comprobación barata del contrato
  `Uso:` (que el paso "Primera tarea" llama al script con tres argumentos);
  como `release.yml` no cambia, no aporta a esta tarea.

Lo que sí encaja es P15 (estático, sin `bash`).

---

## Aserciones trampa que hay que evitar en esta tarea concreta

1. **"Sale con código 1" como única aserción de un rojo.** El script tiene
   muchos caminos a `rojo()`. La caída a `head -n 1` con cero líneas (P7), el
   M2 (P11) y el caso bueno con descarga fallida (P12) acaban en rojo por
   otro camino y la prueba seguiría pasando con la mutación. Siempre: código
   **y** mensaje exacto.
2. **Fixture de `SHA256SUMS` en orden alfabético o con una sola línea.**
   Una línea es lo que hay en CI y no demuestra nada de MEN-4a; el orden
   alfabético esconde `head -n 1` en Mac arm64 y `tail -n 1` en Windows x64.
3. **Decoys que no comparten sufijo.** Si los otros cinco nombres no
   comparten fragmentos con el del host, un `awk` que case por `x64` o por
   `arm64` pasa. Hace falta `darwin-x64` junto a `linux-x64`, y
   `win-arm64.exe` junto a `win-x64.exe`.
4. **Inventarse el texto de `motivo=origin` en el `tc2` falso.** El `sed` de
   `paso()` (`:157`) exige un espacio antes de `motivo=` y corta en el
   siguiente espacio; un falso que escriba `motivo=origin` al principio de
   línea, o `motivo=origin.`, prueba otra cosa que el binario real. Se copia
   la línea del `tc2` real.
5. **`grep LOCALAPPDATA primera-tarea.sh`.** Ya pasa hoy (línea 124). Acotar
   a la cabecera (P10).
6. **`grep win-arm64 instalar.md` sin más.** Pasa con una viñeta que diga
   algo falso ("ningún job los prueba"); hay que comprobar que la viñeta
   habla de la matriz de `primera-tarea`, o mejor P15.
7. **"`$tmp` borrado" sin saber dónde está `$tmp`.** El script no lo imprime.
   Se observa con `TMPDIR` propio y vacío, no buscando `tmp.*` en `/tmp`
   (en el sh de Git, `/tmp` es el `%TEMP%` compartido con todo lo demás).
8. **Dar por probado dash en local.** En Windows `sh` es bash. dash lo prueba
   el contenedor del job; hasta el push, "no verificado".
9. **Dar por probada la selección en CI.** Con una línea en `SHA256SUMS`,
   el job verde no dice nada de MEN-4a (punto 1).
10. **Prueba A sin aislar.** Sin `LOCALAPPDATA` propio y
    `TC2_NO_MODIFY_PATH=1`, la prueba "pasa" y de paso reemplaza el `tc2.exe`
    de la máquina y su PATH de usuario. La aserción de "antes y después
    iguales" forma parte de la prueba.

---

## Qué pruebas existentes cambian de expectativa

- **Ninguna prueba automática de `cargo test` toca `primera-tarea.sh`**
  (búsqueda de `\.github/scripts` en `xtask/` y `crates/`: solo un
  comentario en `crates/tc2/tests/desinstalar.rs:8` sobre
  `probar-instalador.sh`). No hay `shellcheck` en CI (solo comentarios de
  desactivación sueltos). Nada que actualizar ahí.
- **Job `primera-tarea` de `release.yml`.** Su expectativa no cambia en
  forma (última línea igual, `binario=` igual porque solo hay una línea),
  pero **se endurece**: hoy cualquier fallo de `plan` es verde; tras MEN-1,
  si el `tc2` real deja de decir `motivo=origin` sin plataforma, el job se
  pone rojo en los cuatro sistemas. Es lo buscado, pero hay que verlo verde
  en el primer push antes de cerrar (hoy está "verificado el 2026-12-13" con
  el script viejo).
- **Tabla de `instalar.md:466-476`** ("Verificado el 2026-12-13, run
  49107490333"). Sigue siendo cierta para el script viejo; tras el cambio
  la evidencia es otra ejecución. O se actualiza el run tras el push, o se
  dice que la tabla es del script anterior.
- **Siguen valiendo de red de regresión:**
  - `crates/tc2/tests/referencia.rs:465`
    (`migracion_legado_no_sale_en_referencia_ni_guias`) lee
    `distribucion/instalar.md`: el texto nuevo no puede nombrar
    `actualizar --simular`, `--taskcode`, etc.
  - Los lint de workflows de `xtask/src/workflows.rs`: `release.yml` no
    cambia, así que no se mueven; si al final se tocara, son la red.
  - La propia línea `canal=ejecutable con hash alterado: no queda nada` del
    job (P13) sigue siendo la regresión del caso que ya funcionaba.
  - Los jobs `instaladores-ensayo` / `verificar-instaladores` siguen
    probando `install.sh` y `detectar_alias` en los seis alias; el script
    solo copia esa tabla, así que son la referencia contra la que se mide la
    copia.

---

## Cómo envejece

1. **El motivo `origin` es un contrato con el binario, no con el script.**
   El día que `tc2 plan` funcione sin plataforma con un remoto local, o que
   se renombre el motivo, el job se pone rojo. La tentación será "arreglarlo"
   aceptando cualquier motivo, que deshace MEN-1 sin que nada lo note. Lo que
   lo protege es que P2/P3 se repitan (o que el mensaje de rojo diga qué
   motivo llegó, para que quien lo arregle cambie el esperado y no la regla).
2. **La tabla de alias está en tres sitios** (`install.sh:125-144`,
   `install.ps1:96-97` y ahora `primera-tarea.sh`). Diferencia ya visible:
   `install.sh` trata un shell x64 bajo Rosetta como `arm64`
   (`sysctl.proc_translated`, 128-133). Si la copia del script no lo hace,
   en un Mac arm64 con terminal Rosetta el canal ejecutable elige
   `darwin-x64` y el canal línea `darwin-arm64`: los dos verdes, probando
   binarios distintos. Un alias nuevo (otro triple, `linux-riscv64`) se
   añade en `install.sh` y nadie se acuerda del script: falla cerrado (cero
   líneas → rojo) **si** P7 está bien hecho; si alguien pone caída a
   `head -n 1`, falla abierto.
3. **Añadir un runner a la matriz de `primera-tarea`** (p. ej.
   `windows-11-arm`): el sh de Git puede informar `x86_64` bajo emulación,
   busca `win-x64.exe` en un `SHA256SUMS` que solo trae `win-arm64.exe` →
   rojo con mensaje de selección (bien), y la viñeta de MEN-5 queda
   desfasada en silencio salvo que exista P15.
4. **Si alguien cambia el job para bajar todos los binarios** (`bin-*`), la
   selección por sufijo pasa a ser lo único que separa el binario bueno de
   cinco que no arrancan; entonces P6-P8 dejan de ser "solo local" y conviene
   que esa misma tarea lo diga en `instalar.md`.
5. **Nombres de fichero.** Si la release pasa a publicar archivos
   (`.tar.gz`, `.zip`) o nombres por triple, cero líneas → rojo (bien). Si
   llegan a convivir `tc2-<V>-<alias>` y `tc2-<V>-rc.N-<alias>` en una misma
   release, el script se pone rojo (dos líneas) mientras `install.sh` sigue
   funcionando porque prefiere el nombre completo (`install.sh:311-316`).
6. **Un segundo `trap ... EXIT`.** En sh un `trap` nuevo reemplaza al
   anterior sin avisar. Quien añada, por ejemplo, un servidor propio con su
   `trap 'kill ...' EXIT` deja de borrar `$tmp`. Solo P9 lo detecta.
7. **CRLF o `*` en `SHA256SUMS`.** Hoy `xtask empaquetar` escribe `hash  nombre`
   con LF (`main.rs:202-206`, `dist::linea_suma`) y el script quita un `*`
   inicial. Un `SHA256SUMS` regenerado en Windows con CRLF haría que el
   anclaje `$` del sufijo no case → cero líneas → rojo (falla cerrado,
   aceptable); conviene que el `awk` de selección quite el `*` igual que el de
   la línea 96, o los dos dejarán de coincidir.

---

## Resumen para el unificador

- Confirmo el enfoque de la ronda 1 y su plan por criterio.
- Cambio: añadir P5 (`plan` pasa), P4 (`origin2`), P7 con aserción de "no se
  bajó nada", P9c (`trap` en Windows con `cd "$tmp/repo"`), y el fixture con
  la línea del host en medio.
- Cambio: arnés A con `LOCALAPPDATA`/`HOME`/`USERPROFILE` propios y
  `TC2_NO_MODIFY_PATH=1`, y arnés B con doble de `uname` (y de `curl`) para
  cubrir alias ajenos y MEN-2 sin tocar la máquina.
- Corrijo MEN-5: los tres alias sí los prueban otros jobs; la nota es "fuera
  de la matriz de `primera-tarea`". Propongo P15 en `xtask/src/workflows.rs`
  (con `yaml()`, sin `bash`) como guardia del envejecimiento; si no entra, se
  anota.
- `run_del_paso`/`bash` no encajan para el script de punta a punta en esta
  tarea.
- No verificado hasta el push: dash, macOS, Linux real y el job entero.
