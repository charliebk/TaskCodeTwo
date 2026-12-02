# Informe de revision — TASK-170c (ronda 2)

- Commit revisado: 257eadb9e3c18de3300715be1507f3bfb49a15c1
- Revisor: rust-wasm-reviewer (agente independiente, verificacion acotada de IMP-1, IMP-2 y MEN-1)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/orden.rs:782 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/git/diff.rs:58 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/hallazgos/orden.rs:786 | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/orden.rs:786 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**IMP-1 (corregido).** `listar_arbol_hasta` filtra por el tamano que da `ls-tree -l` antes de leer blobs, y `leer_candidatos` solo lee los blobs de esas rutas. Verificado por lectura del codigo y con el test `git::estado::tests_stdin::listar_arbol_hasta_filtra_por_tamano_sin_leer` (verde; cubre el tope exacto y el de un byte mas, en subcarpeta). El parseo es correcto: `c.nth(1)` salta el modo y devuelve el tipo, `c.nth(1)` tras el objeto devuelve el tamano; los submodulos (tipo `commit`) quedan fuera. No he medido memoria ni tiempo del binario grande: la correccion se verifica por diseno y por test, no por medicion.

**IMP-2 (corregido).** Reproducido: sin `--src-prefix=a/ --dst-prefix=b/` el test `candidatos_con_prefijos_mnemonicos_y_fichero_movido` falla y la salida trae `w/scripts/d.sh`, `w/src/c.rs`, `w/src/nuevo/a.rs`. Con la correccion pasa y la salida es la esperada. El cambio se revirtio tras la prueba (arbol limpio).

**MEN-1 (corregido en su sintoma, pero abre IMP-3).** Reproducido: con un `git mv src/a.rs src/nuevo/a.rs` sin commitear, sin el filtro `!diff.borra(r)` aparece el falso positivo `src/nuevo/a.rs:1 ~ src/a.rs:1`. Con la correccion desaparece. El test `candidatos_con_prefijos_mnemonicos_y_fichero_movido` no cubre este caso (no hay ningun fichero copiado), por eso no lo detecta.

**IMP-3 (nuevo, IMPORTANTE, abierto, introducido por la correccion de MEN-1).** Al quitar del corpus los ficheros que el diff borra, se pierde la deteccion de una copia real: si se mueve `src/a.rs` a `src/nuevo/a.rs` y se crea `src/copia.rs` con su mismo contenido, el resultado es el siguiente.

- Antes de la correccion (mutado): `src/copia.rs:1 ~ src/a.rs:1` y `src/nuevo/a.rs:1 ~ src/a.rs:1` (la segunda es el falso positivo de MEN-1).
- Con la correccion: solo `scripts/d.sh:2 ~ scripts/b.sh:2`. `src/copia.rs` ya no aparece, aunque su contenido sigue en la rama (en `src/nuevo/a.rs`).

Es un falso negativo en un refactor normal (mover un modulo y extraer una copia). Causa: `candidatos` compara solo lineas nuevas contra el corpus de la base (`crates/tc2/src/regla4d/duplicacion.rs`, fuera del contexto permitido), y el original ya no esta en el corpus. Reproduccion: test temporal `repro_r2_movido_y_copiado` (no commiteado, revertido). Sugerencia de correccion, no impuesta: conservar `src/a.rs` en el corpus y descartar como candidato el fichero nuevo que es renombre de un borrado (`src/nuevo/a.rs`), en vez de quitar el original; y añadir un test con la copia.

## Alcance

- Ficheros del diff que casan con los patrones de la skill: `crates/tc2/src/git/diff.rs`, `crates/tc2/src/git/estado.rs`, `crates/tc2/src/hallazgos/mod.rs`, `crates/tc2/src/hallazgos/orden.rs`. Ningun `Cargo.toml` ni `Cargo.lock` cambia en la ronda.
- Limite JS-WASM: no aplica. `tc2` es un binario nativo, no tiene `wasm-bindgen` (`grep wasm crates/tc2/Cargo.toml` vacio) y no hay firmas exportadas que cambiar.
- Nota sobre el commit: el clon se hizo en `65dbfc1e` (HEAD de la rama, que solo añade `tareas/`). El codigo de `crates/` es identico al de `257eadb9`.

## Reproduccion

- Clon: `git clone` del repo en la carpeta de pruebas de la tarea, rama `feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl`, `CARGO_TARGET_DIR` propio. Clon borrado al terminar. Ninguna commit ni cambio en el repo original.
- Build nativo: `cargo test --locked -p tc2 --lib` compila sin errores. No se hizo build `wasm32` (no aplica, ver Alcance).
- `cargo fmt --check -p tc2`: sin diferencias (codigo de salida 0).
- `cargo clippy --locked -p tc2 --lib -- -D warnings`: limpio.
- Suite de la ronda (`cargo test --locked -p tc2 --lib -- regla4d:: hallazgos:: git::`): 75 passed, 0 failed. Es la linea base de esta verificacion; no hay suite completa del workspace (solo se pidio este subconjunto).
- Mutaciones: quitar los prefijos fijos (IMP-2) → falla el test de prefijos; quitar `!diff.borra(r)` (MEN-1) → aparece el falso positivo; con la correccion → desaparece la copia (IMP-3).
- Entorno: sin "Acceso denegado" ni lentitud anormal. Aviso tecnico: en esta sesion `$LOCALAPPDATA` de bash apunta a la ruta de sandbox `...\Packages\Claude_...\LocalCache\Local\`; es la misma carpeta que la de PowerShell (`C:\Users\nullcad2025\AppData\Local\pruebas-claude\...`), y ahi se borro el clon.

## Revisado sin hallazgos

- `listar_arbol_hasta`: parseo de `ls-tree -r -z -l` (tabulador como separador, tamano correcto, `-z` sin comillas), inclusion del tope exacto, submodulos fuera. Sin hallazgos.
- `Diff::leer` con `viejo` y `borrados`: las lineas `--- ` y `+++ ` dentro de un trozo se consumen por los contadores `quedan_*` antes de llegar a la comprobacion de cabecera, asi que un borrado de linea del tipo `-- comentario` no se confunde con una cabecera. Sin hallazgos.
- `ruta_de(r, prefijo)`: quita el prefijo una sola vez; un fichero real que empieza por `a/` o `b/` se conserva. Sin hallazgos.
- Prefijos fijos en `texto_de_rama`: `--src-prefix`/`--dst-prefix` ganan a `diff.mnemonicPrefix` y `diff.noprefix` (verificado con mnemonicPrefix; noprefix no se reprodujo en la ronda).
- Coste de `ls-tree -l` frente a `ls-tree` sin `-l`: no medido; es el precio conocido de leer tamanos, no un defecto.
- Un fichero binario borrado no genera lineas `+++ /dev/null` (git no emite cabecera de texto); como no aporta lineas de texto, no afecta a la deteccion.

## Regla 4D

- Duplicacion: cumple, con salvedad. La pista `ruta_de` ~ `ruta_nueva` (93 %) es el mismo cambio de nombre dentro del diff (`ruta_nueva` desaparece), no una duplicacion. Las pistas `ruta_de` ~ `instalacion.rs:249` y `plataforma/http.rs:229` y `borra` ~ `Borrar`/`borrar` no se han leido (fuera del contexto permitido): sin revisar. IMP-3 no es una duplicacion de codigo, sino una perdida de deteccion de duplicacion.
- Desviacion: cumple (no hay cambio de firma publica en una tarea interna; cambios de funciones internas de `tc2`).
- Diluvio: cumple (la correccion de IMP-1 y MEN-1 son pequeñas; `ruta_de` generaliza `ruta_nueva` con un parametro, sin trait ni estructuras nuevas).
- Disfraz: cumple. Los tests nuevos hacen trabajo real (comparan la salida con el valor esperado); el de MEN-1 no cubre el caso de IMP-3, pero no es un test que descarte el resultado.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/regla4d/duplicacion.rs` (lineas 28, 60-62, 146-178 y el modulo `ejemplo`): para ver `TOPE_BLOB`, `fuera` y `candidatos`. Motivo: la causa de IMP-3 esta en `candidatos` (corpus contra lineas nuevas, sin comparar nuevo contra nuevo) y el tope de IMP-1 depende de `TOPE_BLOB`.
- `tareas/03-en-revision/TASK-170c/tarea.md`: no leido; no era necesario para esta verificacion.


## Notas (fuera de la tabla, no abren ronda)

- El test de MEN-1 solo cubre el falso positivo; añadir el caso de IMP-3 al test cerraria la regresion.
- No se midio el coste en memoria ni en tiempo del tope de IMP-1 en un repo con blobs grandes; queda sin medir.

Veredicto propuesto: cambios-solicitados (IMP-3 abierto: la correccion de MEN-1 pierde la copia real de un fichero movido; IMP-1, IMP-2 y MEN-1 quedan verificados).
