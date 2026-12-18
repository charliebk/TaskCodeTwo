# Informe de revision — TASK-212c (ronda 1)

- Commit revisado: 833379de5911dbcbf16d530e1bb4a3e20af79ef9
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio en 3e9cea1f)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | MENOR | corregido (50087484) | crates/tc2/src/migrar/historia.rs:56 | implementacion |
| H2 | MENOR | corregido (50087484) | crates/tc2/src/migrar/legado.rs:74 | implementacion |
| H3 | MENOR | corregido (50087484) | crates/tc2/src/i18n/catalogo/actualizar.rs:61 | implementacion |
| H4 | MENOR | aceptado | crates/tc2/src/migrar/informe.rs:851 | especificacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

### H1 (Duplicacion) `rechazada` duplicada

`informe.rs:46` y `historia.rs:54` tienen la misma firma y cuerpo (`Informe::nuevo(NOMBRE, Rechazada).con("motivo", motivo).diagnostico(m)`). Correccion: `pub(super)` en `historia.rs` y usarla desde `informe.rs`. Las variantes de `aplicar.rs` llevan `.con("plan", ..)` y no cuentan.

### H2 (Duplicacion) `fm` es un alias de `cfg`

`legado.rs:74`: `const fn fm(..) -> Fila { cfg(..) }`, mismo cuerpo, doc distinta. Correccion: un unico constructor o quitar `fm` y documentar `cfg` para `fm:` y `cfg:`.

### H3 Hueco de formato en el catalogo

`catalogo/actualizar.rs:61`: `INVENTARIO_INVALIDO {        es: "..."`, resto del reemplazo de la cabecera; rustfmt no formatea ese macro.

### H4 (especificacion) Lo local no puede dar `perdido`

`informe.rs:851-866`: `.git/taskcode/*` se compara contra la copia local de este clon; un fichero que la migracion no copio, o que cambio despues, sale `cambiado=` con `perdidos=0`. Documentado como desviacion y fijado por test (`cambiados=1 perdidos=0`). Sugerencia: diagnostico de texto en `cambiado=` y anotar en 212d que esta parte se prueba justo tras migrar.

### Reproduccion

- `cargo test --locked -p tc2 --lib -- informe legado historia estado migrar`: 139 passed, 0 failed.
- `cargo test --locked -p tc2 --test actualizar_proyecto`: 41 passed, 0 failed.
- `cargo fmt --check`: exit 0. Sin clippy ni suite entera; sin mutantes propios (las 17 declaradas, contrastadas por lectura).
- Por lectura, sin hallazgo: `aplanar(..).ok()?` en `en_la_rama_de_estado` solo falla por ruta repetida (imposible con una entrada); sin hijo de formato 2 las claves renombradas salen `perdido` (sin falso verde); sin `unwrap`/`expect` sobre entrada externa; `--desde` rechaza vacio y `-`, `commit_de` usa `--end-of-options` y `^{commit}`; solo lectura confirmada por `informe_sin_escribir`.

Resolucion: H1, H2 y H3 corregidos en 50087484 (`historia::rechazada` pasa a `pub(super)` y la usa el informe; `fm` desaparece y las filas 17 y 22-24 usan `cfg`, con la doc de las dos formas; salto de linea de `INVENTARIO_INVALIDO`). H4 aceptado: `.git/taskcode/` solo existe en el clon y cambia tras migrar; se prueba justo tras migrar en el ensayo de Topoplanet de TASK-212d.

## Regla 4D

- Duplicacion: H1, H2 (los demas candidatos — `Movimiento`, `aplanar`, `trailer`, `campos`, `config`, `ficheros`, `Recuento`, `orden`, `evaluar` — son reutilizacion o coincidencia de nombre)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/mod.rs` (`commit_de`, `objeto_de`): `--end-of-options` y `^{commit}`.
- `crates/tc2/src/migrar.rs` fuera de lo tocado (`ruta_016`, `tareas_016`, `movimientos`).
- `crates/tc2/src/migrar/aplicar.rs`: variantes de `rechazada`.
- `crates/tc2/src/tarea/modelo.rs` (`desde_v1`) y `legado.rs` (`fila_tarea`, `de_v1`, `al_legado`).
