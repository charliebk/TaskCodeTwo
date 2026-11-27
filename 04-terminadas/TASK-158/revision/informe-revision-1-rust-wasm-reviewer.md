# Informe de revision — TASK-158 (ronda 1)

- Commit revisado: a4858af31eb826271843c220c7c81ada737e8afe
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/identidad.rs:647 | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/src/git/prueba.rs:41 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMPORTANTE-1 — Quedan copias literales de `estado::prueba::cuenta` en los tests unitarios
- Donde: crates/tc2/src/identidad.rs:647 (tambien :713, :749 y :811) y crates/tc2/src/ciclo/mod.rs:381.
- Que pasa: la tarea crea `estado::prueba::cuenta(id, login)` (Cuenta de GitHub con ese id y login) y sustituye
  copias suyas en plan/aprobar.rs y plan/mod.rs, pero deja la misma construccion a mano en `identidad.rs`
  (`Cuenta { proveedor: GitHub|gh, id: 7, login: "ana".to_owned() }` en `la_cache_vive_en_la_carpeta_propia`,
  `bot_nunca_asignado_y_sin_tty_es_agente` y `cache_vigencia_y_rechazos`; el closure `cuenta` de
  `cache_con_tope_y_login_con_longitud_maxima`) y en `ciclo/mod.rs::persona`, que es `Quien::Persona(cuenta(id, login))`
  con `Cuenta`/`Proveedor` importados solo para eso. `identidad.rs` ya importa `git::prueba` en esta rama, asi que
  el cambio es una linea por sitio.
- Reproduccion: `git grep -n -A3 'Cuenta {$' -- crates/tc2/src` da esos 5 sitios (los de produccion de identidad.rs:174 y :241
  no cuentan). Cuerpo identico al de `estado::prueba::cuenta` (estado/prueba.rs:25). La autorrevision declara
  «usos buscados» pero la busqueda de `fn ana()`/`const AHORA` no cubre esta forma.
- Impacto: duplicacion real del soporte que la propia tarea centraliza (Regla 4D); un cambio de la cuenta de prueba
  (p. ej. otro proveedor por defecto) obligaria a tocar 5 sitios mas.
- Sugerencia: usar `estado::prueba::cuenta` en identidad.rs (con `proveedor` distinto en :713/:749 si `gh` no es GitHub,
  anotarlo) y `Quien::Persona(cuenta(id, login))` en ciclo/mod.rs; quitar los imports que sobren.

### MENOR-1 — `carpeta()` promete «vacia» pero ignora el error al limpiar lo que quedaba
- Donde: crates/tc2/src/git/prueba.rs:41
- Que pasa: `let _ = std::fs::remove_dir_all(&ruta);` traga cualquier error (no solo `NotFound`); si no se puede borrar
  un resto de otra ejecucion con el mismo pid, `create_dir_all` tiene exito sobre la carpeta existente y se devuelve
  `Ok` con la carpeta sucia, contra su doc («Crea vacia ... borrando lo que quedara»). El test nuevo solo cubre el caso feliz.
- Reproduccion: test temporal en el clon: crear `tc2-tests/scratch-<pid>/resto`, abrirlo con `share_mode(0)` y llamar a
  `carpeta("scratch")`: devuelve `Ok` y la carpeta tiene 1 entrada (`carpeta() devolvio Ok con 1 sobrantes`). Revertido.
  Mismo comportamiento que los helpers que sustituye (no es regresion); caso raro (reutilizacion de pid con restos bloqueados).
- Impacto: un test podria ver restos ajenos; fallo raro y local de pruebas.
- Sugerencia: devolver el error si `remove_dir_all` falla con algo distinto de `NotFound`. Se puede aceptar con motivo.

## Regla 4D

- Duplicacion: IMP-1
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Alcance

34 ficheros `.rs` del diff (todos casan con `**/*.rs`); sin Cargo.toml ni lock. Limite JS-WASM: no hay `#[wasm_bindgen]` ni cambio de firma
exportada; el unico cambio fuera de `#[cfg(test)]` es `extern crate self as tc2;` en lib.rs, que es `#[cfg(test)]` tambien.

## Reproduccion

- Clon de la rama en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-158-r1\clon`, `CARGO_TARGET_DIR` propio. HEAD del clon 9ac4a5f
  (solo anade ficheros de `tareas/` sobre el commit revisado a4858af; el codigo es el mismo).
- `cargo fmt --all --check`: limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos.
- Suite: `cargo test --workspace --no-fail-fast`, una vez: 51 binarios, **895 en verde, 0 fallos, 13 ignorados** (lib: 453 y 2 ignorados). Coincide con lo anotado en la tarea.
- No se compila a `wasm32` (solo tests; el crate es CLI nativo).
- Mutantes propios (cada uno restaurado, `git status` limpio):
  - M1: `estado::prueba::AHORA` +1 dia: ROJO (varios tests de ciclo/toma/plan comparan fecha y fila).
  - M2: `estado::prueba::md` ignora `extra.plan_aprobado`: ROJO (451 verde, 2 rojos, `md_de_partida` y un test de liberar).
  - M3: `Doble::merge_pr` delega en `leer_permisos_ci` en `tests/comun/plataforma.rs`: ROJO (`un_doble_vacio_no_admite_merge_pr`).
  - M4: test temporal de `carpeta()` con resto bloqueado: rojo, origen de MEN-1.
- Comprobado: el doble comun es identico, salvo `#![allow]` y comentarios, a la copia unitaria borrada (diff contra develop); `ciclo/prueba.rs` solo
  existia en la base, sus candidatos «100 %» (`cuenta`, `fila`, `md_de_partida`) son el fichero movido, no duplicados reales.
  `git grep`: ningun uso de `ciclo::prueba`, una sola `struct Carpeta`, `sin_catalogo`, `AHORA = 1_794_910_830` y `fn ana()` en src.
  `git/estado.rs::Temporal` y `descarga.rs::Temporal` son produccion/fichero, no el patron. `repo`/`Repo`/`nueva`/`drop`/`as_ref` son homonimos, no copias.

## Revisado sin hallazgos

- 4D-29 (plataforma/prueba.rs, lib.rs, tests/comun/plataforma.rs): `#[path]` + alias `extern crate self`, compila en lib y en integracion; Desviacion minima y documentada.
- 4D-30: nombres pasados a `carpeta` sin colisiones entre tests (comprobados todos); `Drop` limpia tambien con fallo; `AsRef<Path>` necesario para `read_dir(&d)`.
- Desviaciones del plan (git/estado.rs, actualizar_cli.rs, `cuenta` movida con todo `ciclo::prueba`) justificadas y dentro del tema.
- Disfraz: `md_de_partida` movido sigue en rojo con mutante (M2); sin tests que descarten resultado.

## Nota (fuera de esta tarea)

Las copias del soporte en el crate de integracion (`tests/actualizar_cli.rs` `Carpeta`, `tests/comun/ops.rs` `sin_catalogo`,
`tests/revision.rs` `ana`) y `tests/comun/remoto.rs:233` `cuenta` estan asignadas a las olas 9 y 10 (TASK-159 y TASK-160); no se abren aqui.

## Lecturas fuera del contexto permitido

- crates/tc2/src/git/estado.rs (Temporal, :195-225) y crates/tc2/src/descarga.rs (:436-456): comprobar que no son el patron de carpeta temporal.
- crates/tc2/src/ciclo/liberar.rs (`persona`, :392-400): descartar otra copia de `cuenta`.
- origin/develop:crates/tc2/src/plataforma/prueba.rs: comparar la copia unitaria borrada con el fichero comun.

## Respuesta a la ronda 1 (orquestador)

- IMP-1 corregido en 8565895: las cuatro construcciones de identidad.rs (647, 713, 749 y el cierre de 811) y la de ciclo/mod.rs:381 usan `estado::prueba::cuenta`; `git grep "Cuenta {"` en crates/tc2/src solo deja la definicion del tipo, el ayudante y dos construcciones de produccion (identidad.rs:174 y :241).
- MEN-1 aceptado: `carpeta()` conserva el `let _ = remove_dir_all` de los ayudantes que sustituye (no es regresion); un fallo al limpiar no rompe un test y el borrado lo repite el Drop.
