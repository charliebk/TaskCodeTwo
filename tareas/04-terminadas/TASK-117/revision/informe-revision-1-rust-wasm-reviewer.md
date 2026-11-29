# Informe de revision — TASK-117 (ronda 1)

- Commit revisado: f2096f0457de8f5abe273ddf56e0d748b7d2db62
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/desinstalar/maquina.rs:593 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/tests/desinstalar.rs (rutas_con_un_solo_separador) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE: no he encontrado un caso real que rompa el cambio.

### MEN-1 — aserto redundante en el test unitario de las ordenes de plugin

`ordenes_de_plugin_sin_comillas_ni_metacaracteres` ya compara el `Vec` entero
con `assert_eq!`; el bucle posterior que prohibe `' " % ^ & | ; $` solo
repite, de forma mas debil, lo que el `assert_eq!` ya garantiza (cada cadena
esperada esta literal en el test). No falla con ningun mutante que el
`assert_eq!` no cace ya. Es ruido, no un defecto: se puede quitar o dejar. Hay
ademas una consecuencia que el test fija sin comentarla: un scope no seguro
(`"user'"`) hace que la orden salga sin `--scope` (desinstala en el scope por
defecto), no que se omita. Es el comportamiento previo y es razonable, pero
conviene que el comentario del test lo diga.

### MEN-2 — `rutas_con_un_solo_separador` solo demuestra algo en Windows

En Linux/macOS `Sistema::ruta` no toca la ruta y el test solo comprueba que
no aparece `\`; con la implementacion anterior (`display()`) tambien pasaba
ahi. El criterio 5 queda demostrado solo por la CI de Windows (verde segun la
tarea) y por mi ejecucion local en Windows. El autor ya lo declara en
`## Autorrevision` (No verificado); lo anoto como limite de cobertura, no
como fallo. `Sistema::ruta` si tiene su propio test determinista en
cualquier anfitrion (`linea_y_json_de_una_accion`, Windows `C:/a'b`).

## Alcance

Ficheros del diff que casan con los patrones (todos `.rs`):
`desinstalar/maquina.rs`, `desinstalar/mod.rs`, `desinstalar/proyecto.rs`,
`init/aplicar.rs`, `instalacion.rs`, `inventario.rs`, `plan_dato.rs`,
`tests/comun/mod.rs`, `tests/desinstalar.rs`, `tests/init.rs`.

Limite JS-WASM: sin cambios. El crate `tc2` es un CLI nativo, no hay
`#[wasm_bindgen]` ni tipos que crucen el limite en el diff; no aplica `.d.ts`
ni llamador.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-117-r1-rust`,
  rama `fix/task-117-seguimiento-de-f2-14-menores-aceptados-d`, HEAD `5f34956`
  (el commit revisado `f2096f0` es su padre; solo anade la peticion).
  `CARGO_TARGET_DIR` dentro del clon.
- Objetivo nativo Windows (MSVC, toolchain 1.100.0). No es un proyecto wasm32
  (no aplica).
- `cargo fmt --all --check`: ok.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: ok, sin
  avisos.
- `cargo test -p tc2 --locked --no-fail-fast` (todas las suites de tc2,
  incluidas `desinstalar`, `init` y la lib): sin fallos, codigo de salida 0.
  No he ejecutado la suite del resto del workspace.
- Mutante propio sobre el codigo del diff: en `desinstalar/proyecto.rs`,
  guarda `if motivo == Some(Motivo::ConfigInvalida)` -> `if false && ...`.
  Resultado: `config_formato_2_rota_queda_para_la_persona` ROJO
  (`config_solo_con_la_opcion` verde). Restaurado con `git checkout`.
  Los demas mutantes (M1..M8) son los del autor; no los he repetido.
- Casos construidos por lectura y comprobados contra el codigo: la nueva
  `Sistema::ruta` no afecta a comparaciones de cadena de init
  (`aplicadas/existentes/faltan` comparan nombres de ruleset, no rutas);
  `Motivo` deriva `PartialEq` (la comparacion `motivo == Some(..)` compila);
  `ejecutar_con_limite` devuelve `io::Result<Option<Output>>`, por lo que
  `Err` = no se pudo lanzar (`NoArranca`) y `Ok(None)` = plazo (`Otro`)
  coincide con lo documentado.
- No medido: tiempos ni tamano de binario (no aplica a este diff).

## Revisado sin hallazgos

- `Veredicto`/`es_tc2`: sin `unwrap`/`panic`; enlace simbolico, plazo y
  salida no-tc2 caen en `Otro`; `Err` en `NoArranca`. Enum privado `Copy`,
  no es Diluvio.
- `Sistema::ruta` / `plan_dato::t` / `orden_borrar`: una sola conversion; el
  `fn t` duplicado de `inventario.rs` desaparece (Duplicacion resuelta, no
  introducida). `Veredicto` y `ruta` marcados como candidatos de duplicacion
  son homonimos sin relacion (otro modulo, otro significado).
- Rama `config-invalida`: `Decision::Persona` con `orden_borrar`; `personas.yml`
  y la config de la 0.16 siguen igual.
- Ordenes `claude plugin uninstall` sin comillas: `seguro()` limita clave y
  scope a `[A-Za-z0-9._@-]`, sin inyeccion posible.
- Fixture con `maintenance.auto=false` y `gc.auto=0`: cambio solo de tests,
  con su test propio.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (MEN-1 es un aserto redundante, no un test que descarte el
  resultado)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/init/mod.rs` (lineas 355-395) e `init/inventario.rs`: para
  comprobar que cambiar `t()` no rompe comparaciones de cadenas de ruta en
  init; las listas comparadas son nombres de ruleset.
- `crates/tc2/src/actualizar_cli.rs` (`ejecutar_con_limite`): semantica de
  `Err` / `Ok(None)` para el enum `Veredicto`.
- `crates/tc2/src/config/mod.rs` (`Motivo`): derivados (`PartialEq`).

## Estado de los hallazgos (ronda 1)

- MEN-1: aceptado: redundancia en un test, sin efecto en el comportamiento (ciclo corto, consigna 2026-11-29).
- MEN-2: aceptado: en Unix el criterio 5 no tiene nada que normalizar; Sistema::ruta tiene test determinista en cualquier sistema (linea_y_json_de_una_accion) y el autor lo declara como no verificado.
