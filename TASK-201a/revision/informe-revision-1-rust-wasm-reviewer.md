# Informe de revision — TASK-201a (ronda 1)

- Commit revisado: 3a04a036fd060bb22fc20dbd43501cad4e5fcf9d
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/migrar/aplicar.rs | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/migrar/aplicar.rs | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/migrar/aplicar.rs | plan |

- MEN-1: el doc de `cierre` quedo mal ajustado (una linea larga). Aceptado: estetico; tocarlo reabre el codigo revisado.
- MEN-2: `Option<&Criterio>` frente a que `cierre` aplique `c.claves` sobre la linea base. Aceptado: preferencia de diseno, sin defecto (cada llamador usa una variante).
- MEN-3: si el primer push falla, ni ese informe ni el reintento llevan las claves del criterio. Aceptado: coherente con la decision de Carlos en TASK-199; anotado como limite conocido en el Resultado.
- Sin verde sin claves ni reintento con claves (por construccion y por mutacion); rojo y verde comparten `Criterio::claves`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Reproduccion

Clon propio: fmt y clippy limpios; `--lib migrar` 46, `--test actualizar_proyecto` 35. Mutaciones: `cierre` con `None` -> rojo; `criterio` sin `exigir` -> rojo en `criterio_rojo_vuelve_atras`; `reintentar` con `Some` -> rojo en los dos de reintento.

## Lecturas fuera del contexto permitido

- `migrar/criterio.rs` (170-260), `migrar.rs:972`, grep de llamadores de `pr_pendiente` y `claves`.
