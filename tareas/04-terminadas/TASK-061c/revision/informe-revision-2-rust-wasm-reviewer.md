# Informe de revision — TASK-061c (ronda 2)

- Commit revisado: 172cdb1f230e9410c8e5f9e2e45b2ff4d49645e9
- Revisor: rust-wasm-reviewer (agente independiente, general-purpose haiku, verificacion acotada)
- Veredicto: aprobada con correcciones

La correccion de IMP-1 es correcta y la sostiene el test. Un MENOR nuevo, introducido por el propio cambio. Veredicto propuesto por el revisor: aprobada-con-correcciones.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/espejo.rs (`escribir`, guarda `l.frescura.aviso(l.ahora)` antes de `conectar`) | plan |
| MEN-2 | MENOR | abierto | crates/tc2/src/espejo.rs (guarda de `escribir`); crates/tc2/src/i18n/catalogo/tablero.rs:24 (`ESPEJO_SIN_FRESCURA`); docs/adr/F1-13-adaptador-de-plataforma.md (parrafo `espejo`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**IMP-1 (verificado).** Con `origin` inalcanzable, `espejo` sale `rechazada motivo=sin-frescura remoto=sin-red sincronizado=...`, codigo 3, sin llamar a la plataforma (`m.recibidas()` vacio) y con el aviso en stderr; lo cubre `espejo_se_niega_sin_escribir`, y sin la guarda el test falla (escribe el issue 41 con codigo 0).

**MEN-2 (nuevo).** Si `origin` responde pero ya no tiene la rama de estado (`Remoto::SinRama`, que `Frescura::aviso` trata como no fresco), `espejo` tampoco escribe. Sonda en el clon descartable (rama borrada en el bare): `rechazada motivo=sin-frescura remoto=sin-rama sincronizado=nunca`, con el mensaje «reintentalo cuando origin responda», aunque origin responde; reintentar no lo arregla hasta que alguien publique el estado. El ADR dice «sin red, `origin` que no responde» y el codigo rechaza mas casos. Propuesta: que el mensaje no presuponga la causa y que el ADR refleje que tambien rechaza en `sin-rama`. No bloquea.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-061c-r2-rust` en 172cdb1f, `CARGO_TARGET_DIR` propio; borrado al terminar, repo original sin tocar.
- `cargo test --locked -p tc2 --test tablero`: 11/11. `cargo fmt --check`: limpio. `cargo clippy --locked -p tc2 --all-targets -- -D warnings`: sin avisos.
- Mutantes con `espejo_se_niega_sin_escribir`: guarda de frescura anulada, muerto (escribe y sale 0); aviso fuera de stderr, muerto.
- Sin suite completa ni build `wasm32` (no toca el limite JS-WASM ni `Cargo.lock`).

## Regla 4D

Duplicacion, Desviacion, Diluvio y Disfraz: cumple. `Fallo` y `escribir` locales y minimos; el aviso usa `Frescura` sin copia; el test comprueba codigo, linea, stderr y escrituras.

## Revisado sin hallazgos

La guarda va antes de `conectar` y de la identidad; `commit=` solo en exito; sin `unwrap`, `expect`, `panic!` ni indexado nuevos en produccion; textos con `es` y `en`; `remoto=` y `sincronizado=` con `Frescura::anotar`. MEN-1 de la ronda 1: M9 muerto; M10 cubierto por la asercion de `espejo x` (por lectura).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estado/frescura.rs` y `estado/lectura.rs`: el `Remoto` que llega a la guarda (IMP-1, MEN-2).
- `crates/tc2/src/tablero.rs` (`tablero_en`): orden de la guarda.
- `crates/tc2/src/i18n/catalogo/estado.rs`: texto del aviso.
- `crates/tc2/tests/comun/{remoto,mod}.rs`: montar la sonda.
