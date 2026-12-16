# Informe de revision — TASK-064c (ronda 2)

- Commit revisado: 5927ea66ecfac99f47af493bd70dbe9efc79de97
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/criterio.rs (tests `historia_y_follow_cortos_en_rojo`, `tarea_en_formato_1_en_rojo`, `migrado`, `con_fichero`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

IMP-1 (ronda 1): verificado como corregido. Las cuatro mutaciones de la ronda 1 ponen en rojo
alguno de los dos tests nuevos, y ninguna deja la suite en verde:

- `historia += 1` en `criterio.rs:308`: rojo en `historia_y_follow_cortos_en_rojo`.
- `follow += 1` en `criterio.rs:309`: rojo en `historia_y_follow_cortos_en_rojo`.
- Quitar `&& self.formato2 == self.antes` de `verde()` (linea 195): rojo en `tarea_en_formato_1_en_rojo`.
- Quitar `.filter(|r| r.resto == "tarea.md")` del `commits_por_tarea` de la base (linea 297): rojo en `historia_y_follow_cortos_en_rojo`.

Sin hallazgos nuevos. Los CRITICO e IMPORTANTE de esta ronda no tienen ningun fallo que la correccion abra: el diff es solo de tests y de helpers de test.

## Reproduccion

- Clon: `feature/task-064-f9-2-taskctl-actualizar` en `5927ea66`, en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-064c-r2`, con `CARGO_TARGET_DIR` dentro. Carpeta borrada al terminar.
- Suite sobre el commit revisado:
  - `cargo test -p tc2 --lib migrar`: 40 passed.
  - `cargo test -p tc2 --test actualizar_proyecto`: 26 passed.
  - `cargo clippy -p tc2 --tests -- -D warnings`: sin avisos.
  - `cargo fmt -p tc2 -- --check`: sin diferencias.
- Build para `wasm32`: no aplica. El diff no toca codigo exportado con `#[wasm_bindgen]` ni tipos que crucen el limite JS-WASM.
- Mutaciones (una a una, restaurando el fichero tras cada una, con `rtk proxy` para ver los nombres de los tests):
  - M1 `historia += 1`: `historia_y_follow_cortos_en_rojo` FAILED (panic en criterio.rs:536).
  - M2 `follow += 1`: `historia_y_follow_cortos_en_rojo` FAILED (panic en criterio.rs:536).
  - M3 quitar `formato2 == antes` de `verde()`: `tarea_en_formato_1_en_rojo` FAILED (panic en criterio.rs:566).
  - M4 base sin filtro `tarea.md`: `historia_y_follow_cortos_en_rojo` FAILED (panic en criterio.rs:536).
  - Tras cada mutacion, `git checkout` del fichero y `git status` limpio.
- Observacion: la salida de `cargo test` pasa por el filtro de rtk y no lista los nombres; para los nombres se uso `rtk proxy`.

## Alcance

- Ficheros del diff de la ronda (`48d4df4c..5927ea66`) que casan con los patrones: `crates/tc2/src/migrar/criterio.rs`. El resto son documentos de tarea y revision, excluidos por `excluir_de_revision`.
- Limite JS-WASM: sin cambios de firma exportada, no aplica.

## Revisado sin hallazgos

- Helper `migrado`: devuelve la carpeta, el `Git`, la ruta y la historia que usan los tests; no cambia ningun test que ya existia salvo `evaluar_en_un_repo_real`, que ahora lo reutiliza.
- Helper `con_fichero`: worktree suelto con `--detach`, quitado con `--force` al terminar; no mueve refs. Se llama una sola vez por test, asi que el nombre fijo `wt` no colisiona.
- Asercion de `historia_y_follow_cortos_en_rojo` con toda la historia (`evaluar(...).verde()`): la misma base da verde, asi que el test distingue el caso corto del completo.
- Expectativas: los numeros de `historia`/`follow`/`formato2` salen de la base y de la historia construida, no de copiar la salida de la implementacion.

## Notas (fuera de la tabla, no abren ronda)

- El nombre `wt` del worktree de `con_fichero` es fijo: si un test futuro lo llamara dos veces, colisionaria. Hoy no ocurre. MENOR, no requiere cambio.

## Regla 4D

- Duplicacion: cumple (el helper `migrado` quita la copia del montaje de `evaluar_en_un_repo_real`).
- Desviacion: cumple (sin cambios de firma publica).
- Diluvio: cumple (sin abstracciones nuevas mas alla de dos helpers de test).
- Disfraz: cumple (ambos tests comprueban valores concretos y fallan con las mutaciones).

## Lecturas fuera del contexto permitido

ninguna
