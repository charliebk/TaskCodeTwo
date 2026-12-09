# Informe de revision — TASK-180a (ronda 2)

- Commit revisado: 0b5eddb0
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/seleccion/carril.rs:125 | implementacion |
| MEN-2 | MENOR | abierto | .github/workflows/carril.yml:174 | implementacion |

La revisora no abrio hallazgos nuevos en la tabla; sus dos notas fuera de la tabla se registran aqui como MENORES para dejar constancia de su correccion:

**MEN-1 (nota 1): una tarea troceada da el check en rojo.** Con el rojo de MEN-2 de la ronda 1, una rama `fix|feature|hotfix/task-NNN-...` cuya tarea no se lee da rojo. Las partes de un troceo comparten la rama del padre: `fix/task-180-...` da `TASK-180`, que ya no existe (solo `TASK-180a` y `TASK-180b`). Tambien el mensaje «el carril va sin tarea» del paso «Head del PR como dato» quedo obsoleto.

**MEN-2 (nota 2): el delimitador aleatorio no tiene test.** El mutante M4 (delimitador fijo `FIN_CARRIL`) sobrevive.

## Verificacion de la ronda 1

- IMP-1 (falla cerrado) y MEN-2 (logica del workflow): `el_check_carril_falla_cerrado` ejecuta los `run` reales; mutantes M1 (sin la condicion de tarea no leida), M2 (`||` en publicar), M3 (sin `needs.` en el veto) y M5 (`if: success()`) rojos.
- MEN-1: `usos_de_carril` comprueba codigo 2 y cada motivo.
- MEN-4: el doc de `carril.rs` coincide con `config::BASE = "origin/develop"`.

## Reproduccion

- Clon con `CARGO_TARGET_DIR` propio: `--test carril` 4 pasan, `xtask carril` 2 pasan, `fmt --check` limpio. Carpeta borrada.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple salvo el delimitador (MEN-2)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/config/mod.rs:42`, `seleccion/carril.rs` fuera del hunk, `ls tareas/*/` y `git branch -a` del clon, y el contexto de `tests/carril.rs`.

## Estado de los hallazgos

- MEN-1, corregido en 88612e0e y fbd4a2ca: `declarado_de` en `seleccion/carril.rs`. Si la tarea de la rama no existe, toma el mayor carril de sus partes (`TASK-NNNa`, `TASK-NNNb`...). Lo prueba el test `tarea_troceada_toma_el_carril_de_sus_partes`, con una parte fix y otra feature que dan funcionalidad; sin padre ni partes, el aviso sigue. Los mutantes de quitar las partes, `min` en vez de `max` y quedarse solo con la parte a mueren. El mensaje del paso pasa a «una rama de tarea (task-NNN) dara el check en rojo».
- MEN-2, corregido en 88612e0e: `el_check_carril_falla_cerrado` comprueba `resumen<<FIN_` y que no salga `FIN_CARRIL`; el mutante del delimitador fijo muere.
