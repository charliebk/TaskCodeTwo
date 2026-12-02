# Informe de revision — TASK-170c (ronda 1)

- Commit revisado: fae8307bcbf2ad74a0b0c82d7a376b9ec7cc462f
- Revisor: rust-wasm-reviewer (agente independiente, clon propio en %LOCALAPPDATA%\pruebas-claude, borrado al terminar)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/orden.rs:782 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/git/diff.rs:58 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/regla4d/duplicacion.rs:174 | plan |
| MEN-2 | MENOR | aceptado | crates/tc2/src/regla4d/duplicacion.rs:65 | plan |
| MEN-3 | MENOR | aceptado | crates/tc2/src/regla4d/duplicacion.rs:175 | implementacion |
| MEN-4 | MENOR | aceptado | crates/tc2/src/hallazgos/orden.rs:150 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

## Verificacion de la ronda

- `cargo test -p tc2 --lib -- regla4d:: hallazgos:: git::`: 73 passed, 0 failed (salida filtrada, con `rtk proxy`). `cargo test -p tc2 --test hallazgos`: 11 passed. Sin «Acceso denegado» ni lentitud de entorno (la primera compilacion tardo ~1 min).
- Sonda con el binario `tc2` real sobre repos temporales: codigo 0 en todos los caminos de la orden (copia real, `--json`, lista vacia, sin repo, repo sin commits, `--base` inexistente, blob no UTF-8 en la base, 400 MB en la base). No hay panics: los indices usan `get`/`windows`/`checked_add`/`wrapping_sub`, los blobs pasan por `from_utf8_lossy`. El unico codigo distinto de 0 es el de `uso` (argumentos), que el plan acepta.
- Inyeccion por `--base`: `--output=x`, `a b`, vacio, `-x`, `a;b`, `HEAD^{/x}` y `$(id)` dan `uso motivo=base-invalida` (codigo 2) sin tocar el repo; `es_ref` los corta antes de llegar a git y `texto_de_rama` no pasa `--end-of-options`, pero con ese filtro no hace falta.
- Mutantes (16, en el clon, con rutas absolutas): matados LINEAS=5, FORMAS=3, sin colapso de tramos, `fuera` a false, ORIGINALES=2, sin tope en Markdown, sin aviso (`?` en lugar de `ok`), `previo=None`. Supervivientes y su lectura en MEN-3: misma ruta no excluida, hueco de numeracion que no corta, tope de blob quitado, tope de la lista `--json` quitado. Sin efecto por equivalentes: FORMAS=5 (mas estricto, ningun test fija el limite superior) y el `retain(!fuera)` de la orden (el filtro de `candidatos()` ya lo cubre). El mutante de `uses:` solo quito una de las dos ramas (`uses: ` y no `- uses: `), asi que no es concluyente.

## IMP-1 — un blob grande de la base se lee entero en memoria, aunque `TOPE_BLOB` lo descarte

`leer_candidatos` (orden.rs:782) pide todo el arbol de `merge-base` (menos `tareas/`) con un `cat-file --batch`, que vuelca en memoria el stdout completo y, ademas, una `String` por blob (`partir_batch` hace `from_utf8_lossy(...).into_owned()`); el limite `TOPE_BLOB` de 512 KiB y la comprobacion de NUL (duplicacion.rs:175) se aplican despues, cuando el coste ya esta pagado. El plan decia «tope por blob, salto de binarios» como contencion del coste.

Reproduccion: repo con `src/a.rs` y un `grande.dat` aleatorio de 400 MB en la base, y la rama copiando `a.rs` a `src/y.rs`: `tc2 hallazgos candidatos --base grande` tarda 6,0 s y llega a 1459 MB de pico de memoria (solo el proceso `tc2`; sin `grande.dat` en la base, 0,3 s y 8 MB). En un repo con assets, modelos o `.zip` versionados de cientos de MB el pico puede agotar la memoria y matar el proceso, es decir, salir con codigo distinto de 0, lo que contradice el criterio «los candidatos nunca hacen fallar ninguna orden».

Arreglo posible: `ls-tree -r -l -z` (da el tamano) para dejar fuera antes de leer los blobs de mas de `TOPE_BLOB`, o un `cat-file --batch-check` previo; en ambos casos con un tope tambien para la suma.

## IMP-2 — con `diff.mnemonicPrefix` (o `diff.noprefix`) la ruta del candidato sale mal

`texto_de_rama` (diff.rs:58) no fija los prefijos del diff y `Diff::leer`/`ruta_nueva` solo quitan `b/`. Con `git config diff.mnemonicPrefix true` (ajuste habitual), un diff contra el worktree usa `w/`, y la orden escribe `w/src/c.rs:1` ~ `src/a.rs:1` (reproducido con el binario). Efectos: la ruta del hallazgo no existe, y la exclusion de «misma ruta» (duplicacion.rs:182) deja de funcionar: con `src/a2.rs` que repite `src/a.rs` dos veces sigue saliendo, pero cualquier modificacion de un fichero existente cuyas lineas nuevas repitan un bloque suyo anterior saldra como duplicado de si mismo (`w/x.rs` != `x.rs`). Con `diff.noprefix` tambien se pierde la distincion para una carpeta real `b/`.

Arreglo: pasar `--src-prefix=a/ --dst-prefix=b/` junto a `--no-color` en `texto_de_rama`.

## MEN-1 — un fichero movido o renombrado sale como copia de si mismo

Con `--no-renames` un `git mv src/a.rs src/nuevo/a.rs` da `src/nuevo/a.rs:1` ~ `src/a.rs:1` (reproducido): el original esta borrado en el diff, pero sigue en el corpus del `merge-base`, y `n.ruta != ruta` solo evita la misma ruta. El plan acepto «ruido de codigo movido», pero para el caso entero es barato: ignorar como original los ficheros que el diff borra (`+++ /dev/null`, que `Diff` ya descarta pero no expone) o los que `diff --name-status` da como `D`.

## MEN-2 — cabeceras de licencia y comentarios pasan el filtro de formas

`normalizar` solo descarta lineas sin letras ni digitos; un bloque de 6 lineas de comentario (cabecera de licencia, mismos `//` con palabras) tiene mas de 4 formas y sale como duplicacion (reproducido: `src/l2.rs:1` ~ `src/l1.rs:1` con una cabecera Apache de 6 lineas). Un bloque de 6 `use` iguales si se filtra. Ruido evidente para un revisor; el plan no lo contemplo. Una opcion es no contar lineas que empiecen por `//`, `#` o `*` al formar bloques.

## MEN-3 — cuatro limites sin test que los mate (y el de tamano, sin test alguno)

Mutantes supervivientes: quitar `&& n.ruta != ruta` (el plan prometia un test de «sin excluir la misma ruta» y no esta), cambiar el corte por hueco de numeracion de `tramos`, quitar `texto.len() > TOPE_BLOB` (duplicacion.rs:175, sin test de blob grande ni con NUL) y quitar el `take(TOPE)` de la lista `--json` (orden.rs:~757; el tope solo se prueba en Markdown). La autorrevision dice «9 tests mutados, los 9 en rojo» y no cita estos. Suficiente con un test por limite.

## MEN-4 — `--base HEAD~1` o `origin/develop^` salen con `uso` y codigo 2

`es_ref` (orden.rs:620, compartido) rechaza `~`, `^` y `@`; `candidatos --base HEAD^{/x}` da `uso motivo=base-invalida`, codigo 2. Coherente con las demas subordenes y con el plan («solo un error de argumentos da `uso`»), pero quien llame con `develop~10` (la propia sonda de la autorrevision habla de bases `develop~10/~40/~120`) tendra un fallo donde el criterio dice «nunca fallar». Decidir si `candidatos` degrada a `aviso=base-invalida` o se documenta que solo acepta nombres de rama o etiqueta.

## Regla 4D

- Duplicacion: cumple (reutiliza `listar_arbol`, `leer_blobs`, `Diff::leer`, `exigir`, `opciones`, `es_ref`; no se encontro lector nuevo equivalente)
- Desviacion: IMP-1 (el plan prometia contener el coste por blob y el tope no evita leerlo)
- Diluvio: cumple
- Disfraz: cumple (los supervivientes de MEN-3 son tests ausentes, no tests que finjan cubrir)

## Lecturas fuera del contexto permitido

- crates/tc2/src/git/estado.rs (`listar_arbol`, `leer_blobs`, `partir_batch`): para medir el coste de IMP-1 y descartar panics por UTF-8 o por la salida de `cat-file`; encontre que todo blob se lee entero y se convierte con `from_utf8_lossy`.
- crates/tc2/src/git/puerto.rs (`comando`): para ver que `-c` fija el `Git` (solo `color.ui` y `core.quotepath`); no fija prefijos de diff (IMP-2).
- crates/tc2/tests/hallazgos.rs (cabecera): para ver si la orden tiene prueba de integracion; no hay ninguna de `candidatos`, solo las unitarias.

Veredicto propuesto: aprobada-con-correcciones (corregir IMP-1 e IMP-2; los MENORES se documentan y se aceptan salvo MEN-1, que es una linea).
