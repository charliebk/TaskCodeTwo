# Informe de revision — TASK-200b (ronda 3)

- Commit revisado: f1dff3497dade23c658e1155f37a75bfde8f8dc2
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/deshacer.rs | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs | implementacion |
| MEN-7 | MENOR | aceptado | crates/tc2/src/migrar/aplicar.rs | implementacion |
| MEN-8 | MENOR | aceptado | crates/tc2/src/migrar/aplicar.rs | implementacion |

- IMP-3 verificado: `contenido_en_origin` consulta la punta real con `ls-remote`; volver a `refs/remotes/origin/` -> rojo en `deshacer_con_el_estado_reescrito_sin_fetch_no_dice_publicadas` (7 en vez de 3).
- `ls-remote` sin red tras un rechazo: propaga `sinred` (no da por publicado). Punta remota ausente en el clon: `contiene` da `false` -> divergencia (lado seguro). `Repetir`: dos llamadores, `match` exhaustivo; brazo `(true, Plan)` mutado -> rojo.
- MEN-7: sin test del camino «`ls-remote` falla tras un rechazo». Aceptado: clasificacion comprobada con git real.
- MEN-8: punta remota desconocida obliga a un fetch manual aunque el SHA ya este contenido. Aceptado: falso negativo recuperable; tc2 no hace fetch a proposito.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Reproduccion

Clon propio en 2255f72a (codigo de f1dff349): `--lib migrar` 46, `--lib git` 63, `--test actualizar_proyecto` 35, clippy y fmt limpios. Dos mutaciones en rojo.

## Lecturas fuera del contexto permitido

- `git/remoto.rs` (`consultar_remoto`, `clasificar_fallo_remoto`), `git/mod.rs` (`contiene`), tests concretos, plantilla y `revision.md`.
