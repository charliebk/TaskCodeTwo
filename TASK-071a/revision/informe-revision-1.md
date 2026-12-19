# Informe de revision — TASK-071a (ronda 1)

- Commit revisado: 471d9cef017442021e0822298ef4687f88b1994c
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | .github/scripts/primera-tarea.sh (paso/plan, cola) | implementacion |
| MEN-2 | MENOR | aceptado | .github/scripts/primera-tarea.sh (canal ejecutable) y docs/distribucion/instalar.md | implementacion |
| MEN-3 | MENOR | aceptado | tareas/03-en-revision/TASK-071a/tarea.md (criterios 1 y 2) y .github/workflows/release.yml | plan |
| MEN-4 | MENOR | aceptado | .github/scripts/primera-tarea.sh (SHA256SUMS con varias lineas, rojo sin limpieza, aviso en maquinas reales) | implementacion |
| MEN-5 | MENOR | aceptado | docs/distribucion/instalar.md (cobertura de la matriz) | implementacion |

Sin CRITICO ni IMPORTANTE. Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### Metodo y evidencia

- Clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-071a-rev` (borrado al terminar), sin tocar el repo original.
- Binario `tc2-0.0.0-win-x64.exe` bajado del artefacto del run 49107490333 y servido en 127.0.0.1 con `release-ensayo.sh` (`ensayo_montar`/`ensayo_servir`), con `TC2_NO_MODIFY_PATH=1` y `LOCALAPPDATA` temporal. El PATH real del usuario no se tocó.
- Script sin cambios en Windows (sh de Git/Cygwin y `dash`): `primera-tarea ok segundos=7 sistema=windows alcanzado=new tope=plan motivo=origin`, RC=0.
- Logs de los 4 jobs `primera-tarea` del run 49107490333 (HEAD del run: 5dceb284; los commits posteriores solo tocan docs y autorrevision): windows 6 s, macos 4 s, linux 0 s, linux-pelado 0 s, los cuatro con `alcanzado=new tope=plan motivo=origin`. La tabla de instalar.md cuadra con esas cifras y con «plan para con motivo=origin».
- Mutaciones propias (copias del script en el clon):
  - `SHA256SUMS` servido alterado: rojo `el hash del binario no casa con SHA256SUMS`, RC=1 (falla cerrado).
  - Comparacion de hash neutralizada: rojo `con un SHA256SUMS alterado el binario quedo ejecutable` (la prueba negativa discrimina).
  - `LIMITE=-1`: rojo `la primera tarea tardo 7 s (limite -1)`, RC=1 (el tope discrimina).
  - `PATH=$limpio` anulado: rojo `gh sigue en el PATH` (la guarda funciona; ver nota en MEN-3 sobre el run rojo).
  - Cola del script aislada con un `tc2` falso: ver MEN-1.

### Respuestas a lo preguntado

- **¿Puede dar ok sin haber llegado a `new`?** No. `alcanzado` solo pasa a `init`/`new`/`plan` cuando `paso` devuelve 0; si `init` falla queda `linea`, si falla `new` queda `init`, y ambos acaban en rojo (comprobado con `tc2` falso: `alcanzado=linea tope=init` y `alcanzado=init tope=new` dan RC=1). El `&& ... || true` solo absorbe el fallo de `plan` (o de cualquier eslabon, que luego rechaza la comprobacion final). Sigue siendo posible el ok con `plan` roto por cualquier motivo (MEN-1).
- **Portabilidad POSIX**: sin `local`, sin arrays, sin `[[`, sin `pipefail`. Ejecutado con bash/Cygwin y `dash`, y en CI en Git sh (Windows), sh de macOS y `dash` de ubuntu (runner y contenedor 24.04): verde. `[ ... ] && quitar=si` con `set -e` no aborta (dash lo confirma en el contenedor). Un detalle menor: `for d in $PATH` sin comillas expande globs (`*`, `?`, `[`) en entradas del PATH; no se ha dado en ningun runner.
- **Limpieza del PATH y borrado en `/usr/bin` solo en el runner**: el script nunca borra; solo quita directorios de la variable PATH de su propio proceso. El `sudo rm` esta en el paso del workflow, con `RUNNER_OS = Linux`, rama sin contenedor y solo para rutas bajo `/usr/bin/`. Correcto. La guarda `command -v gh|node|npm` es la que da la garantia (la lista de nombres del bucle es solo una optimizacion).
- **Tope de 900 s y «alcanzado»**: discriminan (mutacion arriba). El cronometro arranca justo antes de la linea de instalacion (reinicia `inicio` en la linea 179 del diff), como pide el plan, y no incluye el canal ejecutable. No hay tope duro dentro del script (un `tc2` colgado lo corta el `timeout-minutes: 20` del job, no el 900).
- **Desviaciones declaradas**: ver MEN-3.

### MEN-1. Un `plan` que falla por cualquier motivo cuenta como ok

`paso` marca `tope=plan` y el script acepta `alcanzado=new` con cualquier causa. El doc afirma «En todos, `plan` para con `motivo=origin`», pero nada lo exige: un `panic` o una señal en `plan` da verde.

Reproduccion (cola del script, lineas desde `alcanzado=linea`, con `"$tc2"` apuntando a un script falso que falla en `plan`):

```
FAKE_FAIL="plan:panic: boom"        -> primera-tarea ok ... alcanzado=new tope=plan motivo=ninguno   (RC=0)
FAKE_RC=139 FAKE_FAIL="plan:"       -> primera-tarea ok ... alcanzado=new tope=plan motivo=ninguno   (RC=0)
FAKE_FAIL="plan:... motivo=origin"  -> primera-tarea ok ... motivo=origin
```

Arreglo trivial: tras el cálculo de `alcanzado`, `[ "$tope" != plan ] || [ "$motivo" = origin ] || rojo "plan fallo sin motivo=origin (motivo=$motivo)"`. Asi el unico fallo tolerado es el hallazgo N8 declarado, y cualquier otro deja de pasar inadvertido.

### MEN-2. El «canal ejecutable» prueba la comparacion del propio script, no codigo del producto

La funcion `ejecutable` (descarga, `hash_de`, comparacion) vive en el script de prueba. El fallo cerrado con `SHA256SUMS` alterado demuestra que `sha256sum` y un `!=` funcionan, no que el producto falle cerrado; lo que ya cubre el producto es la linea (`install.sh`/`install.ps1` con `probar-instalador.sh`, que exige una unica linea por fichero) y `tc2 actualizar`. instalar.md presenta «Ejecutable: ... con un `SHA256SUMS` alterado no queda nada» como comportamiento verificado del canal, sin decir que no hay procedimiento documentado ni codigo propio que lo haga. Ademas la prueba negativa pasa en vacio si falla la **descarga**: `ejecutable` devuelve 1 por cualquier causa y el script lo toma por «el hash no casa».

Reproduccion (mutacion M2: `bajar` falla con 22 solo para `exe-malo/`): sale `canal=ejecutable con hash alterado: no queda nada` y `primera-tarea ok`, RC=0, sin que el hash haya intervenido. Con descarga fallida en el caso bueno, el rojo dice «el hash del binario no casa» aunque la causa sea de red.

Propuesta: distinguir en `ejecutable` el return de descarga (2) del de hash (1) y exigir 1 en el caso alterado; y en instalar.md decir que el canal ejecutable comprueba que el binario descargado arranca sin Node y que su hash casa con `SHA256SUMS`, y que la garantia de «alterado = nada instalado» del producto es la de la linea.

### MEN-3. Desviaciones frente al plan y criterios de `tarea.md` sin reescribir; job sin efecto sobre `publicar`

Valoracion de las dos declaradas:

- **Job dentro de `release.yml` en vez de `instalacion-limpia.yml`**: razonable y mejor que lo planeado para la reutilizacion (los binarios salen de `needs: build`, sin recompilar; usa `ensayo_montar`/`ensayo_servir`; mismo filtro `paths`, SHAs de acciones fijados, `permissions: contents: read`, `persist-credentials: false`). El motivo del plan para un workflow nuevo (release.yml «solo corre en tags o rutas») ya no aplica, porque se añadio la ruta al filtro. Se acepta. Costes: 4 jobs mas (uno macOS) por cada push que toque esas rutas.
- **Hasta `new`/`plan` con remoto bare en vez de `review` contra el repo E2E**: justificada (sin secretos en el repo; subir la clave de la App es decision de la persona) y honesta en el doc («No verificado» y la lista). Se acepta como recortada, pero el criterio 2 sigue diciendo «hasta `review` contra el repo E2E» y el 1 nombra `instalacion-limpia.yml` y «contenedores pelados» (plural, plan: ubuntu + alpine; solo hay ubuntu:24.04).

Pendiente (documental): reescribir los criterios 1 y 2 de `tarea.md` (o dejarlo dicho en `## Resultado` con la aceptacion de la persona), porque de otro modo `finish` cierra con criterios literalmente sin cumplir. Tambien: la cabecera de `release.yml` («Antes de publicar nada, ...») no menciona el job y `publicar` **no** lo tiene en `needs` (los demas ensayos si): un `primera-tarea` en rojo no impide publicar. Decidir y escribir si es intencional (hoy mide, no bloquea).

Nota sobre la evidencia del rojo: el run 49103824766 es rojo por `sin git no hay primera tarea` (se quito `/usr/bin` del PATH), es decir, por el exceso de limpieza que motivo el fix 5dceb284. No es un rojo de «PATH sin limpiar»; la autorrevision lo cita asi. La guarda `gh sigue en el PATH` no se ha visto saltar en CI; la mutacion local (`PATH=$limpio` anulado) la confirma: `ROJO: gh sigue en el PATH: /c/Program Files/GitHub CLI/gh`.

### MEN-4. Detalles del script que no rompen hoy (portabilidad / maquinas reales)

- `binario=$(awk '{print $2}' SHA256SUMS | ... | head -n 1)`: con la release publicada (6 binarios en `SHA256SUMS`, la linea prevista en 071b) tomaria el primero, que no tiene por que ser el del sistema (en `install.sh` hay una unica linea por fichero). Hoy solo se sirve un binario por job. Pasar el alias o el nombre esperado por argumento antes de usarlo contra una release publicada.
- Cuando acaba en rojo (`rojo`) no se borra `$tmp` (binario, repo, remoto); no hay `trap`. En un runner da igual; el propio script dice que tambien corre en maquinas reales.
- En Windows la linea instala en el `%LOCALAPPDATA%\taskcodetwo\bin` real y, sin `TC2_NO_MODIFY_PATH=1`, cambia el PATH de usuario. El unico aviso es un comentario en el cuerpo; la cabecera deberia decirlo (yo lo ejecuté con las dos variables, como se pedia).
- `init`, `new` y `plan` corren con el `HOME` real, no con el nuevo: una maquina limpia «de verdad» tendria el estado de `tc2` por crear, y en una maquina real se ensucia el del usuario.

### MEN-5. instalar.md: alcance de la matriz

La tabla dice Windows/macOS/Linux/contenedor, pero solo se prueban `win-x64`, `darwin-arm64` y `linux-x64` (nada de `win-arm64`, `darwin-x64` ni `linux-arm64`, ni alpine), y los runners de las imagenes son los `-latest` de hoy (ubuntu 26.04 en el run, el contenedor es 24.04). Añadir una linea a «No verificado» o una columna «alias». Las cifras de la tabla (6/4/0/0 s), el run citado y «`plan` para con `motivo=origin`» si cuadran con los logs.

## Regla 4D

- Duplicacion: cumple. `rojo` y `bajar` repiten el patron de los otros scripts, pero cada script lleva su prefijo y `bajar` aqui escribe a fichero (el de probar-instalador.sh escribe a stdout y cae a wget); `hash_de` repite la decision de `install.sh`, que debe poder ir suelto con `curl | sh`. No se reimplementa `ensayo_montar`/`ensayo_servir`: se cargan. Sin incoherencia concreta demostrable. Ver MEN-2 por la comparacion de hash propia
- Desviacion: MEN-3 (criterios de tarea.md y workflow en release.yml, declaradas; falta reescribir los criterios). El diff no se va de alcance
- Diluvio: cumple (un script, un job, una seccion de doc; sin capas añadidas)
- Disfraz: MEN-1 (plan roto da verde) y MEN-2 (el canal ejecutable comprueba logica del propio script; prueba negativa en vacio si falla la descarga). Las mutaciones de hash, tope y PATH si ponen rojo

## Lecturas fuera del contexto permitido

- `.github/scripts/release-ensayo.sh`, `.github/scripts/probar-instalador.sh` e `instalar/install.sh` (solo lectura): para comprobar el montaje de la release de ensayo y la duplicacion de `bajar`/hash (Regla 4D) y la regla de una linea por fichero.
- Logs de los runs 49107490333 y 49103824766 con `gh run view` (solo lectura) y artefacto `bin-win-x64` del run 49107490333 (descarga) para ejecutar el script en local.
- `.github/workflows/release.yml` completo en el commit revisado (`needs` de `publicar`, cabecera).
