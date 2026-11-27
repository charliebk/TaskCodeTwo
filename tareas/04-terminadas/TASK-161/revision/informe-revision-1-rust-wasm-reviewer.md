# Informe de revision — TASK-161 (ronda 1)

- Commit revisado: e99731ce07390282cdf92bbec98a4ac4aa7a5537
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/distribucion/src/lib.rs:220 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/fecha.rs:14 | implementacion |
| MEN-3 | MENOR | abierto | crates/tc2/src/fecha.rs:91 | plan |
| MEN-4 | MENOR | abierto | crates/tc2/src/git/rama.rs:255 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. Los ocho IDs de la tarea (4D-51 a 4D-58), MEN-4 de TASK-153 y la union de `leer_fichero` estan resueltos y comprobados en la rama (ver Reproduccion).

### MEN-1 — `es_sha` repite el predicado de `hash_valido`
`distribucion/src/lib.rs:213` (`hash_valido`: 64 en `0-9a-f`) y `:220` (`es_sha`: 40 o 64 en `0-9a-f`) llevan la misma comparacion `matches!(b, b'0'..=b'9' | b'a'..=b'f')`; `es_sha` es nueva en este diff, junto a la que ya estaba. Es la misma clase de copia que la tarea quita en `xtask`, a escala de una linea. Propuesta: un `es_hex_minuscula(&str)` privado del que cuelguen las dos, o `es_sha(t) = t.len() == 40 && es_hex(t) || hash_valido(t)`. No cambia comportamiento. Cobertura: el test `es_sha_admite_40_y_64_en_minusculas` y los de `hash_valido` ya existen.

### MEN-2 — `hoy()` repite el calculo de dias de `instante`
`tc2/src/fecha.rs:14`: `fecha_de_dias(i64::try_from(ahora() / 86_400).unwrap_or(0))` es la mitad inicial de `distribucion::fecha::instante` (`i64::try_from(segundos / 86_400).unwrap_or(0)`). Dos sitios con la misma conversion segundos a dias con `unwrap_or(0)`. Propuesta: `fecha_de_segundos(u64)` en `distribucion::fecha`, usada por `instante` y por `hoy`; o `instante(ahora())[..10]`. Sin cambio de comportamiento.

### MEN-3 — Nada prueba el desfase horario de `ms_de_iso` (+HH:MM / -HH:MM)
Mutante: `let signo = if z.starts_with('-') { -1 } else { 1 };` por `let signo = 1;` en `tc2/src/fecha.rs:49`. Resultado: `cargo test --workspace --no-fail-fast` entera en VERDE (454 en la lib de tc2, todos los binarios de integracion). El test movido (`ms_de_iso_rechaza_lo_que_no_es_fecha`, `:91`) solo comprueba rechazos y que hay `Some`, y el comentario del plan dice que se mueve «con sus asserts»: el hueco ya venia de `inventario`, pero la tarea anade un test propio nuevo para esta funcion y ahi cabia el caso. Propuesta: `assert_eq!(ms_de_iso("2026-01-01T01:00:00+01:00"), ms_de_iso("2026-01-01T00:00:00Z"))` y el simetrico con `-05:00`. El codigo es correcto (comprobado a mano), es solo red que falta.

### MEN-4 — Quedan dos copias de «leer texto, NotFound da vacio» (D4 anotada en la tarea)
`tc2/src/git/rama.rs:255` y `tc2/src/init/aplicar.rs:92`: `match std::fs::read_to_string(..) { Ok(t) => t, Err(NotFound) => String::new(), Err(e) => return Err(..) }`. La tarea lo deja como «Pendiente D4 (decision de la persona)» con otra semantica (texto estricto). Se documenta aqui porque ahora existe `lectura::si_existe` y las dos son la misma regla entre si; resolverlo pide `si_existe` mas `String::from_utf8` (o un `lectura::texto_o_vacio`), con su test de ilegible. No hay defecto de comportamiento.

## Regla 4D

- Duplicacion: MEN-1, MEN-2, MEN-4
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-3

## Alcance

Los 45 ficheros del diff de la peticion (todos `.rs`; casan `**/*.rs`). Sin `#[wasm_bindgen]` ni limite JS-WASM en el diff (el proyecto es CLI nativo; `distribucion` no tiene dependencias): sin llamadores TS/JS ni `.d.ts` que leer. No hay `unsafe` nuevo, ni `unwrap`/`expect`/`panic!` nuevos fuera de tests; el unico `unwrap_or(0)` de `ahora` esta documentado (reloj anterior a 1970 deja la cache por caducada). El build a `wasm32` no aplica (no hay objetivo wasm en el workspace).

## Reproduccion

- Clon: `git clone --branch fix/task-161-regla-4d-fecha-lectura-y-proceso` del repo local en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-161-r1\clon`, con `CARGO_TARGET_DIR=...\task-161-r1\target`. HEAD del clon = d1aec1a (el commit revisado e99731c mas la peticion).
- `cargo fmt --all --check`: sin diferencias. `cargo clippy --workspace --all-targets -- -D warnings`: limpio.
- Suite, una vez: `cargo test --workspace --no-fail-fast`, codigo de salida 0, 51 binarios, 916 pruebas pasan, 0 fallan, 13 ignoradas (coincide con lo anotado en la tarea).
- Comprobacion de candidatos 4D con `git grep` en el clon (src, tests, examples y xtask), copia de origen o `pub use`:
  - `ahora`/`instante`/`fecha_de_dias`/`dias_desde_epoca`/`dias_del_mes`: una sola definicion, en `distribucion::fecha`; `tc2::fecha` solo reexporta (`pub use`/`pub(crate) use`). Una sola lectura de `UNIX_EPOCH` de reloj (`distribucion/src/fecha.rs:10`); las otras tres (`progreso/mod.rs:109` mtime en segundos, `confianza/cierre.rs:214` mtime en nanosegundos, test de `progreso`) son marcas de fichero, otro concepto. `719_468` solo en `distribucion::fecha`.
  - `es_sha`: solo en `distribucion::es_sha`; `git/mod.rs` hace `pub(crate) use`; xtask ya no tiene `es_sha` ni `is_ascii_hexdigit`. (Quedan `is_ascii_hexdigit` solo en dos aserciones de `tests/`.)
  - `hoy`: una en `tc2::fecha`; `alta::hoy` ya no existe. `ms_de_iso`: una en `tc2::fecha`; `inventario::ms_de_iso` no existe. `identidad::ahora` y `app_github::ahora` ya no existen (`app_github` importa `crate::fecha::ahora`). Sin referencias colgando en docs ni comentarios fuera de `tareas/` y `docs/auditoria*`.
  - `leer_fichero`: `inventario`, `importar` y `plan` ya no la tienen; `lectura::fichero` solo la llama `fichero_o_uso`. `opcional` se apoya en `si_existe`.
  - `orden_de_shell`: una en `proceso.rs`; `ejecutar.rs` la llama por `crate::proceso::orden_de_shell`; `prueba::shell` la usa; `desinstalar/puertos.rs:248` queda aparte (solo Windows, excluido por el plan). `TC2_PRUEBA` no lo lee ningun codigo (`git grep`: solo `docs/auditoria-4d.md`).
  - `current_exe`: `version::ejecutable` e `ilegible`; los demas usos (`lib.rs:793`, `main.rs:22`, `instalacion.rs:202`) tienen otra semantica (sin informe de error).
  - Stdin con tope: solo `lectura::stdin_de_claude_code` (status line y hook) y `texto_acotado_lossy(stdin, TOPE_RUTAS)` para `--rutas -`; no queda `read_to_string` sobre stdin.
- Mutantes propios, sobre el clon (restaurado con `git checkout` tras cada uno; `git status` limpio):
  1. `dias_del_mes`: febrero bisiesto solo por `% 4` (`distribucion/src/fecha.rs`). ROJO: `fecha::tests::dias_desde_epoca_es_la_inversa_de_fecha_de_dias`.
  2. `signo` fijo a 1 en el desfase de `ms_de_iso` (`tc2/src/fecha.rs:49`). VERDE en toda la suite (lib de tc2 y los 51 binarios de integracion lanzados: ningun test lo cubre). Origen de MEN-3.
  3. `Motivo::NoUtf8` da `"no-se-lee"` en `fichero_o_uso` (`tc2/src/lectura.rs`). ROJO: `plan::tests::fichero_vacio_no_utf8_grande_y_ruta_saneada` (lib); las integraciones `importar`, `plan` y `aprobar` quedan verdes, asi que el unico guardian es ese unitario.
- Incidente de la revision: la primera tanda de mutantes se aplico por error (ruta relativa) sobre los tres ficheros del repo original, no sobre el clon. Se restauraron al instante con `git checkout -- <fichero>` (solo mi cambio de una linea por fichero; el repo original estaba limpio antes y despues, `git status` vacio). No se tocaron commits ni ramas.

## Revisado sin hallazgos

- `distribucion::fecha`: algoritmo de Hinnant identico al movido; `instante` y `fecha_de_dias` con era negativa (`div_euclid`/`rem_euclid`) y caso `-719_469`; `ahora` sin panic.
- `ms_de_iso` movida byte a byte desde `inventario` (mismo cuerpo, mismos asserts de rechazo), con orden de comprobacion de `mes` antes de `dias_del_mes` correcto.
- `lectura`: `si_existe` distingue ausente de ilegible (probado con una carpeta); `texto_acotado_lossy` respeta la frontera `tope`/`tope + 1`; `stdin_de_claude_code` da vacio si falla o pasa del tope, equivalente a lo anterior (un JSON truncado no se parseaba).
- `fichero_o_uso` y `TextosDeFichero`: salidas de `import` (`motivo=fichero-grande limite=N`) y `plan` (`motivo=grande` con tope y ruta) conservadas; no es diluvio (sustituye dos funciones casi iguales y tiene tres llamadas).
- `seleccion::orden`: `--rutas -` y `--rutas fichero` pasan por `texto_o_informe` con el mismo texto lossy y el mismo informe; el test nuevo compara ambas salidas completas.
- `version::ejecutable`/`ilegible`, `proceso::orden_de_shell` (rama `cfg(windows)` con `raw_arg` intacta) y `prueba::shell` (solo `cfg(test)`).
- `xtask`: el informe de verificacion usa `distribucion::fecha::{ahora, instante}` y `dist::es_sha`; el test de workflows prueba un pin en mayusculas.
- Visibilidad: `fecha_de_dias` es `pub(crate) use` en `tc2::fecha` y solo la usa `hoy` (estilo, no hallazgo).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/rama.rs` (:225-290), `crates/tc2/src/init/aplicar.rs` (:80-110), `crates/tc2/src/progreso/fichero.rs` (:210-225), `crates/tc2/src/inventario.rs` (:395-408), `crates/tc2/src/confianza/cierre.rs` (:200-225) y `crates/tc2/tests/comun/tareas.rs` (:25-50): para decidir si eran copias vivas de los patrones movidos («todos los usos, no solo los citados», Regla 4D). Solo `rama.rs` y `aplicar.rs` son una repeticion real (MEN-4); el resto son otro concepto.
- `crates/distribucion/Cargo.toml` y `crates/distribucion/src/lib.rs` fuera del diff (:200-225): `hash_valido`, base de MEN-1.
- `tareas/03-en-revision/TASK-161/revision/peticion-revision-1-rust-wasm-reviewer.md` (completa, para el diff y los candidatos 4D) y las skills `rust-wasm-reviewer` y `task-workflow/revision.md`.
