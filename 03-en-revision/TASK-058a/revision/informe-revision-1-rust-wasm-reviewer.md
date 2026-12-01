# Informe de revision — TASK-058a (ronda 1)

- Commit revisado: 688672ae0a33fa53f61465a6dd0740b3729a9d83
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:133 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:148 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/metricas/fuente.rs:143 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — `--hasta` sin ningun test: el filtro puede borrarse o desplazarse un dia y todo sigue verde

`--hasta AAAA-MM-DD` es el mecanismo del criterio 1 (acotar el grupo 0.16 que crecio tras el 13-11) y su
unico test cubre el parseo del argumento (`opciones_y_uso`), no el filtro de `orden()`. Mutacion en el clon:

- `d <= h.as_str()` cambiado a `d < h.as_str()` (excluye el propio dia): `cargo test -p tc2 --lib -- metricas sin_pausas` y
  `cargo test -p tc2 --test metricas` en verde (SOBREVIVE).
- La linea `filas.retain(...)` entera sustituida por `let _ = h;` (el flag no filtra nada): tambien en verde.

El test de binario `orden_metricas_uso_y_json` nunca pasa `--hasta`. Hace falta un caso con una tarea cuyo ultimo
`finish` cae el mismo dia que `--hasta` (entra), otra al dia siguiente (no entra) y una sin `finish` fechado (no entra).

### IMP-2 — la identidad del proyecto es el nombre de la carpeta: con dos repos del mismo nombre, o desde una subcarpeta, las cifras se mezclan o se rotulan mal

`proyecto_de(dir)` (mod.rs:79) toma `file_name` de la carpeta que se le pasa, y `orden()` agrupa por ese nombre
(`filas.iter().filter(|f| &f.proyecto == p)`, mod.rs:148). Dos consecuencias reproducidas con el binario del clon
(160 tareas, 123 terminadas, `--por-version`):

- Mismo nombre de carpeta (el mismo repo dos veces, o `a/app` y `b/app`): `proyectos=repo,repo tareas=320 terminadas=246`, y
  cada grupo sale **dos veces con n doblado** (`0.16.1 | 148 | ... (n=148)` en vez de `74`) porque cada nombre repetido
  recoge las filas de los dos. La mediana y las medias no cambian por casualidad (mismos datos duplicados), pero con
  dos repos distintos de igual nombre se mezclan sus tareas en un unico grupo y la mediana es de la union, sin aviso.
- Desde una subcarpeta del repo (`cd crates; tc2 metricas`): se lee bien el commit de `develop` del repo principal
  (`localizar_principal`), pero la etiqueta es `proyectos=crates`. Lo mismo desde un `git worktree` de tarea: el
  proyecto sale con el nombre del worktree, no el del repo, y la columna `proyecto` de las tablas deja de ser comparable
  entre ejecuciones. Es la carpeta actual (`carpeta_actual` = `current_dir`), no la raiz.

Arreglo: agrupar por posicion/ruta canonica del repo (rechazar o deduplicar `--repo` repetido) y sacar el nombre de
`localizar_principal(dir)` en vez de `dir`.

### MEN-1 — tres comportamientos sin test que lo ate: `ilegibles`, informes en subcarpeta y redondeo de la media de tokens

Mutaciones que sobreviven en el clon: `ilegibles += 1` -> `+= 0` (fuente.rs:143); `.filter(|n| !n.contains('/'))` -> sin
filtro (un `revision/rondas/informe-revision-9.md` contaria como ronda); `redondeo(media, 0)` -> `1` decimal en la media de
tokens (agregado.rs, `cifra`: el corpus del fixture solo tiene medias enteras). Ningun efecto en las cifras reales de la
evidencia (que las reproduce), pero la paridad con `mediaTokens` de taskctl de la media redondeada a la unidad no esta
fijada por ningun caso con parte decimal. Un caso en el fixture o un test unitario de `cifra` con `[1, 2]` (media 1,5 ->
2) lo cierra. Sin efecto en el veredicto por si solo.

## Regla 4D

- Duplicacion: cumple. `uso` repite el patron de las demas ordenes (un `Informe::nuevo(..).con("motivo")` de una linea); es la forma del proyecto, no una copia con diferencias. `sin_pausas` vive junto a `ventanas_pausa` y reutiliza `mediana`, `Estado`, `estado::tareas` y `Cuerpo::transiciones()`; no hay una segunda regla de pausas.
- Desviacion: cumple. Solo se anade `texto_fecha` a `FilaTransicion` (campo nuevo, el resto de consumidores no cambia) y la API publica pedida en el plan; sin cambios de firma `#[wasm_bindgen]` (el crate no los tiene en este diff).
- Diluvio: cumple. Tres modulos puros pequenos y una fuente; sin traits ni structs de mas (`Fuente016` es el adaptador minimo a `Estado`).
- Disfraz: cumple. Ningun test descarta el resultado ni hay `Ok(())` provisional; la paridad se compara con cifras generadas por `taskctl`. Los tests ejercen el binario real.

## Lecturas fuera del contexto permitido

- crates/tc2/src/estimacion/estimar.rs (`mediana`): comprobar orden total (`total_cmp`) y el par con n pares; limpio.
- crates/tc2/src/fecha.rs (`segundos_de`, `ms_de_iso`): confirmar que una fecha de 10 caracteres con dia o mes fuera de rango se rechaza (`--hasta 2026-02-31` da `uso hasta-invalida`).
- crates/tc2/src/estado/lectura.rs y tareas.rs: la lectura en bloque (`leer_varios`, `tareas`) y que una ruta ilegible se cuenta y no se salta; sin tope de tamano propio de blob en esta ruta (lectura de `tarea.md` de un commit del propio repo del usuario, sin riesgo de memoria no acotada que se pueda demostrar).
- crates/tc2/src/tablero.rs (`carpeta_actual`): confirma que es `current_dir`, base de IMP-2.
- crates/tc2/tests/fixtures/metricas/ no se abrio; la paridad se tomo del test `crates/tc2/tests/metricas.rs`, que si estaba en el contexto.

## Alcance

Ficheros del diff que casan con los patrones: `crates/tc2/src/estimacion/real.rs`, `i18n/catalogo/metricas.rs`,
`i18n/catalogo/mod.rs`, `lib.rs`, `metricas/{agregado,fila,fuente,mod}.rs`, `tarea/cuerpo.rs`, `crates/tc2/tests/metricas.rs`.
Limite JS-WASM: sin cambios de firma exportada ni tipos que crucen el limite (no hay `#[wasm_bindgen]` en el diff).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-058a-r1-rust` con `CARGO_TARGET_DIR` propio; rama
  `feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal` (HEAD f82fa0e7, incluye 688672ae). No se toco el repo original.
- `cargo test -p tc2 --lib -- metricas estimacion tarea::cuerpo`: 39 pasan, 0 fallan, 1 ignorado.
- `cargo test -p tc2 --test metricas`: 3 pasan.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos. `cargo fmt --check`: limpio.
- Binario del clon sobre el propio repo (sin rama de estado, cae a `HEAD`): `metricas ok proyectos=repo tareas=160 terminadas=123 ilegibles=0`,
  con tabla por version; repo sin git -> `rechazada motivo=no-es-repo` (3); `--hasta 2026-02-31` -> `uso` (2).
- Mutacion (15, en el clon, restaurado despues): matan los tests -> primer `finish` en vez del ultimo; pausas sin union; pausa
  sin recortar al tramo; `mapear` sin quedarse con la primera carpeta; no filtrar a terminadas; contar la ronda 0; la fila de solo
  dia sin anular duraciones; curso desde `plan`. Sobreviven -> `fin <= ini` en `sin_pausas` (devolveria `Some(0)` por `None`; el
  caso `fin == ini` no esta cubierto, sin efecto real porque `plan` y `finish` no coinciden al segundo), `--hasta` estricto y
  sin filtro (IMP-1), informes en subcarpeta, `ilegibles`, desempate de `dia_cierre` por fichero (equivalente en la practica),
  redondeo de la media de tokens (MEN-1).
- Medidas de numerica: `mediana` ordena con `total_cmp`; `sin_pausas` trabaja en `i64` de segundos y divide a `f64` al final
  (sin acumulacion en coma flotante); las unicas conversiones `as f64` son de contadores y sumas de tokens muy por debajo de
  2^53; `redondeo` es `round` sobre positivos (igual que `Math.round`).

## Revisado sin hallazgos

- `sin_pausas`: union de ventanas solapadas, recorte al tramo, `fin < ini` -> `None`; resultado independiente del orden de entrada.
- `fila`/`duraciones`: primer `plan`/`start`/`review`, ultimo `finish`, version del ultimo `finish` del fichero, dia de cierre del ultimo en el tiempo, filas de solo dia sin duraciones, fechas invalidas ignoradas sin `panic` (`get(..10)` seguro con UTF-8).
- `ronda_de_informe`: sufijo de revisor en `[a-z0-9-]`, N que desborda `u32` -> `None` sin `panic`.
- `por_version`: orden semver (0.9 antes que 0.10, prerelease antes), grupo sin version al final, `None` sin dato (no 0), mediana y rondas medias con dos decimales.
- `Fuente016`: mapeo de rutas, `05-archivadas` fuera, `leer_varios` sin leer rutas ajenas; errores de git propagados con `Informe` (no hay `unwrap`/`expect`/indexado sobre entrada externa en el codigo de produccion).
- Salida: `--json` en una linea, tablas con `—` sin dato, formato de millones y coma decimal.
