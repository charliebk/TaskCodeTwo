# Informe de revision — TASK-087a (ronda 1)

- Commit revisado: f74dcae109074184f1e4b5d1d47d44e04c831e85
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos. Propuesta de veredicto: aprobada.

Notas (no son hallazgos):

- `integrar_en_lote` identica en `github.rs` y `gitlab.rs` (candidato 4D, 100 %): ya era identica en `origin/develop` (mismas cuatro lineas, solo cambian la firma y `EnLote`). Preexistente, no de esta tarea; la parte compartida (`entrada_integrar`, `base_de_lote`, `mensaje_integracion`) ya vive en `operaciones.rs`. El `merge_con` de cada plataforma difiere en la API, no es copia.
- Caso de borde `rama:` ausente: una tarea con el ID de la rama pero sin `rama:` da ahora `rama-editada` en `actualizar-rama`. No rompe `start`: `actualizar-rama` solo se invoca desde la orden de CLI (`lib.rs:340`), no desde `toma/` ni `ciclo/`, y `start` escribe `rama:` (`toma/operacion.rs:233`) en la misma transaccion de estado que decide la rama, de modo que, acabado `start`, la tarea ya la tiene. El caso que falla cerrado es una rama creada a mano para una tarea aun sin empezar, donde adivinar la base seria peor; el mensaje dice como arreglarlo.

## Alcance

Ficheros del diff que casan con `**/*.rs`: `i18n/catalogo/cli.rs`, `i18n/catalogo/plataforma.rs`, `lib.rs`, `lote/mod.rs`, `plataforma/github.rs`, `plataforma/gitlab.rs`, `plataforma/mod.rs`, `plataforma/operaciones.rs` y los tests `tests/comun/plataforma.rs`, `tests/lote.rs`, `tests/plataforma.rs`, `tests/plataforma_gitlab.rs`. Sin `Cargo.toml` ni `Cargo.lock`. Sin firmas `#[wasm_bindgen]` ni cambios en el limite JS-WASM: es el CLI nativo; el cambio de firma es del trait interno `Plataforma::integrar_en_lote`, con un unico llamador (`lote/mod.rs:547`) y los dobles de test, que compilan.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-087a-r1`, rama `feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in`, `CARGO_TARGET_DIR` dentro del clon. Solo nativo (el crate no apunta a wasm32).
- `cargo test -p tc2 --lib`: 542 passed, 0 failed, 2 ignored.
- `cargo test -p tc2 --test plataforma --test plataforma_gitlab`: 10 + 10 passed. `--test lote` no se ejecuto (instruccion de la peticion, ya en verde).
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos.
- Mutante 1 (`base_de_lote` vuelve a aceptar cualquier `lote/*`): `integrar_en_lote_solo_contra_su_lote` en rojo (assertion left == right).
- Mutante 2 (`base_de_leidas` devuelve `Ok(None)` ante rama editada): `base_de_leidas_rama_editada_falla_cerrado` en rojo.
- Ambos mutantes aplicados solo en el clon y revertidos con `git checkout`.

## Revisado sin hallazgos

- `base_de_leidas`: orden correcto (la tarea con esa `rama:` manda aunque otra tarea parezca editada; `get_or_insert_with` conserva la primera; el ilegible con el ID de la rama sigue ganando). Sin `unwrap` ni indexado. Prefijo `"{id}-"` evita confundir `task-001` con `task-0010`.
- `base_de_lote` compara por igualdad exacta con la rama del lote; `entrada_integrar` valida `base` con `rama_de_lote_valida` antes de llamar a la plataforma, y la lectura del PR sigue ocurriendo antes de escribir.
- `EnLote` (`Copy`, dos `&str`) sin clones; el valor por defecto del trait descarta `base` con `let _` como ya hacia con el resto.
- Catalogo i18n: `RAMA_EDITADA`, `INTEGRAR_SIN_LOTE` y `BASE_NO_ES_LOTE` con es/en y los marcadores que el codigo rellena (`rama`, `id`, `declarada`, `esperada`, `base`).

## Regla 4D

- Duplicacion: cumple (la identica `integrar_en_lote` es preexistente en develop; nota arriba)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/toma/operacion.rs`, `toma/mod.rs` y `ciclo/mod.rs`: para el caso de borde de `rama:` ausente y comprobar quien llama a `actualizar-rama`. Resultado: ningun flujo interno la usa; solo la orden de CLI.
- `git show origin/develop:` de `github.rs` y `gitlab.rs`: para confirmar que la duplicacion de `integrar_en_lote` ya existia.
