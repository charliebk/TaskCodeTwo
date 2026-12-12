# Informe de revision — TASK-187e (ronda 1)

- Commit revisado: 3b7a54b2d67b467a8db323afec2a3c0b4891913e
- Revisor: code-quality-reviewer (agente independiente, pase generico; su parte del diff es docs/adr/F1-12-actualizacion-entre-versiones.md; el codigo Rust lo cubre rust-wasm-reviewer)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | docs/adr/F1-12-actualizacion-entre-versiones.md:460-476 | implementacion |
| MEN-2 | MENOR | corregido | docs/adr/F1-12-actualizacion-entre-versiones.md:460-476 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### Reproduccion

Verificacion empirica (clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\187e-r1-cq`, `CARGO_TARGET_DIR` propio):
- `cargo test -p tc2 --lib migrar`: 35 passed, 0 failed.
- `cargo test -p tc2 --test actualizar_proyecto`: 25 passed, 0 failed.
- Mutante 1: `if m.completa` desactivado en `aplicar.rs::clasificar` → falla `migrar::aplicar::tests::terminada_no_se_deshace`. Detectado.
- Mutante 2: en `historia.rs::raiz` se compara el arbol de la punta (`{formato2}^{tree}`) en vez del split → fallan `reanuda_sin_construir_ni_duplicar` y `raiz_relee_la_historia`. Detectado.
- Las cadenas citadas por la nota del ADR existen en el codigo: `reanudada=si`, `motivo=terminada`, `no-reanudable`, `sin-aplicar`.
- Carpeta temporal borrada: sin cambios ni nada que conservar.

**MEN-1.** La nota de 187e dice «el hash tiene que ser el del marcador» sin nombrar el rechazo: si `m.plan != esperado` sale `rechazada motivo=plan-distinto plan=<el del marcador>` (`migrar.rs`). Es un motivo nuevo de la salida y la nota no lo menciona, mientras que si cita `terminada` y `no-reanudable`. Basta anadir «(`plan-distinto`)».

**MEN-2.** La nota describe «una historia que cuadra» y solo detalla la raiz (split con el arbol de `<base>:tareas`). `historia::raiz` exige tambien que el padre de `actualizar/formato-2` sea `<base>`; esta en el plan y en el doc del codigo, no en el ADR.

Sin hallazgos CRITICO ni IMPORTANTE en su parte: la nota del ADR coincide con el comportamiento comprobado. La referencia «`migracion-a-medias` hasta TASK-187e» en la nota de 187c es correcta: ese motivo ya no existe en `crates`.

## Regla 4D

- Duplicacion: cumple (`Previo` y `reanudar` no repiten los homonimos de `init` y `git/rama.rs`; `trailer` compartido con `construir`, sin segunda copia del literal)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (los dos mutantes puestos en rojo)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/migrar/aplicar.rs`, `historia.rs` y `migrar.rs` (fragmentos), solo para comprobar lo que afirma la nota del ADR y para mutar.
