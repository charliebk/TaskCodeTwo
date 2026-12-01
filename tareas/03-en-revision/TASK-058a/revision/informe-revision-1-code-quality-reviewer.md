# Informe de revision — TASK-058a (ronda 1)

- Commit revisado: 688672ae0a33fa53f61465a6dd0740b3729a9d83
- Revisor: code-quality-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:133 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/metricas/agregado.rs:81 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/metricas/mod.rs:79 | implementacion |

Veredicto propuesto: aprobada-con-correcciones. Las cifras son correctas (ver
«Lo comprobado»); los dos IMPORTANTES son huecos de red de regresion, no cifras
equivocadas.

### IMP-1 — `--hasta` y `dia_cierre` no tienen ningun test que se ponga rojo

El filtro `filas.retain(|f| ... d <= h)` (`mod.rs:133`) es lo que acota el grupo
0.16 al 13-11 y por tanto lo que hace reproducible el criterio 1, y `dia_cierre`
(`fila.rs:144`, el ultimo `finish` en el tiempo) es lo que filtra. Los tests solo
prueban el parseo de `--hasta` (`opciones_y_uso`); ninguno ejecuta el filtro.

Reproduccion, por mutacion en el clon, con `cargo test -p tc2 --lib -- metricas`
y `cargo test -p tc2 --test metricas`, todo en verde en los tres casos:

- M5: quitar el `retain` (`let _ = h;`): verde.
- M5b: `d <= h` por `d < h` (un `finish` del propio dia de `--hasta` deja de entrar): verde.
- M7: `dia_cierre` por el ultimo `finish` del fichero y no del tiempo
  (`Some(y) if y.1.0 > x.1.0 => Some(y)` por `Some(_) => Some(x)`): verde.

Falta un test (en `tests/metricas.rs` sobre `repo_016`, o a nivel de `fila`) con dos
tareas, una cerrada el dia `--hasta` y otra el siguiente, y un `finish` fuera de
orden en el fichero. La evidencia manual de `evidencia-efecto.md` si usa `--hasta`
y reproduce las 6 filas, pero no protege el codigo.

### IMP-2 — La mediana plan→finish no esta discriminada por ningun test

`mediana_total_min: mediana(&totales)` (`agregado.rs:81`) es la cifra central del
criterio 1 y no la comprueba nadie contra otra referencia: el fixture de paridad
compara diseno, curso, revision, rondas y tokens con `taskctl`, pero `total_min`
solo contra `a + b + c` de la propia fila, y `taskctl` no da mediana. Los datos de
los tests no distinguen mediana de media: el grupo `0.10.0` del test unitario tiene
dos valores (10 y 20) y el de `orden_metricas_uso_y_json` uno solo.

Reproduccion, M9: `mediana(&totales)` por la media aritmetica de `totales`; los 31
tests de la lib y los 3 de integracion siguen en verde. Un grupo de 3 valores
asimetricos (p. ej. 10, 20, 90: mediana 20, media 40) lo pondria rojo.

### MEN-1 — Dos `--repo` con la misma carpeta se mezclan y duplican

`proyecto_de` (`mod.rs:79`) devuelve la carpeta del repo y `por_version` se calcula
con `f.proyecto == p`. Con el mismo repo dos veces:
`tc2 metricas --por-version --hasta 2026-11-13 --repo <OpenDockTrading> --repo <OpenDockTrading>`
da `proyectos=OpenDockTrading,OpenDockTrading tareas=78` (39 con uno solo) y cada
grupo con n doblado (0.14.0: 52 en vez de 26). Lo mismo con dos clones distintos de
carpeta homonima: sus tareas se agrupan como un solo proyecto, sin aviso. Basta con
rechazar o desambiguar el nombre repetido.

## Lo comprobado (sin hallazgo)

- Suite: `cargo test -p tc2 --lib -- metricas estimacion` 31 ok, 0 fallos, 1 ignorado;
  `cargo test -p tc2 --test metricas` 3 ok, en el clon con `CARGO_TARGET_DIR` propio.
- Evidencia reproducida en solo lectura (`git status` limpio en ToolsaWeb y
  OpenDockTrading antes y despues): `tc2 metricas --por-version --hasta 2026-11-13 --repo
  ToolsaWeb --repo OpenDockTrading` da las 6 filas de `evidencia-efecto.md` (incluidas
  133 y 72 min, 3 tareas en OpenDockTrading 0.16, 82 min, 17,0 M y 10,2 M).
- Contraste con la referencia real (`taskctl` 0.20.0, `metricas --json --por-version` y la
  misma orden sin `--hasta`, sobre los 2 repos): los 12 grupos (7 de ToolsaWeb, 5 de
  OpenDockTrading) coinciden en orden, n, rondas medias y medias de tokens de diseno,
  implementacion y revision. No se compara la mediana (`taskctl` no la da).
- Contra `metricas.ts` y `versiones-metricas.ts`: version del ultimo `finish` en orden de
  fichero y solo si es semver; plan→finish desde el primer `plan` al ultimo `finish` en
  el tiempo y sin tope; pausas como union de rachas hasta la fila siguiente (equivale a
  `intervalosDePausa`); rondas como el mayor N (`informe-revision-N[-revisor].md`, sin
  informes = `None`, `0` = `None`); tokens `None` frente a `Some(0)` (el 0 cuenta con
  dato, como `v !== null`); orden semver con la prerelease antes de su release; grupo sin
  version al final y solo si tiene tareas; mediana y redondeos iguales (Math.round frente
  a `round` en positivos).
- Mutaciones que si se ponen rojas: M1 (primer `finish` para la version), M2
  (`sin_pausas` sin restar pausas), M3 (tokens `null` como 0), M4 (orden por texto), M6
  (sin grupo sin version), M8 (rondas de las sin informes como 0), M10 (ultimo `plan` en
  vez del primero, solo en integracion).
- Diferencia conocida y aceptada en el plan: una tarea con alguna fila de solo dia no da
  ninguna duracion (taskctl da dias en las marcas de dia y minutos en el resto). En los
  repos reales afecta a 2 de 127 en ToolsaWeb «sin version».

## Regla 4D

- Duplicacion: cumple. Los candidatos son nombres genericos (`uso`, `fila`, `leer`,
  `abrir`...) sin una incoherencia nombrable: `uso` replica el patron de las demas
  ordenes con su propio texto de uso, y `ventanas_pausa`, `mediana`, `comparar` y
  `Cuerpo::transiciones` se reutilizan, no se reescriben. `Fila`/`fila` y
  `Opciones`/`opciones` son tipo y constructor.
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: IMP-2 (el test de por_version aparenta cubrir la mediana y no la discrimina).

## Lecturas fuera del contexto permitido

- `metricas.ts`, `versiones-metricas.ts`, `transiciones.ts`, `version.ts`, `estadistica.ts` y
  `fs/rondas.ts` del plugin 0.20.0: la referencia TS que pide el encargo para contrastar
  las cifras.
- `crates/tc2/src/metricas/{fila,agregado,fuente,mod}.rs`, `crates/tc2/tests/metricas.rs`,
  `estimacion/real.rs`, `estimacion/estimar.rs`, `tarea/cuerpo.rs`, `actualizar_cli.rs` y
  `distribucion/src/lib.rs`: el codigo cuya correccion se revisa y los helpers que
  reutiliza (el dominio asignado solo lista los dos ficheros del fixture).
- `tareas/03-en-revision/TASK-058a/evidencia-efecto.md`: la evidencia a reproducir.
- Datos de `ToolsaWeb` y `OpenDockTrading` y salida de `taskctl metricas`: solo lectura,
  para reproducir la evidencia y contrastar con la referencia real.
