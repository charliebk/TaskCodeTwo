# Informe de revision — TASK-166 (ronda 1)

- Commit revisado: 6ebdc42bd7ce8a9740838ee7ed5fb2828e7e7c6c
- Revisor: code-quality-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:585 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — La adenda de 4D-85 no menciona la regla `pull` exige `--ff-only`, que es de lista permitida
- Donde: docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:585 y crates/tc2/src/git/puerto.rs:613-615.
- Que pasa: la adenda clasifica los argumentos del puerto como lista prohibida y dice que «las formas exactas sí son lista permitida» y nombra solo `update-ref` y las entradas por stdin. Pero `comprobar_argumentos` tiene otra regla de lista permitida que la adenda no cita: `pull` se rechaza si no lleva `--ff-only` (`puerto.rs:613`). Es una forma exigida, no un argumento prohibido, asi que la frase «los argumentos van con lista prohibida por subcomando» queda incompleta para `pull`. No es falsa en lo que enumera, pero quien use la adenda como inventario de lo que el puerto exige se deja `pull --ff-only`.
- Reproduccion: lectura cruzada de `puerto.rs:585-620` frente al texto de la adenda; no hay comportamiento que ejecutar (es un fallo de documentacion).
- Impacto: ninguno en tiempo de ejecucion; la adenda no es el inventario completo que aparenta.
- Sugerencia: anadir «y `pull` solo con `--ff-only` (`puerto.rs:613`)» a la frase de las formas exactas.

## Regla 4D

- Duplicacion: cumple (la adenda no repite otra decision del ADR: la decision 3 y la adenda de TASK-127 se citan, no se copian; las constantes citadas existen una sola vez en `puerto.rs`)
- Desviacion: cumple (el diff de mi parte es una sola linea de adenda, dentro del alcance 4D-85 de la tarea)
- Diluvio: cumple
- Disfraz: cumple (la adenda no promete una proteccion: describe el codigo y deja dicho que pasar a lista permitida es otra decision)

## Alcance

Ficheros de mi parte del diff (los que no son Rust): `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md` (una linea anadida, la adenda de 4D-85). La peticion no lista ninguno bajo `crates/tc2/tests/fixtures/`; el resto del diff (Rust y la carpeta de tareas) corresponde a otros revisores o esta excluido. Profundidad: a fondo sobre la adenda, contrastada linea a linea con `puerto.rs`; no he revisado el codigo Rust de las demas tareas del diff.

## Reproduccion

- No hizo falta clonar ni compilar: el diff de mi parte es documentacion y la verificacion es cruzada contra el codigo real del repo original, solo lectura (sin checkout, commit, reset ni stash). La suite completa la ejecuta otro revisor.
- Comprobado contra `crates/tc2/src/git/puerto.rs` (rama en HEAD 6ebdc42):
  - `enum Subcomando` en `puerto.rs:22`: correcto.
  - `es_prohibido_solo` en `puerto.rs:653-686`: correcto (el bloque abre en 653 y cierra en 686). Su contenido coincide con la lista de la adenda: `--force*` en todos; `push -f/-d/--delete/--mirror/--prune/--all/+/:`; `branch -f/-d/-D/-m/-M/-c/-C` (ademas de `--delete/--move/--copy`); `worktree -f`; `tag -d/-f/-s/-u`; `merge --abort`; `commit --amend` y las firmas (`-S`, `--gpg-sign`; en `commit-tree` tambien); `read-tree -u/-m/--reset/--prefix`. Las formas largas que la adenda abrevia (`--sign`, `--local-user`, `--delete`) estan cubiertas por la misma regla.
  - `es_prohibido` en `puerto.rs:642`: correcto; despliega los grupos de opciones cortas (`-qf` es `-q -f`) y `-mfoo` se despliega en `-m -f -o -o`, de modo que `branch -mfoo` queda prohibido («cierra ante la duda»).
  - `forma_de_update_ref` en `puerto.rs:624`: correcto; acepta `<ref> <nuevo> [<viejo>]` y `-d <ref> <viejo>` solo bajo `PREFIJO_REFS_PROPIAS` (`puerto.rs:131`).
  - `ejecutar_firmado`: la firma solo la pone esa funcion (`FIRMA`, `puerto.rs:577`).
- ADR: la decision 3 (`F1-4...md:424`) dice que «la PoC lo comprueba con una lista permitida de subcomandos y argumentos» y el resultado B2b (`:256-276`) habla del detector de la PoC; la adenda lo reinterpreta bien (la frase se refiere al detector, no al puerto). La adenda de TASK-127 esta en `:579`, como se cita. La fecha de la adenda (2026-11-28) coincide con la del dia.

## Revisado sin hallazgos

- Todos los numeros de linea y nombres de funcion citados en la adenda coinciden con el codigo.
- La afirmacion «solo se lanza lo que nombra `enum Subcomando`» es cierta: `comprobar_argumentos` y el resto del puerto reciben un `Subcomando`, no una cadena libre.
- La conclusion de la adenda (pasar los argumentos a lista permitida es una decision aparte) es coherente con el alcance de TASK-166 y no introduce una promesa nueva.
- Formato: la adenda sigue el estilo de las demas (`- Adenda (fecha, TASK, id): ...`) al final de la seccion de adendas de F2-3.

## Lecturas fuera del contexto permitido

- crates/tc2/src/git/puerto.rs (lineas 15-40 y 560-710): el contexto permitido solo incluia el ADR, pero la peticion y el encargo piden contrastar la adenda con el codigo real que describe.
- tareas/04-terminadas/TASK-164/revision/informe-revision-1-rust-wasm-reviewer.md: como modelo de formato del informe, por encargo.
