# Informe de revision — TASK-093a (ronda 1)

- Commit revisado: b3cb5637f08a96d68ec2f7dadd0f91086cc6a62b
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio en f24f0154, ya borrado)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | IMPORTANTE | corregido (9db144d9) | crates/tc2/src/desinstalar/mod.rs:485 | implementacion |
| H2 | MENOR | corregido (bd25cd32) | crates/tc2/src/desinstalar/taskcode.rs:540 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### H1 — El despacho de `Efecto::FicheroSi` en `aplicar` no lo cubre ningun test

La garantia de la decision 10 (no borrar un fichero cuyos bytes cambiaron tras el plan) solo la prueba `fichero_si_no_borra_lo_cambiado`, que llama directo a `borrar_si`; ningun test de integracion cambia bytes entre plan y aplicacion. Mutacion en `desinstalar/mod.rs:485`: `Efecto::FicheroSi { ruta, hash } => borrar_si(ruta, hash)` pasa a `Efecto::FicheroSi { ruta, hash: _ } => no_existe(std::fs::remove_file(ruta))` (es decir, `Fichero`): `cargo test -p tc2 --lib -- desinstalar` 13/13 y `cargo test -p tc2 --test desinstalar` 27/27 en verde; el mutante sobrevive. Falta un test que construya un plan con `FicheroSi`, cambie los bytes y llame a `desinstalar`/`aplicar`, y compruebe que el fichero sigue y sale `Resultado::Error` con `FALLO_AL_APLICAR`.

### H2 — Fichero de `.git/taskcode/` no comparado por el informe: diagnostico impreciso

Rama `(None, _)` de `git_taskcode` (taskcode.rs:568-578): solo alcanzable si `evaluar` y `recorrer_git_taskcode` ven ficheros distintos (fichero creado entre medias, o ruta no UTF-8 convertida con perdida). Usa `CAMBIADO_TRAS_MIGRAR`; con una ruta no UTF-8 que se cruce con otra, `find` por `ruta` toma la primera y `FicheroSi` aborta con el plan a medias. Por lectura, sin reproducir; en Windows practicamente imposible. `EntradaLocal.utf8` se calcula y no se usa.

### Reproduccion

- `cargo test -p tc2 --lib -- desinstalar migrar`: 75 passed. `cargo test -p tc2 --test desinstalar`: 27 passed. `cargo test -p tc2 --test actualizar_proyecto`: 46 passed. `cargo fmt --check` limpio.
- Mutaciones: `FicheroSi` como `Fichero` sobrevive (H1); puerta `Ok(x) => x` muerta por `informe_no_verde_rechaza_sin_tocar_nada`; `.con("locales", r.cambiados.len())` muerta por 3 tests de `actualizar_proyecto`.
- Sin hallazgos: `leer_opciones`, `recorrer_git_taskcode`, `DUENO_TASKCODE`, hash de los bytes comparados, plan sin tocar rama de estado, `develop` ni config.

Resolucion: H1 con `fichero_si_cambiado_al_aplicar_es_error` (9db144d9; el mutante `FicheroSi` como `Fichero` lo pone rojo). H2 con el motivo propio `no-esta-en-el-legado` (bd25cd32).

## Regla 4D

- Duplicacion: cumple (candidatos por nombre falsos positivos; el recorrido queda en un solo sitio)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: H1 (test unitario que no cubre el despacho del efecto)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/migrar/legado.rs` (`al_legado` y fila 77); `crates/tc2/src/migrar.rs` (`origen`); lista de tests de `tests/desinstalar.rs`.
