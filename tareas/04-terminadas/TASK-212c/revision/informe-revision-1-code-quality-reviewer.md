# Informe de revision — TASK-212c (ronda 1)

- Commit revisado: 833379de5911dbcbf16d530e1bb4a3e20af79ef9
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, clon propio en 3e9cea1f; codigo de 22e306fd)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MENOR-1 | MENOR | corregido (50087484) | crates/tc2/src/migrar/informe.rs:46 | implementacion |
| MENOR-2 | MENOR | corregido (50087484) | crates/tc2/src/migrar/legado.rs:75 | implementacion |
| MENOR-3 | MENOR | corregido (50087484) | crates/tc2/src/i18n/catalogo/actualizar.rs:61 | implementacion |
| MENOR-4 | MENOR | aceptado | crates/tc2/src/migrar/informe.rs:79 | implementacion |
| MENOR-5 | MENOR | aceptado | crates/tc2/src/migrar/informe.rs:240 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. C1 y C2 cumplidos con las decisiones de Carlos (sin interruptor en el binario, `--desde` obligatorio en `Opciones`, commit de la migracion y no la punta, parada con las dos ausencias, `config#clave`, lista sin recortar con `con_lista`, `.git/taskcode` como `cambiado`).

### MENOR-1 — `rechazada` duplicada byte a byte

`informe.rs:46` y `historia.rs:54`: `Informe::nuevo(NOMBRE, Rechazada).con("motivo", motivo).diagnostico(m)`. Sugerencia: `historia::rechazada` `pub(super)` y usarla desde `informe.rs`.

### MENOR-2 — `fm()` es un alias exacto de `cfg()`

`legado.rs:75`: `const fn fm(n, patron, ruta) -> Fila { cfg(n, patron, ruta) }`. Sugerencia: usar `cfg` en las filas 17 y 22-24.

### MENOR-3 — Linea mal partida en el catalogo

`actualizar.rs:61`: `INVENTARIO_INVALIDO {        es: "..."` en una linea con 8 espacios; rustfmt no toca el macro.

### MENOR-4 — `campos` compara texto con perdida (no verificado)

`informe.rs:79` via `Vista::leer_varios`/`leer_blobs` (`from_utf8_lossy`): un `tarea.md` 0.16 con bytes no UTF-8 que la migracion pasara a U+FFFD daria `perdidos=0`. No reproducido. Sugerencia: documentarlo o comparar `tarea.md` por bytes con `leer_objetos`; puede ir a 212d.

### MENOR-5 — Sin commit de formato 2 se compara contra el aplanado

`informe.rs:240` (`.map_or(aplanado, ...)`): las claves renombradas saldrian `perdido` (falso positivo, mas seguro que un falso negativo) sin explicar la causa. Desviacion documentada sin test.

### Reproduccion

- `cargo test -p tc2 --lib -- migrar:: git::estado`: 65 passed, 0 failed.
- `cargo test -p tc2 --test actualizar_proyecto -- informe legado_en_el_mismo`: 3 passed.
- Mutaciones (restauradas): lista recortada a 5, `informe_nombra_lo_perdido` en rojo (5 frente a 23); config solo por presencia, `config_por_clave` en rojo; ficheros sin modo, `ficheros_por_objeto_y_modo` en rojo.
- Sin suite entera, `fmt` ni `clippy`.

Resolucion: MENOR-1, MENOR-2 y MENOR-3 corregidos en 50087484. MENOR-4 aceptado (no verificado; un `tarea.md` 0.16 no UTF-8 es improbable y el resto de ficheros ya se compara por objeto; queda para el ensayo de TASK-212d). MENOR-5 aceptado (sin commit de formato 2 da rojo, nunca verde falso).

## Regla 4D

- Duplicacion: MENOR-1, MENOR-2 (los 7 candidatos de la peticion, salvo `rechazada`, son reutilizacion o coincidencia de nombre)
- Desviacion: MENOR-3
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- El diff de `crates/` (la peticion solo asignaba 2 ficheros de docs; revisado a peticion de quien lanza).
- `git/mod.rs` (`commit_de`, `objeto_de`), `migrar/criterio.rs:335`, `migrar.rs` (`tareas_016`, `ruta_016`) y `historia.rs::aplanar`.
