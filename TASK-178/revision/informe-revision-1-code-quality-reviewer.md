# Informe de revision — TASK-178 (ronda 1)

- Commit revisado: 213478ee
- Revisor: code-quality-reviewer (agente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/prompt.rs:157 | implementacion |
| IMP-2 | IMPORTANTE | corregido | xtask/src/workflows.rs:2370 | implementacion |
| MEN-1 | MENOR | abierto | crates/tc2/src/hallazgos/orden.rs:991 | implementacion |

Veredicto del revisor: aprobada-con-correcciones. Se registra `cambios-solicitados` por los IMPORTANTES, para que una ronda 2 los verifique.

**IMP-1: nada comprueba que los candidatos vayan cercados.** Es el mismo hallazgo que el IMP-1 de rust.

**IMP-2: el lint de xtask no protege el criterio 2 en el workflow.** Estos mutantes dejan los tests de xtask en verde:
- quitar `|| :`, con lo que, por `set -eu`, un tc2 sin `--head` pararia todos los prompts;
- cambiar la comprobacion de la primera linea;
- cambiar `candidatos=(--candidatos ...)` por `candidatos=()`;
- quitar `cd base &&`.

**MEN-1: `candidatos=si` se deduce del texto del prompt.** Es el mismo hallazgo que el MEN-1 de rust.

Reproduccion del revisor:
- Clon propio. Pasan `--lib candidatos` (7) y `xtask workflows` (29), y el test de CLI y el del prompt estan en verde.
- Simulo un clon `base` con el head solo como commit: salen los candidatos del head.
- Un SHA inexistente da `aviso=sin-diff`, y un `--head ""` da `uso`. En los dos casos el workflow no pasa `--candidatos`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1 e IMP-2

## Lecturas fuera del contexto permitido

- `orden.rs`, `prompt.rs`, `git/diff.rs`, `xtask/src/workflows.rs`, `tests/hallazgos.rs`, y los pasos del workflow de fetch y `set -eu`.

## Estado de los hallazgos

- IMP-1, corregido en ec02f162 (ver el informe de rust): el test exige el `dato::bloque` de los candidatos hostiles, y el mutante sin cerca muere.
- IMP-2, corregido en c10e45a1: el lint exige la linea entera `(cd base && tc2 hallazgos candidatos ... --head "$HEAD_SHA") > "$salida/candidatos.md" 2>/dev/null || :`, la comprobacion `= "## Candidatos 4D"` y `candidatos=(--candidatos "$salida/candidatos.md")`. Los cuatro mutantes del revisor estan en `cada_mutacion_del_revisor_da_su_error` y dan rojo.
- MEN-1, corregido en ec02f162 (ver el informe de rust): lo decide `Partes::candidatos()`.
