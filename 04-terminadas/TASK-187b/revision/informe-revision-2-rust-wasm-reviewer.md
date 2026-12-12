# Informe de revision — TASK-187b (ronda 2)

- Commit revisado: af3100ee2f79e1f30872d79192156fc1b2174f67
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar.rs:777 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/migrar.rs:768 | implementacion |

Ningun hallazgo nuevo. Ni CRITICO ni IMPORTANTE, y la correccion no abre ningun fallo en el lado Rust.

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — `--plan` sobre un proyecto ya en formato 2 — corregido

El test `plan_ya_migrado_no_mira_el_hash` (migrar.rs:777) fija el comportamiento: `sin-cambios formato=2 plan=<hash del plan vacio>`, sin lineas de causas. Mutante: quitar la rama `if plan.ya_migrado` de `orden_plan` -> el test pasa a rojo (`panicked at migrar.rs:783`). Es decir, la rama tiene red.

### MEN-2 — `es_hash` sin comprobar hexadecimal — corregido

`forma_del_hash` (migrar.rs:768) incluye `"z".repeat(64)` y `"...g"` entre los malos. Mutante `es_hash` sin `is_ascii_hexdigit` -> `forma_del_hash` rojo (`panicked at migrar.rs:768`). Antes sobrevivia.

## Verificacion de las correcciones de la ronda 1

- IMP-1 (tests de `plan_sin_escribir`, ignorados fuera de `tareas/`): el hallazgo no era de mi dominio y solo se verifica que el cambio de tests es correcto. Los tests de `actualizar_proyecto` pasan en verde.
- MEN-3 (`--plan` fuera de repo): la guarda `localizar_principal` + `renombrado(NOMBRE)` antes de `es_worktree_enlazado` produce `motivo=no-es-repo`. Mutante: quitar la guarda -> `plan_distinto_y_plan_valido_sin_escribir` rojo (`actualizar_proyecto.rs:878`).
- Hash en mayusculas: `leer_opciones` pasa el hash a minusculas. Mutante: quitar `to_ascii_lowercase` -> `plan_distinto_y_plan_valido_sin_escribir` rojo (`actualizar_proyecto.rs:837`).
- Carpeta nueva fichero a fichero (`carpeta-nueva`): test anadido en `precondiciones_bloquean_y_se_nombran`; pasa en verde.

## Regla 4D

- Duplicacion: cumple. La guarda de `--plan` llama a `localizar_principal` y `planificar` lo vuelve a llamar; es una llamada git repetida, no logica copiada.
- Desviacion: cumple. Sin cambios de firma publica ni `#[wasm_bindgen]`.
- Diluvio: cumple. Solo tests y una guarda de dos lineas.
- Disfraz: cumple. Los tests nuevos comparan salida y codigo de salida; no descartan el resultado.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/rama.rs` (`localizar_principal`): para juzgar el error que produce fuera de un repo (`no-es-repo`) y que la guarda nueva lo recoge igual que `--simular`.
- `crates/tc2/src/migrar/aplicar.rs` (`validar`, `causas`): para el orden de rechazos en `orden_plan`, que es el que fijan los tests de MEN-1 y MEN-2. Pertenece al dominio de la ronda 1 (`migrar/aplicar.rs`), no a la lista de contexto de esta peticion.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-187b-r2-rust`, rama `feature/task-187-transaccion-vuelta-atras-y-reanudacion-d`. El HEAD del clon es af9ac302 (solo cambia `tareas/`); el codigo es el de af3100ee. El diff de `crates` es el mismo que el de la peticion (89 insertados, 9 borrados).
- `cargo test -p tc2 --lib -- migrar` -> 20 passed, 0 failed. Entre ellos, `migrar::tests::forma_del_hash` y `migrar::tests::plan_ya_migrado_no_mira_el_hash` ejecutados por nombre, ok.
- `cargo test -p tc2 --test actualizar_proyecto` -> 14 passed, 0 failed.
- `cargo clippy -p tc2 --all-targets -- -D warnings` -> sin avisos.
- Mutantes (cada uno restaurado con `git checkout` en el clon; rojo = algun test falla):

| Mutante | Resultado |
|---|---|
| quitar la guarda `localizar_principal` de `--plan` (MEN-3) | rojo (`plan_distinto_y_plan_valido_sin_escribir`) |
| quitar `to_ascii_lowercase` del hash (mayusculas) | rojo (`plan_distinto_y_plan_valido_sin_escribir`) |
| `es_hash` sin `is_ascii_hexdigit` (MEN-2) | rojo (`forma_del_hash`) |
| quitar la rama `ya_migrado` de `orden_plan` (MEN-1) | rojo (`plan_ya_migrado_no_mira_el_hash`) |

El clon quedo sin cambios tras las mutaciones (`git status` limpio). No se ha ejecutado `cargo build --target wasm32-unknown-unknown` ni `cargo fmt --check`: la correccion no toca nada que cruce el limite JS-WASM.

## Revisado sin hallazgos

- Parseo de `--plan`: el hash en mayusculas se normaliza a minusculas antes de comparar; el `es_hash` corregido solo acepta 64 hexadecimales.
- `--plan` fuera de repo y `--simular` fuera de repo devuelven el mismo `no-es-repo`. Nota (lectura, no ejecutada): la guarda de `--plan` corre antes de leer `--inventario`, mientras que `--simular` lo lee antes de `planificar`. Con un inventario ilegible y fuera de repo, cada orden puede dar un motivo distinto. Es un orden de precedencia menor y no cambia el codigo de salida.
- La rama `ya_migrado` de `orden_plan` devuelve `sin-cambios` con el hash del plan vacio, como fija su test.
- Sin `unsafe`, sin `unwrap`/`expect`/`panic!` nuevos en codigo de produccion (el `unwrap` de los tests de integracion esta en tests).
