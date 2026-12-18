# Informe de revision — TASK-216 (ronda 1)

- Commit revisado: 3547948055fcc67658ddfd0123f6414c0665fd18
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio en b799f6db, ya borrado)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos.

### Reproduccion

- `cargo test -p tc2 --lib -- migrar historia estado`: 112 passed. `cargo test -p tc2 --test actualizar_proyecto`: 46 passed (167 s).
- Mutaciones (todas en rojo): `es_recuperacion` sin la base (unitario e integracion); `anadidas` devuelve todo el commit (`anadidas_solo_lo_nuevo_del_legado`, `informe_no_cuenta_lo_puesto_a_mano`); sin filtro de `Operacion:` en `recuperaciones()` (solo lo ve `informe_cuenta_las_recuperaciones`, de git real).
- `informe::migracion` con nueva firma: dos usos (`informe.rs:364` y `recuperar.rs:268`, que solo mira el `Err`). La reexportacion de `anotacion_de` solo amplia visibilidad. `legado_en_el_mismo_commit_byte_a_byte` pasa con `recuperaciones=0`.
- Observaciones sin hallazgo: con la ref local por detras de la remota no se verian recuperaciones solo remotas (comportamiento previo de `migracion`, decidido en el plan); en un commit de recuperacion merge `{c}^` toma el primer padre (no alcanzable).

## Regla 4D

- Duplicacion: cumple (`es_recuperacion`/`recuperaciones` frente a `Recuperacion` son falsos positivos; la anotacion queda en un solo sitio)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estado/pendientes.rs` 60-67 (`anotacion_de`); Grep de usos de `informe::migracion` y `anotacion_de`; `git diff origin/develop..HEAD` de `tests/actualizar_proyecto.rs`.
