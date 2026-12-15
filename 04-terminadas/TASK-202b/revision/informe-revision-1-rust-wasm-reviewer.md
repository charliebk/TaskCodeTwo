# Informe de revision — TASK-202b (ronda 1)

- Commit revisado: b0e017bd57aa982017b50e46e091047d94904c22
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | xtask/src/workflows.rs (`revisoras_del_propio_tc2`) | implementacion |
| MEN-1 | MENOR | corregido | xtask/src/workflows.rs (`revisoras_del_propio_tc2`) | implementacion |
| MEN-2 | MENOR | corregido | xtask/src/workflows.rs (`cada_mutacion_del_revisor_da_su_error`) | implementacion |

- IMP-1: la regla lee linea a linea con `split_once(':')` y se esquiva con YAML valido: `with: {persist-credentials: false, repository: evil/x, ref: ..., path: tc2-src}` (flujo), `"repository": evil/x` (clave con comillas), `Repository: evil/x`, `inputs: {plugin-repo: {type: string}}`, `"plugin-repo":` — todas dan `lint_revision == []` sobre el workflow real. Correccion: regla estructural sobre el arbol de `leer_yaml` (checkouts y `on.workflow_call.inputs`). Un `git clone`/`gh repo clone` en `run:` tampoco se detecta (fuera de la regla).
- MEN-1: falsos positivos con valores equivalentes (comentario al final, comillas, mayusculas, `plugin-x:` dentro de un `run:`); un `PLUGIN:` dentro de un `run:` cuenta como el real.
- MEN-2: las 5 mutaciones nuevas solo cubren el formato de bloque.

Reproduccion: clon de la rama, `cargo test -p xtask --locked` 58 ok, fmt y clippy limpios; test temporal con ~20 variantes del workflow real sobre `lint_revision` (revertido); clon borrado.

Nota del orquestador: el revisor propuso aprobada-con-correcciones, pero con un IMPORTANTE abierto la regla de rondas exige corregir y verificar; el veredicto queda en cambios-solicitados para que la correccion pase por una ronda de verificacion.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-2

## Lecturas fuera del contexto permitido

- .github/workflows/revision-ia.yml: para las mutaciones sobre el workflow real.
- xtask/src/workflows.rs fuera del diff (`mutaciones_dan_su_error`, `leer`).
