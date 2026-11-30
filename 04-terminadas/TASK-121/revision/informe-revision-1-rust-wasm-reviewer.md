# Informe de revision — TASK-121 (ronda 1)

- Commit revisado: efbc7f8e977df0adb9066295d37fe0eca23a63bd
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos. Veredicto propuesto: aprobada.

## Regla 4D

- Duplicacion: cumple. Los tres candidatos son falsos positivos (ver abajo).
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: cumple.

### Candidatos 4D

- `leer` (estado/tareas.rs:229) ~ `leer` (toma/mod.rs:229), 100 %: no es duplicacion de produccion. El de `tareas.rs` es el metodo `Estado::leer` del doble de test `BlobPerdido` (dentro de `mod tests`), que delega en `EnMemoria`; el de `toma/mod.rs` es el de `SinHistorico`, un envoltorio de produccion con otro cometido (oculta `rutas`). Ambos son implementaciones obligadas del trait `Estado` que delegan en otro estado; no hay logica que unificar.
- `leidas` (estado/tareas.rs:36) ~ `leidas` (doctor/plataforma.rs:314) y `Leida`/`Leida1`: solo coincide el nombre. `leidas` es la funcion unica que empareja ruta y lectura; antes la misma logica estaba repetida en `tareas` y en `situacion::calcular`, y ahora `situacion` la reutiliza (el diff reduce duplicacion).
- `en_curso_en_ciclo_sale_en_marcha` (grafo.rs:606) ~ `dependencia_descartada_bloquea_y_avisa` / `id_repetido_avisa`: parecido solo de forma entre tests de grafo con constructor `n(...)`; cada uno ejerce una regla distinta. Es un boilerplate de datos de prueba aceptable.
- `rutas` (estado/tareas.rs:223): metodo del trait del mismo doble de test; mismo caso que `leer`.

## Alcance

Ficheros del diff que casan con los patrones: `estado/mod.rs`, `estado/tareas.rs`, `grafo.rs`, `roadmap/zona.rs`, `siguiente.rs`, `situacion.rs`. Limite JS-WASM: sin cambios de firma exportada con `#[wasm_bindgen]` ni de tipos que lo cruzan; solo se anade `estado::leidas` como `pub` del crate nativo (el crate `tc2`).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-121-r1\repo`, rama `fix/task-121-...`, `CARGO_TARGET_DIR` propio.
- `cargo test --locked -p tc2 --lib` (linea base con el diff): 496 passed, 0 failed, 2 ignored. Subconjunto de lo nuevo (`estado::tareas`, `grafo::`, `situacion::`, `siguiente::`, `roadmap::zona`): 33 passed.
- `cargo fmt --check`: limpio. `cargo clippy --all-targets --locked -p tc2 -- -D warnings`: sin avisos.
- No se compilo a `wasm32`: el diff no toca codigo del limite.
- Mutaciones sobre lo nuevo (restaurado cada fichero con fecha nueva):
  1. `zona.rs`: `dentro = false` vuelve a `break` -> rojo `grafo::tests::del_roadmap_tolera_fin_suelto_y_suma_zonas`.
  2. `grafo.rs`: quitar `.chain(&o.atascadas)` -> rojo `grafo::tests::en_curso_en_ciclo_sale_en_marcha` y `siguiente::tests::en_curso_en_ciclo_sale_en_marcha_y_en_ciclos`.
  3. `situacion.rs`: sustituir `id_de_carpeta` por el nombre de carpeta tal cual -> rojo `situacion::tests::ilegible_en_minusculas_casa_con_su_dependiente`.
  4. `estado/tareas.rs`: volver a saltar los `None` en `leidas` -> rojo `blob_ilegible_es_error` y `blob_ilegible_sale_en_ilegibles_de_la_situacion`.
  5. (Informativa) cambiar el texto del error `"no se pudo leer el fichero"` -> sigue verde: ningun test fija el mensaje; es cosmetico y no se reporta.
- Llamadores de `estado::tareas` que ahora pueden recibir `Err` por blob ilegible (leidos uno a uno, no solo el implementador):
  - `alta.rs:427` (`de_formato2` descarta `Err`; `historico` descarta `Err`): sin cambio de comportamiento.
  - `estimacion/mod.rs:147` y `:250`, `progreso/mod.rs:252`, `toma/mod.rs:241`, `toma/operacion.rs:216` (`solape::en_curso` solo sobre `Ok`): sin cambio; `Err` se salta como antes que el `None`.
  - `doctor/estado.rs:78` y `doctor/recursos.rs:135`: usan `Ok(leidas)` del resultado externo; las entradas `Err` se saltan (el recuento de ilegibles lo da `situacion`, que ahora si cuenta el blob perdido).
  - `importar/mod.rs:144`: ya rechaza con `tarea-ilegible` cuando una ruta con numero es `Err` (TASK-120); ahora tambien cubre el blob perdido: fallo cerrado deseable.
  - `plan/aprobar.rs:380`: `del_hito` devuelve `None` para `Err` y marca `ilegible`: un blob perdido ahora impide aprobar el hito, fallo cerrado coherente con MEN-1 del propio comentario.
  - Ninguno panica ni cambia un resultado correcto; solo los dos ultimos pasan a fallar cerrado, que es la intencion del cambio.
- `interior_tolerante` tiene un unico consumidor (`Hitos::del_roadmap`); `interior_tolerante_como_antes` sigue verde.

## Revisado sin hallazgos

- `leidas`: orden y longitud conservados (`zip` de dos vectores de igual longitud por construccion de `leer_varios`); sin `unwrap`/`expect`.
- `situacion::calcular`: `rutas.pop()` previo y `id_de_carpeta` siempre `Some` para rutas de `es_tarea_md`; el `unwrap_or(ruta)` es codigo inalcanzable pero inocuo.
- `en_marcha`: las `atascadas` se anaden detras de las del orden sin duplicados (`orden` y `atascadas` son disjuntos).
- El test C5 (`descartada_por_etiqueta_y_terminada_bloquea`) fija comportamiento ya existente (sin cambio de codigo): documentacion de una diferencia conocida, aceptable.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/toma/mod.rs:222-245`, para decidir el candidato 4D de `leer` y revisar `en_curso_de`.
- `crates/tc2/src/tarea/modelo.rs:131` (`id_de_carpeta`), para la regla del ID en minusculas.
- `crates/tc2/src/{alta,estimacion/mod,estimacion/historico,importar/mod,plan/aprobar,progreso/mod,toma/operacion,doctor/estado,doctor/recursos}.rs` (solo los llamadores de `estado::tareas`), por la peticion expresa de comprobar el efecto de los nuevos `Err`.
