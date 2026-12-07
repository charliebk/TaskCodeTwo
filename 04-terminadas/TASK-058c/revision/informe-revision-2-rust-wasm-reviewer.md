# Informe de revision — TASK-058c (ronda 2)

- Commit revisado: 45f8c75eb986adb08d0f974db475128bd7f5abe9
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:328-376 (`ci_de_proyecto`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Hallazgos nuevos: ninguno (ni CRITICO, ni IMPORTANTE, ni MENOR).

### Verificacion de la ronda 1

- IMP-1 (ramas compartidas): corregido. Cada rama se lee una vez (`leidas: BTreeMap<&str, LecturaRama>`) y sus lineas entran una vez en `lineas_repo`. Con el mutante M1 (leer por tarea) `rama_compartida_se_lee_una_vez` se pone en rojo.
- MEN-1 (repo con 0 sin dato): corregido. El repo queda en `None` si ninguna tarea tiene PR o si alguna lectura falla, y `sin_leer` se rellena con cualquier fallo parcial. Lo cubre `repo_sin_dato_si_no_hay_pr_o_falla_una_rama` (rojo con M2).
- MEN-2 (sin test de la orquestacion): corregido. La logica se extrajo a `ci_de_proyecto`, que recibe un cierre `FnMut(&str) -> Paso<...>` y se prueba con un doble.

Fallo que abre la correccion: no se encuentra. La deduplicacion no altera el conteo por tarea (cada tarea del lote recibe el PR y conteo del lote); el repo ya no suma lineas de lecturas fallidas; `rama: None` no cuenta como fallo ni abre lectura.

### Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-058c-r2`, checkout de 45f8c75e, `CARGO_TARGET_DIR` propio; borrado al terminar, sin cargo en marcha.
- `cargo test -p tc2 --lib metricas --locked`: 29 pasan. `--test metricas`: 5; `--test plataforma`: 11.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings` y `cargo fmt --check -p tc2`: limpios.
- Suite completa y wasm32: no ejecutados (alcance acotado; el diff no toca `#[wasm_bindgen]` ni dependencias).
- Mutantes en el clon: M1 (clave de `leidas` = id de tarea) detectado por `rama_compartida_se_lee_una_vez`; M2 (`!fallo && con_pr` -> `con_pr`) detectado por `repo_sin_dato_si_no_hay_pr_o_falla_una_rama`.

### Revisado sin hallazgos

- Conteo por tarea (`unzip` de `lectura.flatten()`) correcto sin rama, sin PR y con PR con y sin fallo.
- `repetidas` sobre el agregado del repo: solo `ejecutada` por par `(arbol, perfil)`; lineas de rama compartida una vez.
- Sin `unwrap`/`panic` nuevos en produccion.

### Notas (no son hallazgos)

- Con PR pero sin resumenes (`Some((pr, vec![]))`) repo y tarea muestran 0; coherente, no verificado contra `plataforma/github.rs`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/metricas/ci.rs` (lineas 72-87): entender `lineas_de_resumen` y `repetidas`.
- `crates/tc2/src/plataforma/mod.rs` y `plataforma/github.rs`: solo Grep para localizar `verificacion_de_rama`.
