# Informe de revision — TASK-151 (ronda 1)

- Commit revisado: 784e7723743d96b53e86274fb32e86fd3ebe1544
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/alta.rs:630 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/estado/dueno.rs:83 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MENOR-1 — Dos comportamientos de `alta` que la tarea toca quedan sin test
- Donde: crates/tc2/src/alta.rs:630 (`numero`) y crates/tc2/src/alta.rs:550 (filtro de `de_formato2`)
- Que pasa: el diff reescribe `numero` (ahora via `tarea::id_de_carpeta`) y el filtro de `de_formato2` (de `es_tarea_md` a `numero(r).is_some()`), y borra la unica asercion que cubria la regla de carpetas del alta (`es_tarea_md`, incluida `task-7/tarea.md` como valida). El cambio de expectativa declarado en el Resultado ("`TASK-1/`, `TASK-01/` dejan de contar para el siguiente ID del alta") solo se prueba en `estado::tareas::tests::rutas_de_tarea_md` y `tarea::modelo::tests`, no en `alta`. Y el filtro "las carpetas con sufijo no cuentan en las parecidas" no lo ejerce ningun test de la suite.
- Reproduccion: en el clon, mutante A: `numero` acepta cualquier carpeta `TASK-<solo cifras>` (cuenta `TASK-7`) -> `cargo test -p tc2 --lib alta::` 11 ok, 0 rojos. Mutante B: filtro de `de_formato2` cambiado a `!r.is_empty()` (entran las carpetas con sufijo) -> `cargo test -p tc2 --lib alta::` 11 ok, y `--test alta --test importar` 12 + 9 ok, 0 rojos. (Un tercer mutante, `numero` aceptando `TASK-+9`, si lo mata `siguiente_id_es_el_maximo_mas_uno`.)
- Impacto: bajo. Las carpetas de menos de tres cifras no las crea ni `tc2` ni la 0.16, y una carpeta con sufijo de mas entre las parecidas solo anade un aviso. Pero la red de la regla que se unifico queda en otro modulo y alguien puede revertirla sin que el alta se entere.
- Sugerencia: una fila en `siguiente_id_es_el_maximo_mas_uno` (`TASK-7/tarea.md` y `task-12/tarea.md` no cuentan) y un test de `de_formato2` con una `TASK-001a/tarea.md` de formato 2 que no salga. No bloquea.

### MENOR-2 — `estado` depende ahora de `plan` en codigo de produccion
- Donde: crates/tc2/src/estado/dueno.rs:83
- Que pasa: `AnotacionConDueno::leer` (capa `estado`) compara con `crate::plan::aprobar::NOMBRE_HITO`. Es el unico uso de `plan`/`ciclo`/`toma` en el codigo de produccion de `estado` (`grep crate::plan crates/tc2/src/estado`), y `plan::aprobar` ya importa `estado`: queda un ciclo de modulos que antes no existia. Ademas, `leer` acepta ahora el hito, pero ningun `desde_anotacion` (plan no tiene) lo consume: el unico lector es el test.
- Reproduccion: `grep` anterior; compila y la suite pasa, es de estructura, no de comportamiento.
- Impacto: ninguno hoy. Acopla el ayudante comun a una orden concreta; la proxima orden con id no-de-tarea repetiria el patron.
- Sugerencia: mover la constante a `estado` (o un `const` en `dueno.rs` que `plan` reutilice), o dejar `NOMBRE_HITO` donde esta y documentar el motivo. Aceptable dejarlo como esta con su nota (el plan aceptaba la opcion "leer acepta el hito").

## Alcance

Los 20 ficheros `.rs` del diff (todos casan `**/*.rs`) mas `crates/tc2/tests/toma.rs`. Sin cambios de firma `#[wasm_bindgen]` ni de tipos que crucen el limite JS-WASM: el crate `tc2` es CLI nativo; el limite JS-WASM no aplica (sin llamador TypeScript que leer).

## Reproduccion

- Clon de la rama `fix/task-151-regla-4d-identidad-de-tarea-y-arreglo-de` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-151-r1\clon` (HEAD c94d9c8: solo anade la peticion sobre 784e772, sin cambios de codigo), `CARGO_TARGET_DIR` propio.
- Suite: `cargo test --workspace` completa, una vez: 51 binarios de test, 871 ok, 0 fallidos, 13 ignorados, exit 0. Coincide con lo que anota la autorrevision. No se ejecuto objetivo `wasm32` (el diff no toca codigo WASM). `cargo fmt --check` y `clippy` no se repitieron: la peticion no traia verificacion, pero la puerta que cuenta aqui es la suite y compila sin avisos de rustc.
- Busqueda de usos fuera del diff: `es_id` (solo queda `hallazgos::es_id`, ID de hallazgo, otro concepto), `id_valido`, `es_tarea_md`, `"formato-1"`, `tc2 actualizar`, `strip_prefix("TASK-")` (restan `estimacion/historico.rs` e `id_de_merge`, extractores de texto libre; `grafo::numero_y_sufijo` y `roadmap/mermaid.rs`, ordenacion y dibujo; `git/rama.rs::id_de_rama`, extractor del numero de rama) y los consumidores de `AnotacionConDueno::leer` (`ciclo/operacion.rs`, `ciclo/liberar.rs`, `toma/operacion.rs`, `revision/operacion.rs`, todos filtran por `orden` y siguen ignorando `approve-hito`).
- Mutantes propios: (1) `numero` aceptando `TASK-+9` -> rojo `siguiente_id_es_el_maximo_mas_uno`; (2) `numero` aceptando carpetas cortas -> verde (MEN-1); (3) filtro de `de_formato2` abierto -> verde (MEN-1). Las mutaciones de la autorrevision (7 tests, `con_arreglo`, `id_de_carpeta`, `leer`) no se repitieron; se comprobo por lectura que los tests nuevos asertan lo prometido (`con_arreglo` cubre Rechazada/otro motivo/Error; el de `leer` incluye `04`, `+4`, `TASK-004`, vacio y otras ordenes).

## Revisado sin hallazgos

- 4D-01: una sola regla (`tarea::id_valido`); `git::es_id` y `alta::es_tarea_md` borrados sin dejar llamadas; `id_de_carpeta` con prefijo sin mayusculas y limites de caracter UTF-8 correctos (`get`); `start TASK-001a` y despues `TASK-001` probados de punta a punta; `id_de_rama` ya rechazaba `task-012a-x`, el test lo fija. Los consumidores nuevos de IDs troceados (`progreso`, `estimacion`, `seleccion --tarea`, `hallazgos ronda --tarea`) no parsean el numero.
- 4D-02: los tres brazos `formato-1` sustituidos por `con_arreglo`; el `pausada` -> `tc2 reanudar` propio de toma se conserva; solo actua sobre `Rechazada`.
- 4D-03: `leer` exige en `approve-hito` el numero tal como lo escribe `AprobarHito` (`u32` sin ceros ni signo) y sigue exigiendo ID de tarea en el resto.
- Panics: el diff no anade `unwrap`/`expect`/indexado; `numero` y `id_de_carpeta` usan `get` y `?`.

## Regla 4D

- Duplicacion: cumple (las tres reglas de ID y los tres brazos de `formato-1` colapsados; busqueda de todos los usos hecha)
- Desviacion: cumple (MEN-2 es un acoplamiento, no un cambio fuera del objetivo)
- Diluvio: cumple (balance de funciones de produccion -2/+2, sin envoltorios)
- Disfraz: MEN-1 (dos comportamientos reescritos sin test que los mate; ningun test nuevo es un disfraz)

## Lecturas fuera del contexto permitido

- crates/tc2/src/estado/tareas.rs (funcion `tareas`, fuera de las lineas del diff): comprobar que `alta::leidas` solo recibe `tarea.md`, para saber si el filtro de `de_formato2` perdia el chequeo del segundo componente. Resultado: ya filtra con `es_tarea_md`, no hay regresion.
- crates/tc2/src/ciclo/operacion.rs, crates/tc2/src/ciclo/liberar.rs, crates/tc2/src/toma/operacion.rs, crates/tc2/src/revision/operacion.rs (`desde_anotacion`): comprobar que los lectores de `AnotacionConDueno::leer` no tropiezan con el `approve-hito` que ahora se lee. Todos filtran por `orden`.
- crates/tc2/src/git/rama.rs (`id_de_rama`, `ramas_del_id`), crates/tc2/src/estimacion/historico.rs, crates/tc2/src/grafo.rs, crates/tc2/src/plan/aprobar.rs: buscar otras copias de la regla de ID y confirmar el formato de la anotacion del hito.
