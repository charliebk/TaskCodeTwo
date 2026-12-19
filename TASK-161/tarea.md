---
formato: 2
id: "TASK-161"
titulo: "Regla 4D: Fecha, lectura y proceso"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-161-regla-4d-fecha-lectura-y-proceso"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2270527
tokens_implementacion: 55609583
tokens_revision: 8088212
creado: "2026-11-26"
actualizado: "2026-11-27"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

ahora y la fecha civil solo en crate::fecha (con instante en distribucion para xtask), lectura::opcional y acotado en inventario, progreso y verificacion, un fallo de current_exe y un shell. (docs/auditoria-4d-2026-11-25.md, ola 11)

## Criterios de aceptacion
- [ ] 4D-51 (Duplicacion IMPORTANTE, crates/tc2/src/alta.rs:714) corregido y comprobado contra el informe: hoy() calcula a mano los segundos desde 1970, que es identidad::ahora (crates/tc2/src/identidad.rs:272-276); hay otra copia en plataforma/app_github.rs:306-311 y otra en línea en plataforma/errores.rs:67-70. Su sitio es crate::fecha
- [ ] 4D-52 (Desviacion MENOR, crates/tc2/src/inventario.rs:660) corregido y comprobado contra el informe: dias_desde_epoca, dias_del_mes y ms_de_iso siguen en inventario aunque fecha.rs:1-3 promete la fecha civil una sola vez. Pendiente anotado en TASK-150
- [ ] 4D-53 (Duplicacion IMPORTANTE, xtask/src/main.rs:431) corregido y comprobado contra el informe: fecha_utc copia el algoritmo de crates/tc2/src/fecha.rs:10-35. El motivo anotado (otro crate) no se sostiene: distribucion es la caja hoja que comparten xtask y tc2
- [ ] 4D-54 (Duplicacion IMPORTANTE, crates/tc2/src/inventario.rs:282) corregido y comprobado contra el informe: leer_fichero (lee, NotFound da None) es la lógica de lectura::opcional (crates/tc2/src/lectura.rs:44-50)
- [ ] 4D-55 (Duplicacion IMPORTANTE, crates/tc2/src/progreso/mod.rs:363) corregido y comprobado contra el informe: Lectura de stdin con tope en línea que trunca en silencio sin usar crate::lectura; copiada en crates/tc2/src/verificacion/ejecutar.rs:137-138. Un stdin no UTF-8 deja la entrada vacía sin aviso
- [ ] 4D-56 (Duplicacion IMPORTANTE, crates/tc2/src/lib.rs:338) corregido y comprobado contra el informe: El fallo de current_exe (NO_SE_LEE_EL_EJECUTABLE, ruta=current_exe, error) está igual en crates/tc2/src/actualizar_cli.rs:151-159
- [ ] 4D-57 (Duplicacion IMPORTANTE, crates/tc2/src/proceso.rs:93) corregido y comprobado contra el informe: TASK-150 metió otra copia de la orden de shell según el sistema (cmd /c o sh -c), ya unificada en shell de crates/tc2/src/actualizar_cli.rs:770-782; otra en verificacion/ejecutar.rs:326
- [ ] 4D-58 (Desviacion MENOR, crates/tc2/src/seleccion/orden.rs:420) corregido y comprobado contra el informe: El doc (orden.rs:9-11) promete tratar las rutas igual por fichero y por stdin, pero --rutas - se decodifica estricto (:423) y --rutas fichero lossy (:425). Anterior a TASK-150

## Resultado

Que se hizo, por ID, en el orden del plan (rutas relativas a `crates/`):

- **4D-53 — `dd6bb6b`.** Nuevo `distribucion/src/fecha.rs` con `instante` y
  `fecha_de_dias` movidas tal cual desde `tc2/src/fecha.rs`, con sus tests
  (`fechas_civiles`, `instante_en_utc`). `tc2::fecha` las reexporta
  (`pub use instante`, `pub(crate) use fecha_de_dias`). Se borra
  `xtask::fecha_utc` y sus dos asserts; el informe de `xtask` usa
  `distribucion::fecha::instante`. Se quita el comentario de que xtask tenia
  su copia.
- **4D-51 — `4d44512`.** `distribucion::fecha::ahora()` (0 si el reloj esta
  antes de 1970), reexportada en `tc2::fecha`; doc de `distribucion/src/lib.rs`
  corregido (el reloj es lo unico que lee de fuera). Se borran
  `identidad::ahora`, `ahora` de `plataforma/app_github.rs`, el calculo en
  linea de `plataforma/errores.rs`, `xtask::segundos_unix` y las copias de los
  tests (`tests/identidades.rs`, `tests/plataforma.rs`,
  `tests/arnes_e2e/mod.rs`). `alta::hoy` pasa a `fecha::hoy()` (llamadas de
  `alta.rs` e `importar/mod.rs`). Todas las llamadas a `identidad::ahora` (14
  ficheros de `src` y 8 de `tests`, tambien `main.rs`) pasan a `fecha::ahora`.
  Test nuevo: `ahora_es_reciente`.
- **4D-52 — `8cc15a7`.** `dias_desde_epoca` y `dias_del_mes` pasan de
  `inventario.rs` a `distribucion::fecha` (`pub`); `ms_de_iso` pasa a
  `tc2::fecha` con sus asserts (test `ms_de_iso_rechaza_lo_que_no_es_fecha`,
  sacado de `la_fecha_se_compara_por_valor`). Llamadas cambiadas:
  `estimacion/real.rs`, `plataforma/app_github.rs`, `tarea/cuerpo.rs` e
  `inventario.rs`. Test nuevo:
  `dias_desde_epoca_es_la_inversa_de_fecha_de_dias`.
- **MEN-4 de TASK-153 (arrastre) — `4b750f6`.** `es_sha` se mueve tal cual
  a `distribucion::es_sha` con su test; `git/mod.rs` hace
  `pub(crate) use distribucion::es_sha;`. En `xtask` se borran `es_sha` de
  `workflows.rs` (40 y `is_ascii_hexdigit`) y el cierre `hex` de
  `commit_actual`, que usa `dist::es_sha`. `uses_a_nivel_de_job_exige_sha`
  comprueba ademas que un pin en mayusculas se rechaza.
- **4D-54 — `d008f24`.** `lectura::si_existe(ruta) -> io::Result<Option<Vec<u8>>>`;
  `opcional` pasa a construirse sobre ella. Se borra
  `inventario::leer_fichero` y sus dos usos llaman a `lectura::si_existe`.
  Test nuevo: `si_existe_distingue_ausente_de_ilegible`.
- **4D-55 — `f0ec323`.** `lectura::texto_acotado_lossy(r, tope)` (y
  `texto_con_tope_lossy` sobre ella), la constante privada `TOPE_STDIN`
  (1 MiB) y `lectura::stdin_de_claude_code()` (vacio si falla o pasa del
  tope, D3). Se borran `progreso::LIMITE_STDIN` (API publica, sin usos fuera)
  y la de `verificacion/ejecutar.rs`; los dos sitios llaman a
  `stdin_de_claude_code` (el hook mantiene su `is_terminal` antes).
  Tests nuevos: `texto_acotado_lossy_reemplaza_y_respeta_el_tope` y, en
  `tests/progreso.rs`, `stdin_no_utf8_sigue_leyendo_la_carpeta_del_json`
  (`estado_stdin` pasa a aceptar `impl AsRef<[u8]>`).
- **4D-58 — `dfe0b39`.** `seleccion::orden::Entorno.stdin` pasa a
  `&dyn Fn() -> io::Result<Option<String>>`; `lib.rs` le pasa
  `lectura::texto_acotado_lossy(std::io::stdin(), TOPE_RUTAS)`. Sale
  `texto_o_informe(comando, p, leido)`, que usan `--rutas -` y
  `leer_con_tope`: desaparecen el `String::from_utf8` estricto y el «mas de N
  bytes» duplicado. Test nuevo en `tests/revisoras.rs`:
  `rutas_no_utf8_igual_por_stdin_que_por_fichero`.
- **4D-56 — `7b2b5aa`.** `version::ejecutable(op) -> Result<PathBuf, Informe>`
  y la privada `version::ilegible(op, ruta, e)`, que usa tambien
  `version::datos` (tercera copia). Las llamadas de `lib.rs` (`orden_version`)
  y `actualizar_cli.rs` pasan a `version::ejecutable`. Test nuevo:
  `ilegible_sin_ruta_en_la_linea`.
- **4D-57 — `10a8b48`.** `orden_de_shell` pasa de `verificacion/ejecutar.rs`
  a `proceso.rs` (`pub(crate)`); nuevo `#[cfg(test)] proceso::prueba::shell(windows, unix)`
  sobre ella. Lo usan el test de `proceso.rs` y los de `actualizar_cli.rs`,
  cuyo `shell` se borra. Sin test nuevo (siguen valiendo los de `proceso`,
  `ejecutar_con_limite` y `tests/verificar.rs`).
- **Estilo — `3e943bf`.** `cargo fmt` de lo anterior y tres
  `needless_borrows_for_generic_args` de clippy en `tests/progreso.rs` (por el
  `impl AsRef<[u8]>` de 4D-55).

Comprobacion con `git grep` al terminar (src, tests y xtask): una sola lectura
del reloj (`duration_since(UNIX_EPOCH)` solo en `distribucion/src/fecha.rs`;
quedan las de mtime de `confianza/cierre.rs` y `progreso/mod.rs`, otro
concepto segun el plan); el algoritmo civil (`719_468`) solo en
`distribucion::fecha`; ningun `es_sha` ni `is_ascii_hexdigit` en xtask; ningun
`leer_fichero` de «NotFound da None»; la unica lectura de stdin con tope es
`lectura`; `NO_SE_LEE_EL_EJECUTABLE` solo en `version::ilegible`; `cmd`/`sh`
solo en `proceso::orden_de_shell` (queda `desinstalar/puertos.rs:248`, solo
Windows, excluido por el plan).

**Pendiente D4 (no se hace, decision de la persona):** `git/rama.rs:255-259`
e `init/aplicar.rs:92-96` leen texto estricto con otra semantica (mismo
patron, fuera de las filas del informe).

**Divergencias con el plan:**

- 4D-53: el mutante del plan (`div_euclid` por `/`) era equivalente con los
  asserts movidos (todos con la era >= 0). Se anade a `fechas_civiles` el
  caso `fecha_de_dias(-719_469) == "0000-02-29"`, que lo pone en rojo.
- 4D-51: `tc2::identidad::ahora` desaparece de la API publica (riesgo
  aceptado del plan); la llaman ahora `tc2::fecha::ahora`.
- MEN-4: en vez de un test de xtask nuevo, el pin en mayusculas se anade al
  test existente `uses_a_nivel_de_job_exige_sha` (mismo cierre `llamador`, sin
  duplicarlo).
- 4D-57: el `shell` de los tests de `actualizar_cli` ponia `TC2_PRUEBA=1`;
  ninguna parte del codigo lee esa variable (`git grep`: 0), asi que
  `prueba::shell` no la pone. En Windows los tests pasan a `cmd /d /s /c "..."`
  (riesgo aceptado del plan).
- 4D-55: la comprobacion `is_terminal` del hook se queda en
  `verificacion/ejecutar.rs`; `stdin_de_claude_code` no la hace, para no
  cambiar la status line.
- Commit extra de estilo (`3e943bf`): fmt y clippy salieron al final y se
  juntaron en uno, en vez de repartirlos por ID.

- **Un solo `leer_fichero` para `import` y `plan` — `ffbb896`** (pedido por
  la coordinacion antes de la revision: lo habia anotado como observado fuera
  del plan). Nuevo `lectura::fichero_o_uso(op, ruta, tope, textos, grande)`
  sobre `lectura::fichero`, con `lectura::TextosDeFichero` (los `NO_SE_LEE`,
  `NO_UTF8` y `VACIO` del catalogo de cada orden). La diferencia real de
  salida entra como parametro: pasar del tope es `motivo=fichero-grande
  limite=N` en `import` (`fichero::grande`) y `motivo=grande` con el tope y la
  ruta en el diagnostico en `plan` (nueva `plan::grande`). Se borran
  `importar::leer_fichero` y `plan::leer_fichero`; las tres llamadas (y sus
  tests) llaman a `fichero_o_uso` con su `const TEXTOS`. Ninguna linea de
  salida cambia: verdes `importar` (9), `plan` (7) y `aprobar` (10) de
  integracion, y los unitarios de `plan`, `importar` y `lectura`.
  `fichero_vacio_no_utf8_grande_y_ruta_saneada` (`plan`) comprueba ademas que
  el diagnostico nombra el fichero y que solo el de grande lleva el tope:
  sin eso, el texto de `plan::grande` no tenia test.

**Observado fuera del plan (no se toca):** `descarga.rs:377` repite el
`take(limite + 1)` de `lectura::acotado` sobre la respuesta HTTP; la
coordinacion decide dejarlo (streaming a un escritor con clasificacion de
error, otro concepto, ya decidido en TASK-150).

**Suite:** `cargo fmt --all` sin cambios pendientes, `cargo clippy --workspace
--all-targets -- -D warnings` limpio y `cargo test --workspace --no-fail-fast`
sobre `3e943bf` (target propio en `%LOCALAPPDATA%\pruebas-claude`): 51
binarios de test, 916 pasan, 0 fallan, 13 ignorados; codigo de salida 0, sin
relanzar nada. Otra vez sobre `ffbb896` (fmt sin cambios, clippy limpio): 51
binarios, 916 pasan, 0 fallan, 13 ignorados, salida 0, sin relanzar nada (el
recuento no cambia: la union no anade tests, solo asserts en uno que ya
existia).

## Autorrevision

- 4D — 3e943bf: helper buscado, usos buscados, criterios citados, 10 tests mutados
  - M1 (4D-53): `div_euclid` por `/` en `fecha_de_dias`. ROJO:
    `fechas_civiles` (con el caso nuevo de la era negativa). Restaurado.
  - M2 (4D-51): `ahora` devuelve 0. ROJO: `ahora_es_reciente`. Restaurado.
  - M3 (4D-52): `mes <= 2` por `mes < 2` en `dias_desde_epoca`. ROJO:
    `dias_desde_epoca_es_la_inversa_de_fecha_de_dias` y
    `ms_de_iso_rechaza_lo_que_no_es_fecha`. Restaurado.
  - M4 (MEN-4): `es_sha` vuelve a `is_ascii_hexdigit`. ROJO:
    `es_sha_admite_40_y_64_en_minusculas` y `uses_a_nivel_de_job_exige_sha`.
    Restaurado.
  - M5 (4D-54): `si_existe` con `Err(_) => Ok(None)`. ROJO:
    `si_existe_distingue_ausente_de_ilegible`. Restaurado.
  - M6 (4D-55): `texto_acotado_lossy` vuelve a `read_to_string`. ROJO:
    `texto_acotado_lossy_reemplaza_y_respeta_el_tope`. Restaurado.
  - M7 (4D-55): `stdin_de_claude_code` vuelve a `read_to_string`. ROJO:
    `stdin_no_utf8_sigue_leyendo_la_carpeta_del_json`. Restaurado.
  - M8 (4D-58): `String::from_utf8` estricto en el stdin de `--rutas -`
    (`lib.rs`). ROJO: `rutas_no_utf8_igual_por_stdin_que_por_fichero`
    (codigo 1 contra 0). Restaurado.
  - M9 (4D-56): `ilegible` con `ruta_en_linea` a `true`. ROJO:
    `ilegible_sin_ruta_en_la_linea`. Restaurado.
  - M10 (4D-57): `prueba::shell` siempre con `sh` (y el texto de unix). ROJO:
    `al_plazo_mata_el_arbol_entero` (en Windows). Restaurado.
  - Antes de cada funcion nueva se busco con `git grep` si ya existia (de ahi
    reexportar `fecha`, mover `es_sha` sin cambios y construir `opcional`,
    `texto_con_tope_lossy` y `leer_con_tope` encima de lo nuevo). Ningun
    envoltorio de una sola llamada: `ejecutable` e `ilegible` tienen tres y dos
    usos con el op; `stdin_de_claude_code`, dos.
- 4D — ffbb896: usos buscados, 3 tests mutados
  - Usos buscados con `git grep` (`fn leer_fichero`, `lectura::fichero(`,
    `Motivo::` en `crates/tc2`): solo quedaban los de `importar` y `plan`;
    ahora `lectura::fichero` solo lo llama `fichero_o_uso`.
  - M11: `fichero_o_uso` ignora `grande` y da `motivo=grande` generico. ROJO:
    `c7_limites_y_sin_red` (`tests/importar.rs`: `import uso motivo=grande`
    contra `motivo=fichero-grande limite=1048576`). Restaurado.
  - M12: `plan::grande` sin el tope (`max` vacio). ROJO:
    `fichero_vacio_no_utf8_grande_y_ruta_saneada` (con la comprobacion nueva
    del diagnostico). Restaurado.
  - M13: `fichero_o_uso` con la ruta vacia en el diagnostico. ROJO:
    `ruta_que_no_se_lee_saneada` (`importar`) y
    `fichero_vacio_no_utf8_grande_y_ruta_saneada` (`plan`). Restaurado.
- rust-wasm-reviewer — df5d96f
- 4D menores — d67df4c: usos buscados (predicado hex en distribucion, segundos/86_400 en fecha), 2 tests mutados (signo fijo en ms_de_iso y hex con mayusculas: los dos en rojo)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T08:21:01Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T08:30:33Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T08:30:35Z | start | automatico | persona | 0.19.0 |
| 2026-11-27T10:43:24Z | review | automatico | persona | 0.19.0 |
| 2026-11-27T12:25:34Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T08:30:33Z | diseno | agente:a7aa329dd6e5b4b25 | 68 | 106478 | 2128347 | 35634 | 76 | 2270527 | - | - |
| 2026-11-27T10:43:24Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 40 | 16314 | 14950044 | 6403 | 0 | 14972801 | - | - |
| 2026-11-27T10:43:24Z | implementacion | agente:a564ce42766843ddc | 392 | 306882 | 40220494 | 109014 | 44 | 40636782 | - | - |
| 2026-11-27T11:58:42Z | revision | agente:a832c77bfb23d101e | 102 | 768778 | 7293243 | 26089 | 6 | 8088212 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-11-27T12:00:34Z: ronda 1; commit revisado e99731ce07390282cdf92bbec98a4ac4aa7a5537; commit verificado d67df4c5759a1b0f415944dc75c681bd39e19e6c; ficheros: crates/distribucion/src/lib.rs, crates/tc2/src/fecha.rs; corregidos: MEN-1, MEN-2, MEN-3; pendientes: MEN-4

## Duracion

- Estimada: 85 min
- Real (de la rama abierta al cierre con merge, sin pausas): 235 min
- Paso de la hora: 235 min reales frente a 85 estimados
- Cierre (finish): 1498 s, de 2026-11-27T12:00:36Z a 2026-11-27T12:25:34Z
