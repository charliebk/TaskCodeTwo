---
formato: 2
id: "TASK-160"
titulo: "Regla 4D: tests/comun, lanzadores y fotos"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-160-regla-4d-tests-comun-lanzadores-y-fotos"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 3279566
tokens_implementacion: 54245446
tokens_revision: 67899146
creado: "2026-11-26"
actualizado: "2026-11-27"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

un lanzador con partes de Output, es_hora, tarea, bloque/leer2, fotos de carpeta y git y Fixture::preparar desde comun; espera con plazo común; fuera el test repetido. (docs/auditoria-4d-2026-11-25.md, ola 10)

## Criterios de aceptacion
- [ ] 4D-42 (Duplicacion IMPORTANTE, crates/tc2/tests/tablero.rs:27) corregido y comprobado contra el informe: El lanzador que devuelve (código, stdout, stderr) se repite con pequeñas diferencias en siete ficheros: crates/tc2/tests/siguiente.rs:18-38, frescura.rs:38-52, progreso.rs:20-23, roadmap.rs:22-29, estimacion.rs:200-203, doctor.rs:132-150 y...
- [ ] 4D-43 (Duplicacion IMPORTANTE, crates/tc2/tests/convivencia_016.rs:137) corregido y comprobado contra el informe: Lanza tc2 en línea en vez de comun::lanzar (crates/tc2/tests/comun/lanzador.rs:36-43)
- [ ] 4D-44 (Duplicacion IMPORTANTE, crates/tc2/tests/tablero.rs:134) corregido y comprobado contra el informe: La clausura es_hora es idéntica a la de crates/tc2/tests/frescura.rs:65-75
- [ ] 4D-45 (Duplicacion IMPORTANTE, crates/tc2/tests/recursos.rs:93) corregido y comprobado contra el informe: tarea() de prueba copia comun::tareas::tarea (crates/tc2/tests/comun/tareas.rs:51-60), también en tablero.rs:49-58
- [ ] 4D-46 (Duplicacion IMPORTANTE, crates/tc2/tests/estimacion.rs:215) corregido y comprobado contra el informe: bloque es idéntico a estimacion de crates/tc2/tests/toma.rs:507-511, y leer2 (estimacion.rs:221-226) a tarea.rs:113-118
- [ ] 4D-47 (Duplicacion IMPORTANTE, crates/tc2/tests/recursos.rs:373) corregido y comprobado contra el informe: Las fotos de test siguen fuera de comun. huella_carpeta y recorrer (crates/tc2/tests/convivencia_016.rs:78-94) reimplementan comun::instantanea, ya con diferencias; y la foto de git (for-each-ref, worktree list, status) de Fixture::huella...
- [ ] 4D-48 (Duplicacion IMPORTANTE, crates/tc2/tests/aprobar.rs:546) corregido y comprobado contra el informe: Caso A8-16, parcial. plan_approve_review_usan_la_seleccion repite paso a paso Fixture::preparar (crates/tc2/tests/comun/remoto.rs:81-96)
- [ ] 4D-49 (Duplicacion IMPORTANTE, crates/tc2/tests/progreso.rs:442) corregido y comprobado contra el informe: Bucle try_wait con plazo y sleep, la misma lógica que proceso::esperar_con_plazo (crates/tc2/src/proceso.rs:32-51). Pendiente anotado en TASK-150
- [ ] 4D-50 (Diluvio MENOR, crates/tc2/tests/identidades.rs:364) corregido y comprobado contra el informe: iso_formatea_como_github repite el test de fecha::instante de crates/tc2/src/fecha.rs:51-56

## Resultado

Que se hizo, por ID (en el orden del plan; rutas relativas a `crates/tc2/`):

- **4D-49 — `c127224`.** `src/lib.rs`: `mod proceso` pasa a `pub mod proceso`;
  `proceso::esperar_con_plazo` pasa de `pub(crate)` a `pub` (unico cambio de
  produccion; `grupo_propio` sigue `pub(crate)`). El bucle `try_wait` + plazo +
  `sleep` de `tests/progreso.rs` (R1-01) pasa a
  `tc2::proceso::esperar_con_plazo(&mut hijo.0, limite)`; `Hijo` y su `Drop`
  se quedan. Sin test nuevo (`esperar_con_plazo` ya tiene los suyos).
- **4D-42 — `7071df2`.** Nuevo `comun::partes(&Output) -> (Option<i32>,
  String, String)` en `comun/lanzador.rs`, reexportado; `volcado` la usa. Los
  lanzadores locales de `tablero`, `siguiente`, `frescura`, `progreso`,
  `roadmap`, `estimacion`, `doctor` y `recursos` (y de arrastre `importar`,
  `hallazgos` y los dos de `aprobar`) pasan a `partes(&comun::lanzar(dir,
  entorno, args))`, con su entorno propio como pares (`tc2::i18n::VARIABLE`
  para el idioma). El codigo pasa a `Option<i32>` en todos (decision 1): las
  comparaciones `c == 0`, `(0, "")`, `c == 0 || c == 3`... pasan a `Some(..)`
  / `matches!(c, Some(0 | 3))`. Se borran el `tc2` de `siguiente` y
  `estimacion` que solo envolvian. Test nuevo:
  `partes_da_codigo_stdout_y_stderr_en_su_sitio`.
- **4D-43 — `a492abe`.** `convivencia_016.rs` lanza `new` con `comun::lanzar`
  + `volcado`. Arrastre: `siguiente.rs` (`next` sin red), `estimacion.rs`
  (`llamadas`, con `GIT_TRACE` como par) y `progreso.rs` (C11, con `HOME`,
  `USERPROFILE` y `CLAUDE_CONFIG_DIR` como pares) pasan a `comun::lanzar`.
- **4D-44 — `5935f09`.** Nuevo `comun::es_hora(h)` en `comun/mod.rs`, que
  delega en `tc2::estimacion::real::segundos_de(h).is_some()`. Se borra la de
  `frescura.rs` (11 usos pasan a la comun) y la clausura de `tablero.rs`
  (`sin_hora` usa `s.get(i..i + 20).is_some_and(comun::es_hora)`). Test nuevo:
  `es_hora_acepta_solo_horas_utc_validas`.
- **4D-45 — `3c175a4`.** Nuevo `comun::tareas::tarea_con(id, sprint, estado,
  deps, ajustar)`; `tarea()` delega en ella y la regla de la descartada queda
  en un solo sitio. Los `tarea()` de `recursos.rs` y `tablero.rs` pasan a
  delegar en `tarea_con` con solo lo suyo (skills y agente de revision; rama
  y asignado). Test nuevo: `tarea_con_aplica_el_ajuste_sobre_la_base`.
- **4D-46 — `742e524`.** Nuevos `comun::tareas::bloque_estimacion(md)` y
  `comun::tareas::leer2(md)`. Se borran `bloque` y `leer2` de
  `estimacion.rs`, `estimacion` de `toma.rs` y `leer2` de `tarea.rs`, que gana
  `mod comun;`. Sin test propio (plan): se prueban por sus usos.
- **4D-47 — `549e13b`.** Nuevos `Fixture::refs(dir, patrones)` y
  `Fixture::worktrees_con(dir, ordenes)` en `comun/mod.rs`; `huella` se
  reescribe encima. Los usan las fotos de `doctor.rs`, `init.rs`
  (`huella_repo`), `tablero.rs` y `frescura.rs` (estas dos pasan de «status
  del clon + status de `tareas/`» a «worktree list + status de cada
  worktree»). Arrastre de `refs`: `alta.rs` (6), `importar.rs` (se borra su
  `refs` local; 4 usos), `convivencia_016.rs`, `recursos.rs` y `roadmap.rs`.
  Carpetas: se borran `huella_carpeta` de `recursos.rs` (pasa a
  `comun::instantanea(dir, &[".git"])`, sin la mtime, decision 2; la foto gana
  los worktrees con su status) y `recorrer` de `convivencia_016.rs` (pasa a
  `comun::instantanea`). Tests nuevos: `refs_filtra_por_los_patrones` y
  `worktrees_con_lanza_las_ordenes_en_cada_worktree`.
- **4D-48 — `fc24d08`.** `plan_approve_review_usan_la_seleccion` de
  `aprobar.rs` pasa a `f.preparar(&Preparar { config, altas, .. })`. Arrastre:
  nuevo `Fixture::subir_a_develop(dir, ficheros, mensaje)`; lo usan
  `Fixture::preparar`, `tablero.rs` (2), `doctor.rs`, `recursos.rs`,
  `roadmap.rs` y `convivencia_016.rs`. Test nuevo:
  `subir_a_develop_publica_los_ficheros_en_el_remoto`.
- **4D-50 — `eb2ac33`.** Se borra `iso_formatea_como_github` de
  `identidades.rs`; lo cubre `fecha::tests::instante_en_utc`.
- **Estilo — `60a1487`.** `cargo fmt` de lo anterior (incluida la firma de
  `esperar_con_plazo` en una linea).
- **Resto de 4D-48 y 4D-45 — `adc62ec`** (pedido por la coordinacion antes de
  la revision: mismo concepto que el plan unifica). Pasan a
  `Fixture::subir_a_develop`: `tablero.rs` (la clausura `config` con la `api`
  del mock; el `fetch` de despues se queda), `config.rs` (los dos de
  `config.yml`; su `add .` solo cogia ese fichero en un clon recien hecho),
  `identidad.rs` (`repo`: `config.yml` y, si se da, `personas.yml`),
  `revision.rs` (los dos, con el mismo texto, que pasa a la constante
  `CONFIG_REVISOR`), `revisoras.rs` (la skill del proyecto) y, ademas de la
  lista, `git_conflicto.rs:33` (`commit -am` de un `README.md` ya seguido +
  push a develop: la misma forma). Se queda `estimacion.rs:638`: es un commit
  vacio con fechas fijas por el «ssh» de la fixture (`git_ssh_con`), no
  escribe ficheros. Las tareas «Vieja» de `estimacion.rs` (C4) pasan a
  `comun::tareas::tarea(id, 0, estado, &[])`: el test solo mira el estado, la
  descartada y que `estimar` rellene las abiertas, no el titulo, la fecha, el
  motivo ni el cuerpo `plantilla` que llevaban; `estimacion` en verde. No es
  `tarea_con` porque no hay nada que ajustar.

Arrastre del plan (decision 5), todo hecho: `subir_a_develop`; los lanzadores
en linea de `siguiente`, `estimacion` y `progreso`; los `refs` de `alta`,
`importar`, `roadmap` y `convivencia_016`; y los lanzadores de `importar`,
`hallazgos` y `aprobar`.

Suposiciones del plan comprobadas:

- `Cargo.toml` del workspace: `publish = false` (linea 13), asi que publicar
  `tc2::proceso::esperar_con_plazo` no la expone fuera del repo.
- `es_hora` mas estricta (valida el calendario): `frescura` y `tablero` en
  verde con ella; el test nuevo rechaza `2026-02-30T09:00:00Z`.
- `tareas/` es un worktree del clon en las fotos de `tablero` y `frescura`
  (`estado::montar`): las dos en verde con `worktrees_con`.
- `tarea.rs` compila `comun` entero sin avisos (el `allow(dead_code)` de
  `comun` basta); clippy limpio.

Comprobacion por ID (`git grep` en `crates/tc2/tests`, sin contar `comun/` ni
los tests de `soporte.rs`): `unwrap_or(-1)` 0; `fn es_hora`/`let es_hora` 0;
`fn bloque(` de estimacion, `fn estimacion(`, `fn leer2` 0; `try_wait` 0;
`huella_carpeta` 0 y `recorrer` solo el de `comun/instantanea.rs` y el de
`config.rs` (recorre YAML, otra cosa); `iso_formatea_como_github` 0;
`"for-each-ref", "--format=%(refname) %(objectname)"` 0; `"worktree",
"list"` solo los que el plan deja (`init.rs:946`, `desinstalar.rs:492`) y la
asercion de `init.rs:132` (no es una foto). Ningun lanzador local queda que
descomponga un `Output` con la forma de `lanzar`: los que quedan con
`from_utf8_lossy` son `inyeccion.rs` y `revisoras.rs`, que el plan deja por
no tener esa forma, y `llamadas` de `estimacion.rs` devuelve las llamadas de
git, no stderr.

Divergencias y pendientes:

- Un commit de estilo (`60a1487`) ademas de uno por ID: `cargo fmt` reflowo
  lineas tocadas en varios IDs.
- Los mutantes M4 (`refs`) y M5 (`worktrees_con`) se metieron a la vez y se
  lanzaron los dos tests juntos: cada test solo usa su ayudante, asi que cada
  ROJO es de su mutante.
- El arrastre de `subir_a_develop` y las tareas «Vieja» de `estimacion.rs`,
  que la primera entrega dejaba como pendientes, quedan hechos en `adc62ec`
  (salvo `estimacion.rs:638`, con su motivo arriba). Tras ese commit,
  `git grep '"push", "-q", "origin", "develop"'` en `tests/` solo da `comun/`,
  `estimacion.rs:638` y el push que el hook rechaza en `soporte.rs`.
- `iso_formatea_como_github` probaba tambien 2099-01-01 y 2000-02-29 a
  medianoche; `instante_en_utc` cubre 2000-02-29T23:59:59 y otras: se acepta
  como el plan.

Verificacion (target propio en
`%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-160`):

- `cargo fmt --all`: aplicado (`60a1487`).
- `cargo clippy -p tc2 --all-targets -- -D warnings`: sin avisos.
- `cargo test -p tc2 --no-run`: compila todo, E2E incluidos.
- **Suite completa** (`cargo test --workspace --no-fail-fast`), dos veces: en
  `60a1487` y, tras el arrastre, en `adc62ec` (con `cargo fmt` y clippy
  `-D warnings` sin avisos antes). Las dos: 51 binarios, **906 en verde, 0
  fallos, 13 ignorados**, exit 0. No hubo fallos intermitentes ni
  relanzamientos.
- El test de mas (906 y no 905): `cargo test --workspace -- --list` en
  `a14a302` (igual a `develop` en `crates/`, compilado en un worktree aparte,
  ya borrado) da 913 (900 + 13 ignorados) y en `adc62ec` 919. La diferencia
  son los 6 tests nuevos de `soporte.rs`, -1 de 4D-50 y una copia mas de
  `comun::http_mock::tras_una_respuesta_completa_el_mock_no_manda_fin`: es un
  `#[test]` dentro de `comun/http_mock.rs` y entra en cada binario que
  declara `mod comun;`, y `tarea.rs` lo declara desde 4D-46 (riesgo aceptado
  del plan: «`tarea.rs` compila `comun` entero»). No es un test nuevo.

**Correccion de la revision 1 (IMP-1, ccafeb2).** `comun::con_pares` (unica conversion de pares a entorno; la usan `git_ssh_con`, `tablero`, `doctor` y `siguiente`) y `comun::correr` (`partes(&lanzar(..))`). Desaparecen los envoltorios que solo fijaban un entorno (`estimacion::correr`, `progreso::tc2`, `frescura::tc2`, `roadmap::tc2`); se quedan, sobre `correr`, los que anaden algo propio (`tablero::tc2`, `doctor::tc2`, `recursos::tc2_con_path`, `siguiente::next`, `frescura::correr`, `importar::importar`, `aprobar::tc2_con` y `tc2_local`). Mutantes: `correr` sin el entorno y `con_pares` sin los pares, los dos en rojo. Suite tras ccafeb2: 908 en verde, 0 fallos, 13 ignorados (la ronda 2 conto 943 sumando todos los bloques, doctests incluidos; con 0 fallos en las dos). MEN-1 y MEN-2 aceptados (ver el informe 1).

## Autorrevision

- 4D — 60a1487: helper buscado, usos buscados, criterios citados, 6 tests mutados
  - M1 (4D-42): `partes` intercambia stdout y stderr. ROJO:
    `partes_da_codigo_stdout_y_stderr_en_su_sitio`. Restaurado.
  - M2 (4D-44): `es_hora` devuelve siempre `true`. ROJO:
    `es_hora_acepta_solo_horas_utc_validas`. Restaurado.
  - M3 (4D-45): `tarea_con` no llama a `ajustar`. ROJO:
    `tarea_con_aplica_el_ajuste_sobre_la_base` (sin la rama). Restaurado.
  - M4 (4D-47): `Fixture::refs` ignora los patrones. ROJO:
    `refs_filtra_por_los_patrones`. Restaurado.
  - M5 (4D-47): `Fixture::worktrees_con` se salta el bucle de los worktrees
    (`lines().take(0)`). ROJO:
    `worktrees_con_lanza_las_ordenes_en_cada_worktree`. Restaurado.
  - M6 (4D-48): `Fixture::subir_a_develop` sin el `push`. ROJO:
    `subir_a_develop_publica_los_ficheros_en_el_remoto`. Restaurado.
  - Antes de cada ayudante se busco con `git grep` si ya existia en `comun` o
    en el crate (de ahi `proceso::esperar_con_plazo`,
    `estimacion::real::segundos_de` y `comun::instantanea`). Ningun fichero
    nuevo en `tests/comun`; ningun envoltorio de una sola llamada (los
    `tarea()` locales de `recursos` y `tablero` anaden lo suyo sobre
    `tarea_con`).
- 4D — adc62ec: usos buscados, 0 tests mutados (sustitucion sin salida nueva)
- rust-wasm-reviewer — 2c2d97a
- rust-wasm-reviewer — ccafeb2
- 4D ronda 1 — ccafeb2: usos buscados (`(*k).into(), (*v).into()` y `partes(&lanzar(` en crates/tc2/tests), tests mutados por el corrector en soporte.rs

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T04:43:25Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T04:52:49Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T04:52:50Z | start | automatico | persona | 0.19.0 |
| 2026-11-27T06:25:26Z | review | automatico | persona | 0.19.0 |
| 2026-11-27T07:26:27Z | review | automatico | persona | 0.19.0 |
| 2026-11-27T08:20:37Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T04:52:49Z | diseno | agente:a3307a880f42015b8 | 74 | 133668 | 3114176 | 31648 | 65 | 3279566 | - | - |
| 2026-11-27T06:25:26Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 32 | 13982 | 11098297 | 5611 | 0 | 11117922 | - | - |
| 2026-11-27T06:25:26Z | implementacion | agente:aedf452c10f53a52e | 362 | 342731 | 42674956 | 109475 | 43 | 43127524 | - | - |
| 2026-11-27T06:59:57Z | revision | agente:a56194e2f678d09aa | 114 | 226178 | 9896096 | 33946 | 6 | 10156334 | 1 | rust-wasm-reviewer |
| 2026-11-27T08:00:00Z | revision | agente:ab586b558d694c8ee | 48 | 285414 | 2648304 | 21704 | 4 | 2955470 | 2 | rust-wasm-reviewer |
| 2026-11-27T08:00:00Z | revision | agente:aedf452c10f53a52e | 428 | 720177 | 53937355 | 129382 | 50 | 54787342 | - | - |

## Duracion

- Estimada: 110 min
- Real (de la rama abierta al cierre con merge, sin pausas): 208 min
- Paso de la hora: 208 min reales frente a 110 estimados
- Cierre (finish): 1235 s, de 2026-11-27T08:00:02Z a 2026-11-27T08:20:37Z
