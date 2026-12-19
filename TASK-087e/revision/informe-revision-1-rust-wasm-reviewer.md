# Informe de revision — TASK-087e (ronda 1)

- Commit revisado: 563cc189a663c61ca01849ffc122590cb0acf3d3
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/metricas/fuente.rs:177 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/lote/mod.rs:274 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/lib.rs:646 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. Reproduccion de los MENOR:

- **MEN-1** — `informes_de` (la lista de `revision/` extraida) queda sin test que proteja el filtro `!n.contains('/')`. El plan de pruebas (C1) decia «mut.: `informes_de` sin el filtro» y que lo mataban los `fuente::tests` existentes. Mutacion hecha (quitar el filtro en el clon): `cargo test -p tc2 --lib -- metricas` 13 ok y `--test metricas` 3 ok, es decir, sobrevive. Un informe en una subcarpeta de `revision/` pasaria a contar como ronda en el informe del lote y en `tc2 metricas`. Es codigo movido sin cambio de comportamiento; falta solo el test prometido.
- **MEN-2** — El rechazo «lote sin diario» se construye en dos sitios con el mismo motivo `sin-diario` y el mismo texto `SIN_DIARIO`: `sin_diario()` (`lote/mod.rs:274`, un `Informe`) y `Fallo::rechazada("sin-diario", Mensaje::nuevo(&txt::SIN_DIARIO)...)` en `Anotar::aplicar` (`lote/diario.rs:399-402`, un `Fallo`). Hoy dicen lo mismo (no hay incoherencia concreta, por eso no es IMPORTANTE), pero el motivo y el texto pueden separarse. Basta que `sin_diario` sea `Fallo::rechazada(...)` en `diario.rs` (pub) y `mod.rs` use `.informe(NOMBRE)`. El otro candidato de la peticion (`sin_diario` ~ `sin_red`, `sinred`) es un falso positivo: tienen otro resultado (`Sinred`), otras claves y otro mensaje; solo comparten la forma de constructor de `Informe`.
- **MEN-3** — `tc2 lote --json --informe` sale `lote ok ... etapa=informe` pero sin el texto del informe: `lib.rs:646` solo lo anade si `!json`. Por lectura del codigo (no ejecutado de extremo a extremo); es el patron de `estimar` y el plan lo recoge («sin `--json`»), pero con `--json` la orden dice «ok» y no entrega lo que su nombre promete. Aceptable si se documenta o si `--json` con `--informe` se rechaza con uso.

## Regla 4D

- Duplicacion: MEN-2 (menor, el rechazo `sin-diario` en dos sitios); `cifra`, `tabla`, `seccion`, `minutos` y `fila` de los candidatos son homonimos de otros modulos con otro cometido, y `informes_de` y `Fila::tokens_total` si reutilizan y quitan copias (`fuente::filas` y `gasto_del_lote` ya no repiten la logica)
- Desviacion: cumple (sin cambios de firma publica fuera de `lote`; se revoca Dc3 de TASK-087b a proposito, D-e1)
- Diluvio: cumple
- Disfraz: cumple (los tests comprueban texto exacto, no descartan el resultado)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estado/lectura.rs` (leer / leer_fresco) y `crates/tc2/src/lib.rs` (`de_una_tarea`, `transicion`, `con_plataforma`): para confirmar que `--informe` no refresca progreso, que la vista lee la rama de estado (no hace `fetch` propio de estado) y que no pasa por la guarda D2a. Encontrado: correcto; `Lote::nuevo` solo hace el `git::traer` de siempre y lee.
- `crates/tc2/src/lote/primer_padre.rs` y `diario.rs` (`Anotar::aplicar`, eventos `integrada`): para ver que toda `integrada` no reconciliada lleva `pr` y `sha` (mod.rs:931-934), asi que ninguna se pierde entre Terminadas y Reconciliadas. Origen de MEN-2.
- `crates/tc2/src/lote/paso.rs` no se leyo; `apartar_o_parar` (mod.rs:781-832) si, para la atribucion de dependientes.

## Alcance

Ficheros del diff que casan con los patrones: `i18n/catalogo/lote.rs`, `lib.rs`, `lote/diario.rs`, `lote/informe.rs`, `lote/mod.rs`, `metricas/fila.rs`, `metricas/fuente.rs`, `tests/lote.rs`. Sin `#[wasm_bindgen]` ni limite JS-WASM (crate nativo: CLI); no hay `Cargo.toml` ni `Cargo.lock` cambiados.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-087e-r1`, rama `feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in` (HEAD e5603d25, codigo = 563cc189), `CARGO_TARGET_DIR` propio dentro. Solo nativo (el crate no compila a wasm32).
- `cargo test -p tc2 --lib -- lote metricas progreso`: 70 ok, 0 fallos.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos.
- `cargo test -p tc2 --test lote --test metricas`: 10 ok (331 s) y 5 ok (2,8 s).
- Mutaciones (en el clon, revertidas con `git checkout`):
  - M1 dependientes no atribuidos a su apartada (`if false && dependiente ...`): `secciones_y_cifras` en rojo, muerto.
  - M2 tokens totales vacios (`filter_map(|_| None)`): muerto.
  - M3 totales sumando `filas` (las ajenas incluidas, TASK-009) en vez de las tareas del manifiesto: `secciones_y_cifras` en rojo, muerto.
  - M4 quitar la linea «no disponible» de TASK-058b: muerto.
  - M5 tiempo hasta el primer evento (`.min()` en lugar de `.max()`): muerto.
  - M6 `final_` sin las reconciliadas de la misma llamada (`extend_from_slice` quitado): `pr_final_lleva_informe` en rojo (tests/lote.rs:1042), muerto.
  - M7 `--informe` desviado al paso normal (`p.informe && false`): `informe_sin_dar_paso` en rojo (tests/lote.rs:1102), muerto.
  - M8 `.filter(|e| !reconciliada(e))` de Terminadas quitado: sobrevive, pero es equivalente: el `e.pr?` de la misma cadena ya descarta las reconciliadas (no tienen `pr`). Filtro redundante, inocuo.
  - M9 `informes_de` sin el filtro de subcarpeta: sobrevive (MEN-1).

## Revisado sin hallazgos

- Secciones y cifras del informe: dependientes colgados de su apartada por contiguidad (con `vistas` para no repetir una tarea apartada dos veces, y un dependiente huerfano sale como fila propia); cabecera con integradas (incluye reconciliadas), apartadas (raiz mas cascada), no entraron (`fuera`) y pendientes calculados sobre `diario.tareas`; reconciliadas fuera de Terminadas; totales que solo cuentan tareas del manifiesto (M3); tiempo del `lanzado` al ultimo evento, sin reloj (el test `puro_e_idempotente` reordena filas y relee el diario).
- `--informe`: `orden_lote_informe` no pasa por `orden_lote` (se salta la guarda D2a por D-e2), no llama a `con_progreso` ni a `conectar` ni a `paso`; el test comprueba el diario publicado sin cambios, sin `empezada` y sin `base:` en la tarea, con `TC2_TOKEN_PERSONA` en el entorno. Sin diario, `rechazada motivo=sin-diario` y no se crea `lote/noche`.
- Salida de `orden_lote_informe`: linea de contrato exacta `lote ok nombre=noche etapa=informe accion=detener` y el informe detras en stdout; en error no se anade texto. `lote --nombre --informe` (nombre ausente) desvia a la rama de informe pero `pedido_de` lo rechaza igualmente con uso.
- Cuerpo de `final_`: informe sobre copia del diario con las `anotadas` de la misma llamada (M6); el titulo no cambia; si `anotar` de las reconciliadas falla, se sale antes con `?`.
- `Fila::tokens_total` (suma saturante, `None` sin ninguna fase) y `gasto_del_lote` que lo usa: mismo resultado que antes; sin `unwrap` ni indexado nuevo en el diff de produccion.
