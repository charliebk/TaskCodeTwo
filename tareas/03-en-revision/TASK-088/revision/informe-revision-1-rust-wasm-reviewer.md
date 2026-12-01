# Informe de revision — TASK-088 (ronda 1)

- Commit revisado: 84e93d490ef3a6f0cf99f447ffbeb890ac9d22e0
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/progreso/lote.rs:107 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/estimacion/estimar.rs:554 | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/src/lote/mod.rs:323 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**IMP-1 (duplicacion).** `ProgresoLote::json` (lote.rs:107) es, linea por linea, `Progreso::json` (fichero.rs:102): `serde_json::to_vec(self).unwrap_or_default()` + `push(b'\n')`. Es la misma decision (como se serializa un fichero de progreso) escrita dos veces. Lo mismo, a menor escala, `lote::borrar` (lote.rs:277) y `fichero::borrar` (fichero.rs:214): el mismo `remove_file` que tolera `NotFound`. Arreglo: una funcion generica `json_con_salto<T: Serialize>(&T) -> Vec<u8>` (o un metodo comun) y un `quitar_si_existe(&Path)`, usados por los dos.

**IMP-2 (test que no ve la regresion).** T2 afirma "determinista" con `assert_eq!(suma_remuestreada(&listas, VUELTAS), suma_remuestreada(&listas, VUELTAS))` sobre `[[10,20,30],[5,50]]`, que solo tiene 6 sumas posibles: con 4000 vueltas mediana y p80 salen iguales con cualquier semilla. Mutacion: semilla `SEMILLA ^ nanos_del_reloj` -> los 35 tests de `progreso` y `estimacion::estimar` siguen verdes. El plan pedia que la semilla aleatoria pusiera rojo T2 y no lo hace. Arreglo: comparar con listas de muchos valores distintos (p. ej. 8 listas de 40 valores no multiplos entre si) o fijar el valor esperado exacto.

**MEN-1 (plan).** `con_progreso` reescribe tambien tras `reservar` (lote/mod.rs:323), pero reservar no cambia ningun recuento (tras `integrar` ya consta la siguiente como actual). Mutacion: quitar `reservar` de esa lista -> el E2E `lote_de_cinco_termina_con_un_pr` (T3) sigue verde. Cuesta un historico O(N) (todos los `tarea.md` + `git log`) por tarea sin cambiar lo que se ve; solo refresca `calculada`. Aceptable dejarlo; si se corrige, basta quitar `reservar` y ajustar el comentario del modulo.

## Regla 4D

- Duplicacion: IMP-1. Candidatos del aviso evaluados: `json` y `borrar` = IMP-1; `ids` (test, 4 lineas), `escribir_lote_en`/`quitar_lote` (envoltorios finos paralelos a `escribir_en`/`quitar`), `punto`/`con_antiguedad_de` (extraccion, no copia: `lo_que_falta` y `con_antiguedad` los usan), `nombre_valido`, `valido`, `leer`, `calcular`, `tramo`: nombres iguales, cuerpos distintos, sin hallazgo. La extraccion `historico_de` elimina una duplicacion existente (verificado: `estimacion::leer` y `progreso::refrescar` ya la usan). Una cosa menor sin hallazgo propio: la lista de ids integradas del diario en `Lote::escribir_progreso` repite la expresion de `diario::integradas_en` (diario.rs:173).
- Desviacion: cumple (no se toca ninguna firma `#[wasm_bindgen]`; no hay).
- Diluvio: cumple.
- Disfraz: cumple (los tests comprueban cadenas y recuentos exactos; ver IMP-2 solo para la propiedad de determinismo).

## Alcance

Ficheros del diff que casan: estimacion/estimar.rs, estimacion/mod.rs, lote/mod.rs, progreso/{fichero,linea,lote,mod}.rs, tests/lote.rs. Limite JS-WASM: no hay `wasm_bindgen` en el diff ni en estos modulos (CLI nativo); sin cambios de contrato exportado. `Rango` gana `Serialize/Deserialize`: no cruza ningun limite.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-088-r1-rust`, rama `feature/task-088-f4-9-progreso-del-lote-en-el-terminal`, `CARGO_TARGET_DIR` dentro del clon.
- `cargo test -p tc2 --lib -- progreso estimacion lote`: 60 ok, 0 fallos. `cargo test -p tc2 --test lote`: 3 ok (279 s). `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos. `cargo fmt --check`: limpio. No se compilo a wasm32 (el crate es CLI nativo; no aplica).
- Mutaciones (solo en el clon), resultado: 
  - T1: `faltan` sin restar integradas -> rojo (t1); quitar `p80 corto` -> rojo (t1).
  - T2: devolver suma de medianas -> rojo (t2); semilla con reloj -> VERDE (IMP-2).
  - T3 (E2E): no borrar en `final` -> rojo; no escribir en `reservar` -> verde (MEN-1).
  - T4: `linea_en` ignora el fichero del lote -> rojo (t4 y t5).
  - T6: quitar validacion de nombre -> rojo; quitar `sanear` del nombre -> rojo; quitar la comprobacion de `version` -> rojo.
  - Extra: `mas_reciente` con `min_by_key` en vez de `max_by_key` -> verde (solo se prueba con un fichero; los lotes en paralelo son F9-4, no se reporta).
- Panics/numerica: sin `unwrap`/indexado sobre entrada en el diff; `rango_valido` rechaza NaN/infinitos/negativos al leer y al escribir; `minutos()` satura no finitos a 0 y los `saturating_*` evitan desbordes en la hora; el modulo del xorshift sobre `n` solo tiene sesgo despreciable.

## Revisado sin hallazgos

- `suma_remuestreada` (xorshift64, semilla no nula, `None` sin listas o sin vueltas), `fin`/`tramo` (cota `≥` con sin-estimar o tarea desbordada, antiguedad pasados 45 min, reloj atrasado no rompe).
- Validacion y saneado de lo leido (`valido`, `leer` con tope, nombre con ANSI/bidi), escritura atomica y borrado idempotente.
- Orquestacion en `lote_en`/`con_progreso`: escribe tras `crear-rama-lote`/`integrar`, borra en `parar`/`final`/`fin`, y `progreso=no-escrito` sin cortar el paso.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/lote/diario.rs` (`integradas`, `integradas_en`): para comprobar de donde salen las integradas y la duplicacion de la lista de ids.
- `crates/tc2/src/estimacion/forma.rs` (`minutos`): para el tratamiento de valores no finitos en la hora de fin.
- `crates/tc2/src/escritura.rs`: para confirmar que `atomica` es el unico punto de escritura.
- `tareas/03-en-revision/TASK-088/planificacion/plan-final.md`: es el plan (contexto permitido), citado por T1-T6.
