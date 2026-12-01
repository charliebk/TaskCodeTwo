# Informe de revision — TASK-088 (ronda 2)

- Commit revisado: 9bdd437175750744be0cc51babb384474d948020
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/progreso/lote.rs:107 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/estimacion/estimar.rs:554 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Resultado de la verificacion: los dos hallazgos de la ronda 1 quedan resueltos por el diff de la
correccion. No hay hallazgos nuevos CRITICO ni IMPORTANTE. Los MENOR que he visto van al final, en
«Notas», y no a la tabla.

### IMP-1 (duplicacion) — corregido

- Que se comprueba: `ProgresoLote::json` y `Progreso::json` usan ahora `json_de` (fichero.rs:110), y
  `lote::borrar` y `fichero::borrar` usan `quitar_si_existe` (fichero.rs:117). Buscar `to_vec(self)` y
  `remove_file` en `progreso/` deja una sola copia de cada. `fichero::borrar` conserva el orden
  (ruta y luego su anterior) y la tolerancia a `NotFound`.
- Reproduccion: no hay mutante propio de esta refactorizacion. Compilan el lib y clippy con
  `-D warnings`, y pasan los tests de `progreso` del lib.

### IMP-2 (test que no ve la regresion) — corregido

- Mutante (solo en el clon): semilla con el reloj, `let mut x = SEMILLA ^ (nanos_del_reloj | 1);` en
  `estimacion/estimar.rs`. Resultado: `t2_suma_remuestreada_determinista_y_no_suma_de_medianas` en
  rojo, con `left: Some(Rango { mediana: 9499.04, p80: 10624.37 })` frente a
  `right: Some(Rango { mediana: 9565.04, p80: 10667.63 })`. Con la semilla fija original, verde.
- El test ahora usa 20 listas de 10 valores distintos y comprueba `una.is_some()` antes de comparar.
  Esa forma sí distingue la semilla.

## Fallo nuevo que abre la correccion

Busqueda hecha sobre el delta (`crear-rama-lote`/`reservar`/`integrar`, `que_progreso`,
`integradas_con`, `con_no_escrito`, `tramo` y `hay_lote`):

- Diario obsoleto entre pasos: no hay fallo. Cada llamada de `tc2 lote` ejecuta un solo paso
  (`lote_en` llama a `paso()` una vez) y relee el diario al empezar (`Lote::nuevo`). Por eso
  `integradas_con` con `recien` no ve un diario desfasado dentro de la misma llamada.
- Ramas de `que_progreso`: `parar`, `final` y `fin` borran sin mirar el resultado; un paso no `ok` no
  escribe; `integrar` escribe con `recien`; un paso `ok` que no es de recuento escribe solo si falta
  el fichero. Coherente con el ADR. Cubierto por `que_progreso_tras_cada_paso` (no mutado).
- Condicion de antiguedad de `tramo` (`restante_actual.is_none() && ...`): mutante quitando
  `restante_actual.is_none() &&` en `progreso/lote.rs`. Resultado: `t1_tarea_3_de_5_con_faltan_apartadas_y_fin`
  en rojo. La condicion nueva queda cubierta.

## Regla 4D

- Duplicacion: cumple. `json_de` y `quitar_si_existe` tienen una sola copia en `progreso/`.
  `integradas_con` no repite `integradas_en`, que ya usa `ids_integradas`. Los homonimos `json_de` de
  `inventario.rs:299` y `tests/progreso.rs:635` hacen cosas distintas (leer JSON de configuracion y
  construir un JSON de prueba): no son duplicacion.
- Desviacion: cumple. No hay firmas `#[wasm_bindgen]` y el cambio se ciñe a la correccion.
- Diluvio: cumple.
- Disfraz: cumple. El test de IMP-2 falla con semilla de reloj, y el de `tramo` falla sin la condicion
  de antiguedad.

## Alcance

- Delta revisado: `84e93d49..9bdd4371`, solo en `crates/`. Ficheros que casan con los patrones:
  `estimacion/estimar.rs`, `lote/diario.rs`, `lote/mod.rs`, `progreso/fichero.rs`, `progreso/lote.rs` y
  `progreso/mod.rs`.
- El commit `edc30cd5` que apunta la peticion solo anade peticiones e informes de revision; no toca
  codigo.
- Limite JS-WASM: no aplica. Es un CLI nativo sin `#[wasm_bindgen]` y sin cambios de contrato exportado.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-088-r2-rust` (borrado al terminar), rama
  `feature/task-088-f4-9-progreso-del-lote-en-el-terminal`. El HEAD del clon es `edc30cd5`, cuyo codigo
  es igual al de `9bdd4371`. `CARGO_TARGET_DIR` dentro del clon.
- `cargo test -p tc2 --lib --locked -- progreso estimacion lote`: 62 ok, 0 fallos, 1 ignorado.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos.
- `cargo fmt --check`: limpio.
- No ejecutado, por instruccion: `--test lote` y la suite completa del workspace. La verificacion
  cubre el lib filtrado. La ronda 1 registro `--test lote` con 3 ok; no lo he repetido.
- Mutantes (solo en el clon, restaurados, `git status` limpio): semilla con reloj en `estimar.rs`
  (T2 en rojo) y condicion de antiguedad en `progreso/lote.rs` (t1 en rojo).
- wasm32: no aplica.

## Revisado sin hallazgos

- `suma_remuestreada` con la semilla fija y el test T2 reescrito.
- `json_de`, `quitar_si_existe` y `borrar` de `fichero` y de `lote`.
- `que_progreso`, `integradas_con`, `con_no_escrito` y `hay_lote` en la orquestacion de `lote`.
- `tramo` con la tarea en curso viva.

## Notas (MENOR, no abren ronda; fuera de la tabla)

- `hay_lote` devuelve `false` tanto si el fichero no existe como si no es valido. En ese caso cada
  paso `ok` reescribe el progreso (una lectura O(N) del historico) hasta que el fichero queda bien. Se
  corrige solo; es coste extra, no fallo.
- Con la tarea en curso viva, `tramo` tambien oculta el aviso de antiguedad del `fin`, cuya suma
  remuestreada es de la ronda de calculo. Es correcto mientras el historico solo cambie al integrar,
  que reescribe el progreso. Deja de valer con lotes en paralelo (F9-4), donde otro lote puede
  integrar sin tocar este fichero. Conviene anotarlo en el ADR o en F9-4.
- La linea de la cabecera de `lote/mod.rs` (hacia la linea 161) supera las 100 columnas. `rustfmt` no
  la reajusta y no afecta a nada.
- Los comentarios «MEN-2 de la ronda 1» de `progreso/lote.rs` citan el MEN-2 del revisor de calidad
  (`informe-revision-1-code-quality-reviewer.md`), no un hallazgo de este informe. Solo es ambiguo.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/inventario.rs` (linea 299, `json_de`): para descartar el homonimo de la Regla 4D.
- `crates/tc2/tests/progreso.rs` (linea 635, `json_de`): ídem.
