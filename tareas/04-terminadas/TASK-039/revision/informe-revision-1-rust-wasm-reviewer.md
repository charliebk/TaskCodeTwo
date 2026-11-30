# Informe de revision — TASK-039 (ronda 1)

- Commit revisado: 88bde45f (rama `feature/task-039-f4-4-orquestador-del-modo-automatico`; codigo en `f67b0cc3`)
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/auto/mod.rs:566 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/auto/mod.rs:702 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/auto/mod.rs:711 | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/auto/mod.rs:549 | implementacion |
| MEN-4 | MENOR | aceptado | crates/tc2/src/auto/mod.rs:637 | plan |
| MEN-5 | MENOR | aceptado | crates/tc2/src/plan/operacion.rs:210 | plan |

- **IMP-1.** La subida de carril por ficheros en el orquestador no tiene red de pruebas. Mutante `minimo.unwrap_or(declarado)` -> `declarado` (el orquestador ignora el carril minimo por ficheros): `cargo test -p tc2 --locked --lib --test auto` sigue verde (509 unitarios + 4 de `tests/auto.rs`). `carril::minimo` y `carril::accion` si tienen unitarios, pero el cableado en `paso()` (ficheros de la rama -> `minimo` -> `efectivo` -> `Situacion` -> `vuelve-a-plan` / `subida-de-carril`) no lo ejerce ningun test: una tarea `fix` que toca `.github/` seguiria encadenando sin que nada lo detecte. Falta un test con una rama que cambie un fichero de riesgo alto y espere `esperando motivo=vuelve-a-plan` o `subida-de-carril`.
- **MEN-1.** Mutante `decide(rev, ronda + 1)` -> `decide(rev, ronda)` sobrevive; el E2E solo recorre la ronda 1 de un tope mayor. `carril::accion` cubre la frontera, pero no el `+ 1` de `review()`.
- **MEN-2.** Los brazos `tope`, `incompleta`, `hallazgos-sin-leer` y `revision-ia-sin-leer` de `review()` no tienen test. Mutante `hallazgos-incompleta` -> `hallazgos-sin-leer`: sobrevive.
- **MEN-3.** `ficheros_de_rama(.., config::BASE, ..)` usa siempre `origin/develop` y `.ok()` traga el error de git. Otras piezas usan `git::base_de_rama(&rama)` (`git/diff.rs:53`), que para `hotfix/*` es `origin/main`. Si `git diff` falla, `minimo` pasa a `None` y en `en-curso` se vuelve a delegar `implementacion`. Leido en el codigo, no reproducido E2E.
- **MEN-4.** `delegar` (`diseno`, `implementacion`) no consulta `accion`: sale `accion=continuar` aunque el modo congelado sea `manual` o `semiautomatico`. Anotado como desviacion del plan en la tarea. Leido en el codigo.
- **MEN-5.** `de_tc2` solo reconoce la version del binario o 2.x o mayor; las filas de tc2 `0.0.0` dejan de congelar al cambiar la version y fallan cerrado con `sin-modo-congelado`. Ya declarado en el Resultado. `crate::VERSION` = `0.0.0` (`Cargo.toml:8`).

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-039-r1-rust`, rama de la tarea, `CARGO_TARGET_DIR` propio dentro del clon.
- `cargo test -p tc2 --locked --test auto`: 4 pasados. Unitarios `carril::` y `auto::`: 10 pasados.
- `cargo fmt --all --check`: limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos.
- No compilado para `wasm32`: el crate es un CLI nativo; el diff no toca `#[wasm_bindgen]`.
- Mutantes (restaurados con `git checkout` y `touch`; `git status` limpio):
  - M1 quitar `&& de_tc2(f.version)` en `modo_congelado`: rojo (3 unitarios).
  - M2 quitar el brazo `worktree-sucio`: rojo.
  - M3 sacar `Sinred` de `entorno-no-responde`: rojo.
  - M4 `sin-revisor` leido como espera: rojo.
  - M5 `ronda + 1` -> `ronda`: sobrevive (MEN-1).
  - M6 `hallazgos-incompleta` -> `hallazgos-sin-leer`: sobrevive (MEN-2).
  - M7 `ronda > tope` -> `>=` en `carril::accion`: rojo (2 unitarios).
  - M8 `minimo.unwrap_or(declarado)` -> `declarado`: sobrevive (IMP-1).
  - M9 quitar el brazo `pausada`: rojo.
- Sin `unwrap`/`expect`/`panic!` ni indexado sobre datos de entrada en el codigo nuevo.

## Regla 4D

- Duplicacion: cumple. Los 29 candidatos son homonimos entre modulos, `match` de variante a literal de enums distintos o `find` de una linea; la tarea elimina `MODOS` y `toma::operacion::MODO`.
- Desviacion: cumple (las desviaciones del plan estan declaradas; MEN-4 y MEN-5 las recogen).
- Diluvio: cumple.
- Disfraz: cumple.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/revision/mod.rs` (225-375): valores de `revision-ia`, `hallazgos` y `ronda` que consume `auto::review`.
- `crates/tc2/src/git/mod.rs`, `git/diff.rs`, `git/worktree.rs`: para MEN-3.
- `Cargo.toml`: para MEN-5.

## Veredicto propuesto

cambios-solicitados: IMP-1 es un hueco de prueba sobre una parada de seguridad; basta un test. Los MENOR, segun el ciclo corto.

## Estado de los hallazgos (ronda 1)

- IMP-1: corregido. E2E `tests/auto.rs::una_fix_que_toca_github_vuelve_a_plan`: la rama de una fix cambia `.github/workflows/ci.yml` y `auto` para antes de `review` con `esperando accion=detener motivo=vuelve-a-plan carril=riesgo-alto carril-minimo=riesgo-alto`, sin abrir PR. El mutante M8 (`minimo.unwrap_or(declarado)` -> `declarado`) lo pone en rojo.
- MEN-1: corregido. La tabla de `review` sale a la funcion pura `auto::tras_review`; el unitario `auto::tests::tabla_tras_review` cubre la frontera `ronda + 1` frente al tope (rojo en la ronda 2 de 2 -> `preguntar tope-de-rondas`). El mutante M5 (`ronda + 1` -> `ronda`) lo pone en rojo.
- MEN-2: corregido. `tabla_tras_review` cubre `tope`, `incompleta` (`hallazgos-incompleta`), `pendiente`, `sin-revisor`, `hallazgos-sin-leer` y `revision-ia-sin-leer`. El mutante M6 (`hallazgos-incompleta` -> `hallazgos-sin-leer`) lo pone en rojo.
- MEN-3: corregido. `paso()` toma el diff frente a `git::base_de_rama(&rama)` (`origin/main` para `hotfix/*`) y un fallo de `ficheros_de_rama` para con `fallo(...)` (`motivo=entorno-no-responde`, falla cerrado); de `carril::minimo` solo `sin-ficheros` es benigno, otro error para. Sin test propio: provocar un fallo de git a mitad del paso no tiene andamiaje.
- MEN-4: aceptado. Desviacion del plan ya declarada en la tarea y en la adenda del ADR: las delegaciones no son fases; `accion` se consulta antes de cada orden y antes de delegar una correccion.
- MEN-5: aceptado. Riesgo ya declarado en el Resultado: una fila de tc2 de otra 0.x deja de congelar y falla cerrado (`sin-modo-congelado`), nunca abierto.
