# Informe de revision — TASK-180a (ronda 2)

- Commit revisado: 0b5eddb0
- Revisor: code-quality-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-N1 | MENOR | abierto | xtask/src/workflows.rs:3287 | implementacion |
| MEN-N2 | MENOR | abierto | .github/workflows/carril.yml:173 | implementacion |
| MEN-N3 | MENOR | abierto | .github/workflows/carril.yml:136 | implementacion |

**MEN-N1:** la correccion de IMP-2 anade el veto `steps.` sin mutacion que lo cubra; quitarlo de la lista deja la suite en verde (solo se muta `needs.`).

**MEN-N2:** la correccion del delimitador aleatorio no tiene prueba; el mutante `FIN_CARRIL` fijo deja la suite en verde.

**MEN-N3:** sin rama de estado, el `echo` dice «el carril va sin tarea», pero ahora una rama `task-NNN` sin tarea legible da rojo.

## Verificacion de la ronda 1

- IMP-1: corregido. `cargo test -p xtask` entero 56/56; `el_check_carril_falla_cerrado` ejecuta los `run` con `git`, `tc2` y `gh` de pega; mutantes M1, M2 y M3 rojos.
- IMP-2: corregido en parte. El veto existe y la suite pasa con el; quitar `needs.` lo detecta, quitar `steps.` no (MEN-N1).

## Notas (no abren ronda)

- El doc del campo `sin_head` decia que solo veta `inputs.`.
- `${{ toJSON(needs) }}` esquivaria el veto por texto y `cat needs.txt` daria falso positivo; deducido, no ejecutado. El workflow actual no los dispara.

## Reproduccion

- Clon limpio con `CARGO_TARGET_DIR` propio; `cargo test -p xtask` 56/56; mutantes M1 a M6. Carpeta borrada.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-N1 y MEN-N2 (huecos de prueba de la correccion)

## Lecturas fuera del contexto permitido

ninguna

## Estado de los hallazgos

- MEN-N1, corregido en 88612e0e: el test del lint mete `steps.x.outputs.titulo` en el `run` de `publicar` y espera `steps. en run`. Quitar `steps.` del veto lo deja rojo. El doc de `sin_head` ya nombra los tres.
- MEN-N2, corregido en 88612e0e: `el_check_carril_falla_cerrado` comprueba `resumen<<FIN_` y que no salga `FIN_CARRIL`; el mutante del delimitador fijo muere.
- MEN-N3, corregido en 88612e0e: el mensaje dice «una rama de tarea (task-NNN) dara el check en rojo». Ademas, una tarea troceada ya no da rojo (MEN-1 del informe de Rust de esta ronda).
- Nota de `toJSON(needs)`: aceptada como limite del lint por texto; se anota en el Resultado.
