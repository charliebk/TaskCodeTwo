# Informe de revision — TASK-192 (ronda 2)

- Commit revisado: c153e78cd7e1a34cbc6da1912d5d26d5ab204c58
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/git_binario.rs:105 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/git/puerto.rs:881 | implementacion |
| MEN-1 | MENOR | aceptado | tareas/03-en-revision/TASK-192/tarea.md (criterio 2) | especificacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

### IMP-1 — corregido (verificado por lectura)

El test `un_hook_en_la_raiz_de_la_unidad_no_corre_con_guardar` ya no se presenta como prueba del valor nuevo. Su doc comment (git_binario.rs) y la adenda de F1-8 dicen ahora que es un control de no regresion: pasa tambien con `/dev/null` porque Git 2.56 para Windows no ejecuto el hook alli, y que la red del valor nuevo es el unitario `git::puerto::tests::los_hooks_se_buscan_bajo_un_fichero`. Esto coincide con la evidencia de la ronda 1 (la mutacion `if true` deja el test en verde; la mutacion con letra `X:\dev\null` lo pone en rojo), asi que la etiqueta es exacta y no hay disfraz.

Basta para el hallazgo, con dos matices que no abren ronda:
- El nombre del test sigue prometiendo "no corre con guardar" como garantia general. El comentario lo acota; un renombrado seria mas claro, pero no es necesario.
- Criterio 2 de la tarea: el test es trivialmente verdadero con Git 2.56 y no demuestra el arreglo. Esto es MEN-1, ya aceptado; debe quedar dicho en el `## Resultado` de tarea.md, que aun no existe.

### IMP-2 — corregido (no ejecutado en Linux ni macOS; verificado por lectura)

`los_hooks_se_buscan_bajo_un_fichero` ahora asserta `padre.exists() && !padre.is_dir()`. Razonamiento por lectura del codigo:
- Linux/macOS: `ruta_sin_hooks()` es `/dev/null`; `/dev/null` existe y no es directorio, asi que la primera asercion pasa; la segunda (`assert_eq` con `ruta_sin_hooks()`) pasa si `rev-parse` devuelve `/dev/null/pre-commit`, que es el comportamiento de git con un hooksPath absoluto.
- Windows: `ruta_sin_hooks()` es el propio ejecutable, que existe y no es directorio; el cambio no altera ese caso. Con la mutacion `/dev/null` el padre no existe en Windows y la asercion cae, como antes.

No se ha ejecutado el unitario en Linux ni macOS en esta ronda: la peticion pide lectura y no trae verificacion de la ronda. Queda como caso a confirmar en CI (`ubuntu-latest`, `macos-latest`), no como hallazgo.

### MEN-1 — aceptado

Sin cambios respecto a la ronda 1. Condicion de cierre: el `## Resultado` de tarea.md debe recoger que el criterio 2 se cumple de forma trivial (Git 2.56 no ejecutaba el hook tampoco antes del cambio) y que la prueba de comportamiento real no es reproducible; el criterio 1 es el que sostiene el cambio.

### Verificacion del diff de la ronda (sin hallazgos nuevos)

Se busco el fallo que la correccion podria abrir y no aparece ninguno:
- El cambio de `is_file()` a `exists() && !is_dir()` acepta cualquier no-directorio existente, pero la asercion `assert_eq` con `ruta_sin_hooks()` sigue fijando el valor exacto: no hay hueco.
- Los cambios de comentarios y de la adenda no alteran codigo ejecutable. `sin_hooks()` y `ruta_sin_hooks()` no han cambiado.
- El texto de la adenda y del comentario ya no afirma como hecho el `C:\dev\null` de N3: lo atribuye a la auditoria. Coherente con la evidencia.

### Notas (no abren ronda)

- `docs/adr/F1-8-seguridad-modelo-de-amenazas.md:989`: "Fuera de Windows sigue `/dev/null`, que allí es un fichero." Es inexacto: `/dev/null` es un dispositivo de caracteres, no un fichero (el propio comentario del unitario lo llama dispositivo). La frase es anterior al diff de esta ronda (linea de contexto, no tocada). Cosmetico en docs.
- `crates/tc2/src/git/puerto.rs` (comentario de `sin_hooks`): salto de linea sobrante tras "se usa el" ("se usa el / propio ejecutable"). Cosmetico.
- Pendiente de la tarea (no de codigo): tarea.md no tiene aun `## Resultado`. Debe recoger MEN-1 y la limitacion de IMP-1 antes de cerrar.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple (solo comentarios y una asercion cambiados)
- Disfraz: cumple (IMP-1 corregido: el test se declara control de no regresion, no prueba del valor nuevo)

## Lecturas fuera del contexto permitido

ninguna
