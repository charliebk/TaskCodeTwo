# Informe de revision — TASK-054a (ronda 1)

- Commit revisado: b63915f140a22be097cd75493c15413d47b2d1a6
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/plataforma/puertas.rs:340 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

**MEN-1.** `modelo_de_base` localiza la puerta por `p.nombre == base`, y el nombre de una puerta no es una rama: las puertas `ramas-de-tarea`, `tareas` y `tags-version` tienen `checks` vacios, de modo que una base con ese nombre literal obtendria un modelo sin checks (falla abierto) en vez del modelo cerrado que promete el comentario («una base sin puerta exige todos sus checks»). No es alcanzable con las bases reales (`develop`, `main`, `release/*`) y 054a no tiene llamador aun; basta comparar contra el `objetivo` (`refs/heads/<base>`) o ignorar las puertas sin checks en TASK-054b, donde aparece el llamador. Se acepta si 054b lo cubre.

## Regla 4D

- Duplicacion: cumple. `Terminar` reutiliza `Lanzada` (tarea, escritura con fila, anotacion) igual que `Descartar` y `Pausar`; el 100 % de `anotacion` frente a `liberar.rs` es el patron de una linea de la `Lanzada` compartida, no logica copiada. `origenes` se extrae a `origenes_de` sin duplicar el bucle. `ModeloPuertas` en `revision::revision_ia` es un caso distinto (un solo check, sin base).
- Desviacion: cumple. Solo toca lo pedido; la ubicacion de `Terminar` en `ciclo/operacion.rs` en vez de `terminar/operacion.rs` esta explicada en `## Autorrevision` y evita andamiaje duplicado.
- Diluvio: cumple. Una struct, un helper y un reexport.
- Disfraz: cumple. Los tests T3 y T6 comprueban valores concretos; 9 mutantes del codigo nuevo, todos detectados.

## Alcance

Ficheros del diff que casan con el dominio: `crates/tc2/src/ciclo/operacion.rs`, `ciclo/mod.rs`, `plataforma/puertas.rs`, `i18n/catalogo/ciclo.rs`. Sin `#[wasm_bindgen]` ni limite JS-WASM tocado: no aplica la lectura del llamador ni del `.d.ts`.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude	askcodetwo	ask-054a-r1`, rama de la tarea en `c5dcc114`, `CARGO_TARGET_DIR` propio.
- `cargo test -p tc2 --lib --locked -- ciclo:: puertas::`: 28 pasan, 0 fallan. Suite completa no repetida: la peticion trae `cargo xtask verificar --perfil rapida` en verde.
- `cargo fmt --check -p tc2`: limpio. `cargo clippy -p tc2 --lib --tests --locked -- -D warnings`: limpio. Build wasm32 no aplica (sin cambios en el limite).
- Mutacion (cada una en rojo con el test indicado): M1 `Terminar` acepta cualquier estado, M2 ya terminada reescribe, M3 `exige_red` false, M4 `desde_anotacion` sin `finish`, M5 anotacion sin instante, M6 `desde_anotacion` ignora el instante (todas `terminar_solo_desde_en_revision`); M7 `modelo_de_base` siempre `main`, M8 base sin puerta abierta, M9 `exigir_impuestas` no vacio (todas `modelo_de_la_base_para_finish`).
- MEN-1: razonado con el codigo (`modelo()` y `RAMA_ESTADO`); no hay llamador real que lo dispare, por eso MENOR.

## Revisado sin hallazgos

- `Terminar::aplicar`: orden de comprobaciones (otra persona, ya terminada, estado no valido), `terminada` byte a byte salvo estado, `actualizado` y la fila `finish`; la rama `por_estado(... terminada)` es inalcanzable pero inocua.
- `desde_anotacion`: `resto.parse().ok()?` no entra en panico con basura (cubierto con `x`).
- `origenes_de`: mismo contrato que `origenes`; `origenes` sigue cubierto por sus tests previos.
- i18n: ambos idiomas actualizados y la suite de catalogo en verde.
- Sin `unwrap`, `expect`, `unsafe` ni numerica en el diff.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estado/tareas.rs` (`por_estado`), `crates/tc2/src/plataforma/mod.rs` (`ModeloPuertas`), `crates/tc2/src/revision/mod.rs` (`revision_ia`) y `crates/tc2/src/huella.rs` (`RAMA_ESTADO`): para juzgar duplicacion y el motivo de rechazo; no cambian el diff.

Veredicto propuesto: aprobada. Solo un MENOR (MEN-1) que se puede absorber en TASK-054b cuando exista el llamador de `modelo_de_base`.

## Decision sobre MEN-1

Aceptado: se corrige en TASK-054b, donde aparece el llamador de `modelo_de_base` (buscar la puerta por su `objetivo` y no por su nombre).
