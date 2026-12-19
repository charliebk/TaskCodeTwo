# Informe de revision — TASK-178 (ronda 2)

- Commit revisado: 6357edca
- Revisor: rust-wasm-reviewer (agente general-purpose, haiku, verificacion acotada)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-3 | MENOR | aceptado | xtask/src/workflows.rs:2370 | implementacion |
| MEN-4 | MENOR | abierto | crates/tc2/src/hallazgos/prompt.rs:121 | implementacion |

Verificacion de la ronda 1:
- IMP-1 (la cerca): corregido. Muere el mutante sin `dato::bloque`.
- IMP-2 de calidad (el lint): corregido. Las cuatro mutaciones dan rojo.
- MEN-1: corregido. Muere el mutante que decide por el texto.
- MEN-2: corregido en el codigo.

**MEN-3: el lint comprueba subcadenas y no el orden.** Si el bloque de candidatos se mueve detras del bucle de los prompts, xtask sigue en verde.

**MEN-4: ningun test fija el texto nuevo de la seccion.**

Reproduccion del revisor: clon propio. `cargo test --locked --workspace` da codigo 0, y 3 mutantes; sobrevive el del orden (MEN-3).

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-3 y MEN-4

## Lecturas fuera del contexto permitido

- Los informes de la ronda 1, `dato.rs`, el paso de candidatos de `revision-ia.yml` y `tests/hallazgos.rs`.

## Estado de los hallazgos

- MEN-3, aceptado: el lint del workflow comprueba piezas en todo el fichero, igual que las demas reglas de `rondas_en_el_workflow`. Comprobar el orden exigiria analizar el script de bash, y el paso solo tiene un sitio razonable para el bloque.
- MEN-4, corregido en be4966f6: el test de unidad exige la frase «Son de todo el PR: anota solo los de ficheros de tu diff».
