# Informe de revision — TASK-209e (ronda 1)

- Commit revisado: accedff8166b359b26a93b7be82a5072d3e510d3
- Revisor: rust-wasm-reviewer (general-purpose, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/tests/referencia.rs:350-357 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

- MEN-1: la asercion de la frase vieja distingue mayusculas. Anteponer «Un merge a mano lo deja sin cerrar. » en `docs/guia.md` deja el test VERDE; con minuscula («Ojo: un merge a mano lo deja sin cerrar.») ROJO en `referencia.rs:356`. Limite del patron literal, que el plan ya aceptaba.

Reproduccion: clon propio `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-209e-rust` en accedff8, target propio, borrado al terminar y limpio. Sin `--ignored`, sin `claude`, sin push.
- `cargo fmt --check`: 0. `cargo clippy -p tc2 --test referencia --locked -- -D warnings`: 0.
- `cargo test -p tc2 --test referencia --locked`: 7 passed, 0 failed. Las dos guias en 100 lineas.
- Mutaciones (restauradas): frase vieja en `guia.en.md` ROJO (:356); en `guia.md` en minuscula ROJO; sin `modo_revision: local` en cada guia ROJO (:361); sin `--informe` en cada guia ROJO (:361); sin `no-soportada` en cada guia ROJO (:345); frase vieja con mayuscula inicial VERDE (MEN-1).
- Tramos del test correctos (`## 5` hasta el siguiente `\n#`; tramo de `finish`); CRLF normalizado. Texto de las guias conforme a lo decidido por Carlos. Sin cambios de produccion ni de wasm.

## Regla 4D

- Duplicacion: cumple (se extiende `guias_dicen_lo_que_exige_a_la_persona` sobre `GUIAS`)
- Desviacion: cumple
- Diluvio: cumple (20 lineas, sin abstraccion nueva)
- Disfraz: cumple (8 mutaciones en rojo)

## Lecturas fuera del contexto permitido

- `docs/guia.md` y `docs/guia.en.md`: para mutar las aserciones y comprobar el texto.
