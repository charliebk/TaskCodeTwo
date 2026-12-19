---
formato: 2
id: "TASK-114"
titulo: "F2-12b Lanzador del plugin que fija la version del CLI"
tipo: "feature"
sprint: 0
etiquetas: ["distribucion", "plugin"]
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-114-f2-12b-lanzador-del-plugin-que-fija-la-v"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 794849
tokens_implementacion: 96986203
tokens_revision: 21415048
creado: "2026-11-16"
actualizado: "2026-11-29"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Lanzador del plugin (tc2, tc2.cmd, tc2.ps1) que lee cli.lock, comprueba la version con tc2 version --json y tc2 compatible, y descarga o avisa con el comando que lo arregla. Sale del plan de TASK-027 (F2-12), que entrega version --json, compatible y cargo xtask cli-lock.

## Criterios de aceptacion
- [x] El lanzador arranca el tc2 de la version de cli.lock en Windows, macOS y Linux (test por sistema) — CI `release` 46246375508: `lanzador-ensayo (win-x64)` 141295709764 (tc2.cmd, tc2.ps1 y sh de Git), `lanzador-ensayo (darwin-arm64)` 141295709749 y `lanzador-ensayo (linux-x64)` 141295709752 (sh), los tres en verde
- [x] Con un tc2 de protocolo incompatible el lanzador avisa con el comando que lo arregla y sale distinto de 0 (test) — caso 4 de `probar-lanzador.sh` en esos tres jobs (sale 3 con `arreglo=tc2%20actualizar%20--cli`) y `version::tests::el_arreglo_depende_de_la_direccion_y_del_modo`

## Resultado

Piezas, en el orden de construccion del plan:

- **D1 - `2bc6bd5`.** `crates/tc2/src/version.rs`: `compatible(args, modo)` y
  `fuera_de_rango`: si este `tc2` es mas nuevo que el rango, o es el de la
  cache del plugin, `arreglo=actualizar-el-plugin`; si es mas viejo, el del
  instalador (`tc2 actualizar --cli`) o `actualizar-con-el-gestor` con
  `gestor=`. Mensajes nuevos `PROTOCOLO_INCOMPATIBLE_PLUGIN` y `_GESTOR`;
  `lib.rs` pasa `Entorno::del_proceso().modo()`.
- **Instaladores - `57d68a6`, `7ce8d19`.** `sha256_de` (install.sh) y
  `Get-Sha256` (install.ps1) fallan si la herramienta falla o no da 64 hex
  (y quitan la `\` que GNU antepone con rutas con `\`); `base_admitida` y
  `Assert-BaseUrl` sacan la regla de `TC2_BASE_URL` a una funcion. Las cuatro
  se copian tal cual en los lanzadores. `.gitattributes`: `*.ps1` y
  `plugin/bin/*` LF, `plugin/bin/*.cmd` CRLF.
- **Lanzador sh - `3e66107`.** `plugin/bin/tc2` (+x): camino caliente sin
  procesos (`leer_lock`, `version_valida`, exec de
  `${XDG_CACHE_HOME:-~/.cache}/taskcodetwo/cli/<v>/tc2`). Frio:
  `detectar_alias`, fichero `tc2-<v>-<alias>` y sha256 de 64 hex exigidos,
  base `https` (o `TC2_BASE_URL` con `base_admitida`, que solo cambia la
  URL), `instalar_en_cache` (temporal `.tc2-<v>-<pid>.descarga`, sha256,
  `mv`; si el `mv` falla y el destino ya casa, vale). Status line sin
  descarga (D2). Sin red, `usar_aparte`: primer `tc2` del PATH fuera de su
  carpeta, con `TC2_LANZADOR_APARTE` contra bucles, `compatible --protocolo`
  a stderr y su codigo; sin ninguno, 4 con la URL y la ruta. En el sh de Git:
  caliente con `%LOCALAPPDATA%\...\tc2.exe`, frio a `tc2.ps1`.
- **Windows - `14efe17`.** `tc2.cmd` (CRLF, sin bloques, todo entre comillas,
  `exit /b %ERRORLEVEL%`): solo caliente; una version con caracteres fuera de
  `[0-9A-Za-z.-]` o con `..` delega en `tc2.ps1`. `tc2.ps1`: el mismo flujo
  que sh (`Read-CliLock`, `Test-VersionValida`, `Use-Aparte`); el binario se
  ejecuta en el nivel superior (`& $exe @args`; `exit $LASTEXITCODE`).
- **Tests de xtask - `237a879`.** `xtask/src/lanzadores.rs`, 9 tests (ver
  Autorrevision). `bash()` de `workflows.rs` pasa el script por la variable
  `XTASK_SCRIPT` (`eval`): en Windows `bash -c <arg>` perdia la `\` de
  `${suma#\\}`.
- **CI - `9c754ca`.** `.github/scripts/probar-lanzador.sh` (reusa
  `release-ensayo.sh`) y en `release.yml` los jobs `cli-lock-ensayo`
  (`cargo xtask cli-lock` sobre los 6 builds) y `lanzador-ensayo` (Windows,
  macOS, Linux); `publicar` espera a `lanzador-ensayo`; `plugin/**` y el
  script en `on.push.paths`.
- **Fuera del plan, para que la CI `ci` de Linux y macOS llegara a los tests
  (fallaba en develop desde TASK-167/168):** `164c25d` y `0819840` sacan de
  `mod tests` los `#[path]` de `toolsaweb.rs` (grafo.rs) y `http_mock.rs`
  (plataforma/github.rs): la ruta pasaba por carpetas que no existen y
  `cargo fmt --check` fallaba en Linux/macOS. `1b0401c`: `init.rs` usa
  `hook_que_deniega` (el hook sin +x no corria en Linux) y
  `inventario::nombre_no_utf8_es_incidencia` se ignora en macOS con motivo
  (APFS no crea nombres no UTF-8). `1ff571e` + `3a3c235`:
  `soporte::git_en_fija_locale_y_prompt` con un `echo` por variable
  (`printenv A B C` de macOS solo admite uno); `1ff571e` lo dejo en rojo y
  `3a3c235` lo corrige.

**Decisiones (plan aprobado):** D1 = A (arreglo en `version.rs`; el lanzador
lo propaga); D2 = A (la status line no descarga: `estado --stdin` exacto, el
de `distribucion::STATUS_LINE`; sale con 3 y el arreglo «lo baja el primer
hook, o ejecuta `<lanzador> version`», salvo que haya un `tc2` aparte
compatible); D3 = A (el lanzador no invoca `version --json`: el anti-bucle es
estructural, carpeta propia excluida y `TC2_LANZADOR_APARTE`; solo
`compatible`); D4 = A (`plugin/` en este repo, `cli.lock` solo de ensayo en
tests y CI, sin `plugin/cli.lock` hasta la 2.0.0) y tests de las
protecciones baratas de riesgos.

**Divergencias con el plan:** macOS usa `~/.cache` (o `XDG_CACHE_HOME`), no
`~/Library/Caches` (las dos estan en `raices_de_cache`); los tests van en un
modulo nuevo `lanzadores.rs` (de `instaladores.rs` solo se exponen
`leer_del_repo`, `alias_en`, `alias_de_p12` y `funcion_sh`); el sh vale
tambien en el sh de Git de Windows.

**Evidencias:**

- Local (`CARGO_TARGET_DIR` en `%LOCALAPPDATA%\pruebas-claude\...`), sobre el
  codigo final: `cargo fmt --all --check` OK, `cargo clippy --workspace
  --all-targets --locked -- -D warnings` sin avisos, `cargo test --workspace
  --locked --no-fail-fast` **962 pasados, 0 fallidos, 13 ignorados** (51 suites; xtask 50, de ellos 9 de `lanzadores`).
- `probar-lanzador.sh` en Windows local (`tc2.exe` debug 0.0.0, servidor
  127.0.0.1): VERDE C1 cmd/ps1/sh, hash alterado, status line y C2
  cmd/ps1/sh, 67 s. Con el temporal en `%TEMP%` el antivirus de la maquina
  retuvo minutos el `.exe` recien bajado (0 CPU); no pasa en la CI.
- Simulacion Linux en Git Bash (`uname` falso, binario sh falso): status
  line 3 sin crear la cache, primer uso, caliente sin servidor, hash alterado
  3 sin restos, sin red con `tc2` aparte compatible (y el plugin en el PATH,
  que se salta), incompatible 3, sin ninguno 4.
- Bytes: la salida de `tc2 actualizar --cli --version x` (con «») es identica
  byte a byte directa, por `tc2.ps1` y por `tc2.cmd`; `estado --stdin` por
  `tc2.ps1` da lo mismo que directo.
- Coste caliente (5 llamadas, de reloj, sin comprobar): directo 43 ms,
  `tc2.cmd` 89 ms, sh de Git 128 ms, `tc2.ps1` 1,6 s (no es camino caliente).
- CI `release` 46246375508 (commit `9c754ca`): todo verde, incluidos
  `cli-lock-ensayo` 141295600525 y `lanzador-ensayo` win-x64 141295709764,
  darwin-arm64 141295709749 y linux-x64 141295709752, cada uno con todas sus
  lineas `lanzador: VERDE`.
- CI `ci`: 46253025174 (commit `3a3c235`): `comprobar-repo` 141315419549 y
  `codigo (windows-latest)` 141315419755 y `codigo (ubuntu-latest)`
  141315419701 en verde (en ubuntu, los 9 tests de `lanzadores` con `pwsh`);
  `codigo (macos-latest)` 141315419669 en rojo por un fallo previo y ajeno:
  `worktree_de_tarea_sin_publicar_rechaza_sin_tocar_nada` lee
  `.git/objects/maintenance.lock`, que el mantenimiento de git borra a la vez
  (carrera de `tests/comun/instantanea.rs`). Los tests de xtask en macOS no
  llegan a correr en `ci`; el lanzador en macOS si esta probado en
  `lanzador-ensayo (darwin-arm64)`. Antes de esta rama, `codigo` de Linux y
  macOS fallaba en develop desde TASK-167 (`cargo fmt --check`, ver arriba).

**No verificado:** win-arm64, darwin-x64 y linux-arm64 con el lanzador (la
matriz es de 3); el `.cmd` con Ctrl+C (pregunta de cmd), con `^ % ! "` en
los argumentos y con un perfil no ASCII; si Claude Code en Windows lanza
`bin/` con el `.cmd` o con el sh de Git (los dos funcionan); `-File` de
PowerShell 5.1 se come un `--` suelto; antivirus con el `.exe` recien bajado
fuera de la CI; el renombrado concurrente con el destino ya presente solo se
ha leido, no provocado; `tc2 desinstalar` (F2-14) no se ha revisado contra
esta cache.

## Autorrevision

- 4D — 3a3c235: helper buscado (`funcion_sh`, `alias_en`, `alias_de_p12`,
  `bash`, `release-ensayo.sh`, `hook_que_deniega`, `distribucion::cli_lock`,
  `version_valida`, `STATUS_LINE`, `detectar_modo`, `raices_de_cache`; en los
  instaladores `detectar_alias`, `descargar`, `sha256_de`, y la regla de
  `TC2_BASE_URL`, sacada a `base_admitida`/`Assert-BaseUrl` para copiarla);
  copias atadas por `las_copias_son_identicas_a_los_instaladores` (7 de sh,
  4 de ps1); la regla de version de sh y ps1 atada a la de Rust caso a caso;
  la lectura de `cli.lock` atada a `cli_lock`. Nuevos sin equivalente:
  `leer_lock`/`Read-CliLock`, `usar_aparte`/`Use-Aparte`,
  `instalar_en_cache`, `fuera_de_rango`, `funcion_ps1`, `powershell`.
  10 tests nuevos (9 de xtask y 1 de `version.rs`) mutados, 15 mutantes,
  todos ROJO, restaurados desde copia con `cmp` y `touch`:
  - M1 (D1): `fuera_de_rango(.., false, ..)` en vez de `PROTOCOLO > b`.
    ROJO: `el_arreglo_depende_de_la_direccion_y_del_modo`.
  - M2 (D1): el gestor con `arreglo="tc2 actualizar --cli"`. ROJO: el mismo.
  - M3: `--retry 2` en la copia de `descargar` del sh. ROJO:
    `las_copias_son_identicas_a_los_instaladores`.
  - M4: `Get-Sha256` de `tc2.ps1` con `'^[0-9a-f]*$'`. ROJO: el mismo y
    `sin_64_hex_la_suma_no_sigue`.
  - M5: quitar la rama `linux-arm64` de `detectar_alias` del sh. ROJO:
    `la_tabla_de_alias_de_los_lanzadores_es_la_de_p12` (y las copias).
  - M6: `exit /b` sin `%ERRORLEVEL%` tras el exe en `tc2.cmd`. ROJO:
    `lanzadores_ascii_con_sus_finales_de_linea`.
  - M7: `--stdinx` en la status line del sh. ROJO:
    `los_lanzadores_reconocen_la_status_line`.
  - M8: `hash:` en vez de `sha256:` en `distribucion::cli_lock`. ROJO:
    `los_lanzadores_leen_lo_que_escribe_cli_lock`.
  - M9: `lock_version=${l%\"}` (sin cortar en la comilla) en `leer_lock`.
    ROJO solo con CRLF: `el_cr_de_un_cli_lock_con_crlf_no_entra_en_los_valores`.
  - M10: `ReadAllText -split "`n"` en vez de `ReadAllLines` en `tc2.ps1`.
    ROJO: el mismo.
  - M11: quitar el limite de 9 cifras de `version_valida` (sh). ROJO:
    `la_regla_de_version_de_los_lanzadores_es_la_de_rust`.
  - M12: `{1,10}` en `Test-VersionValida` (ps1). ROJO: el mismo.
  - M13: quitar `[ "${#suma}" -eq 64 ]` de `sha256_de` del sh. ROJO:
    `sin_64_hex_la_suma_no_sigue`.
  - M14: `if false` en vez de comparar el sha256 en `instalar_en_cache`.
    ROJO: `la_descarga_solo_deja_en_la_cache_un_binario_comprobado`.
  - M15: quitar el `rm -f` del temporal tras una descarga cortada. ROJO: el
    mismo.
- Los cambios fuera del plan (`grafo.rs`, `github.rs`, `init.rs`,
  `inventario.rs`, `soporte.rs`) no tienen test nuevo: son tests que ya
  existian y ahora corren en Linux y macOS.
- 4D ronda 1 — ea573cc: R-MEN-1, la doc de `compatible` en
  `docs/distribucion/instalar.md` da los tres arreglos de `fuera_de_rango`
  (leidos en `version.rs`).
- 4D ronda 1 — ea573cc: R-MEN-2, `workflows::leer` es
  `sin_crlf(&leer_del_repo(..))`; ya no hay dos lectores del repo en xtask
  (`git grep CARGO_MANIFEST_DIR xtask`: el de `instaladores.rs`, la raiz del
  workspace de `main.rs` y el fixture de `main.rs`, que devuelve `Result`).
  Suite de xtask en verde.
- 4D ronda 1 — ea573cc: R-MEN-3 = Q-MEN-4, `tc2.cmd` mira la version con
  `!tc2_v!` en un `setlocal EnableDelayedExpansion` acotado y cerrado con
  `endlocal` antes de cualquier `%*`; con `"`, `&`, `%` o `!` delega en
  `tc2.ps1`, que sale con 3. Test `tc2_cmd_con_una_version_rara_delega_en_tc2_ps1`
  (5 versiones, solo Windows); mutante: volver a `("%tc2_v%")` da ROJO con
  «No se esperaba & en este momento».
- 4D ronda 1 — ea573cc: Q-MEN-1, (a) en el camino frio `tc2.cmd` llama a
  `tc2.ps1` con `TC2_LANZADOR_RUTA` (un fichero en TEMP): este deja el
  binario y escribe la ruta sin ejecutar; `tc2.cmd` ejecuta con `%*` el de la
  cache por su ruta de `%LOCALAPPDATA%` (la del fichero pasa por la pagina de
  codigos: una ruta con letras polacas fallaba con cp850) o el aparte por la del
  fichero, y lo borra; (b) `tc2.ps1` ejecuta con `Invoke-Tc2`
  (`ProcessStartInfo` con la linea escapada segun CommandLineToArgvW, sin
  redirigir nada) en todas las versiones. Tests
  `los_argumentos_llegan_intactos_por_los_lanzadores_de_windows` (eco
  compilado con `rustc`, servido en 127.0.0.1; `'a b' 'c"d' '' '*' 'x&y'` y la
  entrada por cmd frio y caliente y por ps1 frio y caliente, con LOCALAPPDATA
  fuera de cp850; TEMP vacio) y `tc2_cmd_ejecuta_el_tc2_aparte_que_elige_tc2_ps1`.
  Mutantes, todos ROJO: `& $tc2.Exe @args` en ps1 (Ps1 frio), sin `%*` en el
  exe de la cache (Cmd frio), sin `%*` en el aparte, sin el `goto caliente`
  tras `tc2.ps1` («El sistema no puede encontrar la ruta especificada»), sin
  borrar el fichero de la ruta (TEMP no vacio).
- 4D ronda 1 — ea573cc: Q-MEN-3, el arreglo de la status line en sh y ps1
  dice que lo baja la primera orden de tc2 que no sea la status line, con la
  ruta absoluta (`cd "$dir" && pwd` en sh, `$PSCommandPath` en ps1);
  comprobado a mano con `uname` falso (Linux) y con `powershell -File`.
- 4D ronda 1 — ea573cc: Q-MEN-6, el tramo de descarga de `tc2.ps1` pasa a
  `Install-EnCache` (como `instalar_en_cache` del sh) y lo prueba
  `la_descarga_de_ps1_solo_deja_en_la_cache_un_binario_comprobado` con un
  `Get-Descarga` falso: bueno, hash alterado (sale con 3, nada en la cache) y
  descarga cortada. Mutante `if ($false)`: ROJO.
- 4D ronda 1 — 1d40b1c: sigue a Q-MEN-1. La CI de ea573cc (ci 46260162957)
  dio rojo en Windows en `los_argumentos_llegan_intactos_...`: la CI corre
  las pruebas desde pwsh 7 y la 5.1 heredaba en PSModulePath los modulos de
  la 7 (`Get-FileHash` no se reconoce); a una persona le pasaria igual
  lanzando `tc2.cmd` desde pwsh. `tc2.ps1` elige y baja el binario con
  PSModulePath en `$PSHOME\Modules` y devuelve a tc2 el de antes;
  `Invoke-Tc2` sin cmdlets (`ProcessStartInfo::new()`). Las pruebas de
  Windows ponen delante un `Microsoft.PowerShell.Utility` que no carga.
  Mutantes: `New-Object` en `Invoke-Tc2` ROJO en local (Ps1 caliente); no
  fijar PSModulePath sobrevive en local (la 5.1 de esta maquina carga el
  `Utility` bueno al autocargar `Invoke-WebRequest`; sin pwsh 7 aqui no se
  reproduce el caso real) y su rojo es el de la CI 46260162957.
- 4D ronda 1 — aceptados sin cambio: Q-MEN-2, Q-MEN-5 y Q-MEN-7 (motivo en
  el informe).
- 4D ronda 2 — ad148d0: usos buscados (`plugin`, `lanzar`, `ECO_RS`,
  `RAROS`, `ESPERADO` en `lanzadores.rs`; sin equivalente fuera de
  `mod en_windows`), 2 tests mutados
  (`los_argumentos_llegan_intactos_por_los_lanzadores_de_windows` y
  `tc2_cmd_ejecuta_el_tc2_aparte_que_elige_tc2_ps1`, este solo por el
  `pwsh7=true` del eco), IMP-1: `utility_que_no_carga` copia el manifiesto
  de serie con `NestedModules` roto (el falso de antes no exportaba
  `Start-Sleep`, que cargaba el `Utility` bueno) y el eco dice si recibe el
  PSModulePath de quien lanza; MEN-1: barras en `RAROS`. 4 mutantes en
  `tc2.ps1`, todos ROJO, restaurados desde copia con `cmp`: sin aislar
  PSModulePath (Cmd frio, sale con 4), sin devolverlo en `finally` (Ps1
  frio, `pwsh7=false`), sin doblar barras finales (`n=8`) y sin doblar las
  de antes de comilla (`n=9`). MEN-2 aceptado (tarea aparte).

## Rondas extra

- Ronda 3: la decide el orquestador con la consigna de Carlos «terminamos todas las de H0» y opcion recomendada (2026-11-29): el IMP-1 de la ronda 2 es de cobertura de test (PSModulePath) ya corregido en ad148d0; una ronda acotada con un solo revisor cierra con revision.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T08:39:08Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T08:44:45Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T08:44:47Z | start | automatico | persona | 0.20.0 |
| 2026-11-29T10:51:11Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T13:47:15Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T14:56:23Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T15:34:53Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T08:44:45Z | diseno | agente:a47896100d34017da,ad77a3b651aad11c9,a1174d0f096ab4d48 | 46 | 146024 | 621017 | 27762 | 41 | 794849 | - | - |
| 2026-11-29T10:51:11Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 6 | 51285 | 682118 | 2515 | 0 | 735924 | - | - |
| 2026-11-29T10:51:11Z | implementacion | agente:a6084d7a8a9904ef8 | 402 | 392387 | 58234785 | 179654 | 56 | 58807228 | - | - |
| 2026-11-29T15:03:44Z | revision | agente:a5f5d1d7ce1358a3e | 52 | 141638 | 3014297 | 20407 | 2 | 3176394 | 1 | rust-wasm-reviewer |
| 2026-11-29T15:03:46Z | revision | agente:a9c2dc398fec2c03e | 106 | 176682 | 6762247 | 41246 | 6 | 6980281 | 1 | code-quality-reviewer |
| 2026-11-29T15:03:47Z | revision | agente:aebc980a346988be7 | 72 | 176161 | 4477735 | 65032 | 10 | 4719000 | 2 | rust-wasm-reviewer |
| 2026-11-29T15:03:48Z | revision | agente:a58a1d69d61771272 | 88 | 162579 | 5083512 | 60677 | 3 | 5306856 | 2 | code-quality-reviewer |
| 2026-11-29T15:03:49Z | revision | agente:a51eeee8b8b09f2e0 | 32 | 88374 | 1132650 | 11461 | 2 | 1232517 | 3 | rust-wasm-reviewer |
| 2026-11-29T15:03:50Z | implementacion | agente:a3a9944f34dd8d4ec | 278 | 1854655 | 26265050 | 129537 | 41 | 28249520 | - | - |
| 2026-11-29T15:03:50Z | implementacion | agente:acf44fd3f38f1488d | 142 | 171064 | 8979713 | 42612 | 15 | 9193531 | - | - |

## Revisores no relanzados

- ronda 3: code-quality-reviewer - solo tenia hallazgos MENOR pendientes y la correccion no toca sus ficheros

## Duracion

- Estimada: 420 min
- Real (de la rama abierta al cierre con merge, sin pausas): 410 min
- Paso de la hora: 410 min reales frente a 420 estimados
- Cierre (finish): 1307 s, de 2026-11-29T15:13:06Z a 2026-11-29T15:34:53Z
