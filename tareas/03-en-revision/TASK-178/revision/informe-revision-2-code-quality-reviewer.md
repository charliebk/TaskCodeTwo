# Informe de revision — TASK-178 (ronda 2)

- Commit revisado: 6357edca
- Revisor: code-quality-reviewer (agente general-purpose, haiku, verificacion acotada)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/prompt.rs:157 | implementacion |
| IMP-2 | IMPORTANTE | corregido | xtask/src/workflows.rs:2370 | implementacion |

Sin hallazgos nuevos.

- IMP-2: los cuatro mutantes del workflow dan rojo en `el_workflow_del_revisor_pasa_el_lint`: sin `|| :`, sin `cd base &&`, la comprobacion cambiada por `-n` y `candidatos=()`.
- IMP-1: el mutante sin `dato::bloque` da rojo en `el_prompt_cerca_cada_dato_y_acaba_en_lo_que_devuelves`.
- `Partes::candidatos()` es el unico punto de filtrado: el prompt y la linea de estado no pueden discrepar.

Reproduccion del revisor: clon propio. Pasan `xtask workflows` (29) y `tc2 hallazgos` (44). No se corrio la suite completa.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `xtask/src/workflows.rs` (el arnes de mutaciones), `dato.rs`, `revision-ia.yml` 317-459 y `.taskcode/config.yml`.
