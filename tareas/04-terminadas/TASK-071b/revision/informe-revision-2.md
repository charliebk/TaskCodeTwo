# Informe de revision — TASK-071b (ronda 2)

- Commit revisado: bfff07af5e2a9ba35e2dba95ba2780eb4b0c027b
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | tareas/03-en-revision/TASK-071b/tarea.md (## Resultado, tabla, fila Windows x64) | implementacion |
| MEN-5 | MENOR | aceptado | tareas/03-en-revision/TASK-071b/tarea.md (## Resultado, tabla, columna Ejecutable de las filas Windows arm64, macOS x64 y Linux arm64) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

### IMP-1 (ronda 1) — corregido

La celda Ejecutable de Windows x64 ya no dice «y en esta maquina» y la celda Linea
ya no dice «ensayo de la guia hasta PR»: ambas quedan con `windows-latest (run
49107490333)`. La frase que sustituye, «El ensayo de la guia uso un `tc2.exe` de
develop copiado a mano: no verifica ningun canal de instalacion en esta maquina»,
recoge la reproduccion de la ronda 1 (el lanzador `task-071-guia\bin\tc2` ejecuta
`tc2-real.exe` copiado, no el instalador ni el binario de `SHA256SUMS`).
Comprobado contra el run 49107490333 (`gh run view ... --json jobs`): en
win-x64 salieron `success` `primera-tarea`, `humo`, `instaladores-ensayo`,
`actualizar-ensayo` y `lanzador-ensayo`. Las dos celdas de Windows x64 ya solo
afirman lo que esos jobs ejercitan.

### MEN-5 (nuevo, introducido por la correccion) — la celda Ejecutable de tres filas cita el canal linea

Las celdas Ejecutable de Windows arm64, macOS x64 y Linux arm64 dicen «verificado
... solo por instaladores-ensayo». Ese job (`.github/workflows/release.yml`,
lineas 180-225) ejecuta `install.sh` / `install.ps1` servidos en 127.0.0.1: es
evidencia del canal **linea**, no del ejecutable. La evidencia directa del
binario es `humo` (sha256 del artefacto y arranque sin Node,
`release.yml` lineas 139-170), que tambien salio `success` en esas tres
plataformas (`humo (win-arm64)`, `humo (darwin-x64)`, `humo (linux-arm64)`).
La celda Linea de esas filas dice «igual que ejecutable», con lo que la misma
evidencia (instaladores) acaba atribuida a los dos canales y la del ejecutable
(humo) no aparece.

No es una sobre-afirmacion: el instalador descarga el binario, comprueba su hash
contra `SHA256SUMS` y ejecuta `tc2 --version` (`.github/scripts/probar-instalador.sh`),
y los tres jobs son `success`. Es una cita mal asignada: cambiar en las tres
celdas Ejecutable «instaladores-ensayo» por «humo» (y dejar la Linea con
instaladores-ensayo, que es lo que realmente prueba) la hace verificable con su
fuente correcta. Severidad MENOR; no bloquea el cierre.

Reproduccion: `gh run view 49107490333 -R charliebk/TaskCodeTwo --json jobs -q '.jobs[]|.name+" "+.conclusion'`
(las tres lineas `humo (...)` y `instaladores-ensayo (...)` de esas plataformas, todas `success`)
y lectura de `.github/workflows/release.yml` (job `instaladores-ensayo`: solo
ejecuta los instaladores; job `humo`: sha256 y arranque del binario).

### Comprobado y correcto (sin hallazgo)

- **Correccion del criterio 1**: la marca «— parcial: llega a PR aprobado, no a tarea terminada (`finish` parado, G3)» coincide con el `## Resultado` (no completado, `finish` con `regla-4d-sin-informe`). No se reabre aqui: es MEN-2 de la ronda 1 y lo comprueba quien coordina.
- **Filas arm64 y macOS x64** (MEN-1 de la ronda 1, comprobado porque la correccion lo toca): Windows arm64 y macOS x64 cuentan con `instaladores-ensayo (win-arm64)` y `instaladores-ensayo (darwin-x64)` en `success`; Linux arm64 con `instaladores-ensayo (linux-arm64)` y `(linux-arm64, alpine)` en `success`. Los alias de runner coinciden con la matriz de `release.yml`. La nota «sin quitar gh/node» es fiel a `instaladores-ensayo`, que no quita esas herramientas del PATH.
- **Nota bajo la tabla**: ya no afirma que los instaladores «verifican» el canal ejecutable en esta maquina; describe el tc2 copiado a mano. Coherente con el registro.
- **Registro y esperas** (MEN-3 de la ronda 1, tocado por la correccion): `aceptacion/registro-ensayo.md` y `aceptacion/esperas.txt` existen en el diff con las horas por orden y las esperas; la hora de «Fin» se atribuye al subagente y el registro acaba en 13:28:20. Honesto.
- **Autorrevision y transiciones**: las lineas nuevas (`review` 13:33:59Z, coste revision 13:33:48Z, `tokens_revision: 2257440`) son coherentes: en la fila de revision, 46 + 97575 + 2142322 + 17497 = 2257440, igual que `tokens_revision`.

### Busqueda de lo que la correccion abre

Revisado el diff `ae531fa0..HEAD` de `tarea.md` y `aceptacion/`. La unica
cosa nueva que encuentro es MEN-5. No veo ninguna contradiccion entre la tabla y
la nota ni entre la tabla y el registro, y las celdas que cambian no introducen
ninguna afirmacion sin fuente en el run.

## Regla 4D

- Duplicacion: cumple (sin codigo nuevo; la tabla no repite otra fuente de evidencia de forma que haya que tocar dos sitios para cambiar un hecho).
- Desviacion: cumple (solo cambia `tareas/`, dentro de la tarea).
- Diluvio: cumple (el texto nuevo es la misma informacion en menos palabras).
- Disfraz: cumple. MEN-5 es una cita mal asignada de canal, no una prueba que pase sin ejercitar nada: el job citado si ejecuta el binario via instalador.

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-071b/revision/informe-revision-1.md`: es la fuente de los hallazgos a verificar (la peticion la nombra).
- `.github/workflows/release.yml` (jobs `instaladores-ensayo`, `humo` y `primera-tarea`): para saber que ejercita cada job y asignar MEN-5.
- `.github/scripts/probar-instalador.sh` (lineas de hash y `tc2 --version`): para confirmar que el instalador ejercita el binario con hash.
- `gh run view 49107490333 -R charliebk/TaskCodeTwo --json jobs`: solo lectura, estado de los jobs.
- No se leyo el contenido de `tareas/03-en-revision/TASK-071b/planificacion/` (solo se listo): no hacia falta para la verificacion acotada.
- No se ejecuto ninguna suite: la peticion indica que no hay codigo que ejecutar en esta ronda, y no hubo checkout ni push.
