---
formato: 2
id: "TASK-117"
titulo: "Seguimiento de F2-14: menores aceptados de tc2 desinstalar"
tipo: "fix"
sprint: 0
etiquetas: ["distribucion", "tests"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-117-seguimiento-de-f2-14-menores-aceptados-d"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 943101
tokens_implementacion: 15252624
tokens_revision: 9059685
creado: "2026-11-17"
actualizado: "2026-11-29"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar los MENORES aceptados en TASK-078.

## Criterios de aceptacion
- [x] un_tc2_ajeno_no_se_borra distingue un binario que se ejecuta y no es tc2 de uno que no arranca, y hay test de la rama positiva de es_tc2 (crates/tc2/tests/desinstalar.rs)
- [x] es_tc2 no ejecuta binarios con --simular, o instalar.md lo documenta
- [x] escribir_atomico preserva enlaces duros o lo documenta, y las ordenes de claude plugin uninstall valen en cmd.exe y en sh (test)
- [x] Una config con formato: 2 y esquema roto no se borra con --config sin aviso (test)
- [x] Rutas de la salida con un solo separador por sistema (test)
- [x] worktree_de_tarea_sin_publicar_rechaza_sin_tocar_nada (crates/tc2/tests/desinstalar.rs) no falla en macOS por la carrera con .git/objects/maintenance.lock al tomar la instantanea (crates/tc2/tests/comun/instantanea.rs:35): job codigo (macos-latest) de ci en verde

## Resultado

Un commit de codigo, `2da1200`; D1..D4 = A, D5 = si.

- **C1.** `desinstalar/maquina.rs`: `es_tc2` devuelve el enum privado
  `Veredicto { Tc2, Otro, NoArranca }` (`Err` de `ejecutar_con_limite` ->
  `NoArranca`; plazo, enlace o salida que no es de tc2 -> `Otro`, D2 = A);
  el ajeno sale con `motivo=no-es-tc2` o `motivo=no-arranca`. Tests:
  `un_tc2_ajeno_no_se_borra` exige ahora `no-arranca`;
  `un_tc2_ajeno_que_arranca_no_se_borra` (copia del ejecutable del test:
  `version --json` -> libtest «Unrecognized option: 'json'», sale 101, sin
  correr tests; comprobado a mano) exige `no-es-tc2`;
  `un_tc2_de_verdad_en_install_dir_se_borra` (copia de `CARGO_BIN_EXE_tc2`
  en `install_dir`, `--maquina --simular`) exige `dueno=taskcodetwo
  decision=borra`: rama positiva.
- **C2 (D5).** `docs/distribucion/instalar.md` `## Desinstalar`:
  `version --json` se ejecuta tambien con `--simular` (plan como dato) y
  cuando no; motivos `no-es-tc2`/`no-arranca`.
- **C3.** Enlaces duros documentados en `instalar.md` (el reescrito
  temporal+rename los separa; un enlace simbolico se escribe en su destino,
  comprobado en `escritura::atomica_con`). Ordenes `claude plugin uninstall`
  sin comillas (`seguro()` ya limita clave y scope a `[A-Za-z0-9._@-]`); la
  orden por defecto usa `huella::NOMBRE`. Test unitario
  `maquina::tests::ordenes_de_plugin_sin_comillas_ni_metacaracteres` (con y
  sin scope; una clave con `;` y un scope con `'` no entran) y
  `plugin_y_gestor_no_borran_el_binario` ajustado.
- **C4 (D3 = A).** `desinstalar/proyecto.rs`: con `--config`, una config
  `formato: 2` con `Motivo::ConfigInvalida` queda `decision=persona
  motivo=config-invalida` con `orden_borrar`; el aviso sale por stderr por
  `HAZ_TU`. `personas.yml` sigue igual. Test
  `config_formato_2_rota_queda_para_la_persona` (fichero intacto, linea y
  orden en stderr).
- **C5.** `Sistema::ruta` (`instalacion.rs`) es la unica conversion
  ruta->texto: en Windows `/` -> `\`, en Unix sin tocar. `plan_dato::t`
  = `Sistema::actual().ruta`; `orden_borrar` usa `sistema.ruta` (la orden
  lleva el separador del sistema para el que se genera, no del anfitrion:
  rojo visto por el hook en `linea_y_json_de_una_accion` con la primera
  version, que usaba `t()`); `inventario.rs` pierde su `fn t` duplicado
  (D4 = A); `init/aplicar.rs` usa `t` en `CAMBIO_DESDE_EL_PLAN`.
  `texto::normal` ya convierte `/` a `\` antes de comparar entradas del
  PATH: el cambio no afecta a `quitar_del_path`. Tests:
  `rutas_con_un_solo_separador` (LOCALAPPDATA y exe con `/` mezclados;
  ninguna `ruta`/`orden` con el separador ajeno, salvo `#...`),
  `linea_y_json_de_una_accion` (Windows `C:/a'b` -> `'C:\a''b'` en
  cualquier anfitrion) y `init.rs::montada_en_otra_ruta_da_la_orden_entrecomillada`
  ahora espera la ruta de git con el separador del sistema.
- **C6 (D1 = A).** `tests/comun/mod.rs`: el gitconfig de las fixtures
  lleva `maintenance.auto = false` y `gc.auto = 0`; `instantanea.rs` no se
  toca. Test `la_fixture_desactiva_el_mantenimiento_automatico`. CI `ci`
  run 46285476954 sobre `2da1200`: `codigo (macos-latest)` success (en su
  log, `worktree_de_tarea_sin_publicar_rechaza_sin_tocar_nada ... ok`),
  ubuntu, windows y comprobar-repo success.

**Verificacion local (Windows, `CARGO_TARGET_DIR` propio):** `cargo fmt
--all --check` ok; `cargo clippy --workspace --all-targets --locked -- -D
warnings` ok; `cargo test --workspace --locked --no-fail-fast`: 51 suites,
972 pasados, 0 fallidos, 13 ignorados.

**Divergencias con el plan:** `orden_borrar` no usa `t()` sino
`sistema.ruta` (ver C5), y se anade `Sistema::ruta` como sitio unico en
lugar de normalizar dentro de `plan_dato::t`. `init/aplicar.rs:81` tambien
pasa a `t` (misma conversion en todo el plan de init).

## Autorrevision

- 4D menores — 5a16d17: MEN-2 (calidad) solo doc; usos buscados de no-es-tc2 en docs/ y maquina.rs:367-405; 0 tests mutados (sin codigo).
- 4D — 2da1200: helper buscado (ejecutar_con_limite, seguro, Accion::aviso, orden_borrar, config::leer reutilizados; solo nuevo el enum privado Veredicto), usos buscados (plan_dato::t, fn t de inventario, init/aplicar.rs), criterios citados (C1-C6), 10 tests mutados (M1-M8, M6a/M6b) en rojo.
- **4D.** Duplicacion: el `fn t` de `inventario.rs` desaparece; la
  conversion vive solo en `Sistema::ruta`. Desviacion: `init/aplicar.rs`
  dejaba de ser la unica ruta->texto con `display()` en mensajes de plan;
  ya no queda ninguna en `desinstalar`, `init` ni `inventario` salvo dos
  `display()` dentro de tests de `inventario.rs` (fuera de alcance).
  Diluvio: solo un enum privado nuevo y un helper de test
  (`con_binario_instalado`, compartido por dos tests). Disfraz: ninguno.
- **Usos buscados:** `plan_dato::t` (desinstalar, init), `orden_borrar`
  (maquina x2, proyecto, test), `plugin uninstall` (maquina, test de
  `mod.rs`, `instalar.md`), `CONFIG` de fixtures.
- **Mutantes** (copia en el scratchpad, aplicar, test concreto, restaurar,
  `cmp` byte a byte y `git diff` identico antes/despues; todos ROJO y
  restaurados): M1 `Otro` -> `no-arranca` (ajeno_que_arranca); M2
  `NoArranca` -> `no-es-tc2` (ajeno_no_se_borra); M3 `es_tc2` siempre
  `Otro` (tc2_de_verdad); M4 comillas en la orden (test unitario); M5
  guarda `ConfigInvalida` -> `Yaml` (config_rota); M6a `t` con `display()`
  y M6b `orden_borrar` con `display()` (rutas_con_un_solo_separador); M7 sin
  las lineas maintenance/gc (la_fixture_desactiva); M8 `Sistema::ruta` sin
  cambiar en Windows (`linea_y_json_de_una_accion`).
- **No verificado:** la carrera de macOS es intermitente: un verde no la
  descarta, solo se ha quitado la causa; el test de separadores en Unix
  solo comprueba que no aparece `\` (en Linux/macOS la normalizacion no
  hace nada); C1-a y C1-c en macOS/Linux solo por la CI (verde); no se ha
  ejecutado `tc2 desinstalar` real fuera de los tests.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T15:35:11Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T15:40:26Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T15:40:27Z | start | automatico | persona | 0.20.0 |
| 2026-11-29T17:23:00Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T18:18:11Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T15:40:25Z | diseno | agente:afe79b865cfa68b8e | 42 | 71109 | 855618 | 16332 | 36 | 943101 | - | - |
| 2026-11-29T17:23:00Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 36 | 15596 | 2001529 | 3442 | 0 | 2020603 | - | - |
| 2026-11-29T17:23:00Z | implementacion | agente:a31f9a0733e590376 | 212 | 1060775 | 12117387 | 53647 | 17 | 13232021 | - | - |
| 2026-11-29T17:55:01Z | revision | agente:ac59093f4bc5dc7a1 | 90 | 118201 | 4365297 | 16674 | 5 | 4500262 | 1 | rust-wasm-reviewer |
| 2026-11-29T17:55:01Z | revision | agente:acd9922a5596252f2 | 106 | 120963 | 4421237 | 17117 | 9 | 4559423 | 1 | code-quality-reviewer |

## Verificacion ligera

- 2026-11-29T17:54:55Z: ronda 1; commit revisado f2096f0457de8f5abe273ddf56e0d748b7d2db62; commit verificado 5a16d1775b67efbb7f429776b7e6941448c1eb21; ficheros: docs/distribucion/instalar.md; corregidos: MEN-2; pendientes: ninguno

## Duracion

- Estimada: 130 min
- Real (de la rama abierta al cierre con merge, sin pausas): 158 min
- Paso de la hora: 158 min reales frente a 130 estimados
- Cierre (finish): 1383 s, de 2026-11-29T17:55:08Z a 2026-11-29T18:18:11Z
