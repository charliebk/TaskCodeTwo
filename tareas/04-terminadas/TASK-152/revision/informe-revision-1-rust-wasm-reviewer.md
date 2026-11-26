# Informe de revision — TASK-152 (ronda 1)

- Commit revisado: e14f2d50355d898fc97fedec3dff8e38228362d1
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/desinstalar/mod.rs:372 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/progreso/linea.rs:253 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — La rama Windows de `orden_borrar` queda sin test que la proteja
- Donde: crates/tc2/src/desinstalar/mod.rs:372
- Que pasa: el diff cambia las dos ramas de `orden_borrar` para que usen `sistema.comillas(&r)`, pero el unico test de `orden_borrar` (mod.rs:645) cubre solo `Sistema::Linux`. El test movido `instalacion::tests::comillas_para_sh_y_powershell` prueba `Sistema::comillas`, no `orden_borrar`. El `## Resultado` y el plan dicen que el test cubre "la ruta con `'` de `orden_borrar` en los tres sistemas"; en realidad cubre la funcion de comillas con una ruta con `'`, no la orden de borrado de Windows.
- Reproduccion: en el clon, mutante en la rama Windows de `orden_borrar` (`sistema.comillas(&r)` por `Sistema::Linux.comillas(&r)`, que escapa con `'\''` en PowerShell) y `cargo test -p tc2 --lib desinstalar`: 8 ok, 0 fallidos, el mutante sobrevive. El mismo mutante en `init::inventario` (`Sistema::actual()` por `Sistema::Linux`) tambien sobrevive en `init` (6 ok; `tests/init.rs:986` usa una ruta sin `'`).
- Impacto: un cambio que rompa el escape de la orden de borrado de Windows no lo detectaria ningun test. El hueco ya existia antes de la tarea, pero el diff toca justo esa rama. La rareza de rutas con `'` en Windows lo deja en MENOR.
- Sugerencia: un `assert_eq!` de `orden_borrar(Sistema::Windows, Path::new("C:/a'b"))` contra `Remove-Item -LiteralPath 'C:/a''b' -Recurse -Force` junto al de Linux, y que el `## Resultado` diga lo que el test cubre de verdad.

### MEN-2 — Lista parcial de caracteres de formato que sigue en un test
- Donde: crates/tc2/src/progreso/linea.rs:253
- Que pasa: el test repite una lista parcial de caracteres de formato (`200B..200F`, `202A..202E`, `2066..2069`, `FEFF`) en vez de usar `dato::es_de_formato`. Solo es codigo de test, no produccion; ya esta anotado en `## Resultado` como divergencia y no se corrige.
- Reproduccion: `git grep -n "u{200B}"` sobre el clon: solo `dato.rs` (la lista unica) y tests (`linea.rs:253`, `hallazgos/mod.rs`, `dato.rs`, `tablero.rs`, `errores.rs`). Ningun duplicado en produccion.
- Impacto: el test de la linea de progreso comprueba menos caracteres que los que ahora filtra `tablero::sanear`; un cambio que dejara pasar `U+E0041` no lo veria ese test (lo ve el nuevo de `tablero`).
- Sugerencia: sustituir la lista por `crate::dato::es_de_formato` en ese test, en la tarea que corresponda. Se propone no corregirlo aqui: esta fuera del objetivo de la tarea y ya esta documentado.

## Regla 4D

- Duplicacion: cumple (los dos candidatos son el movimiento de `comillas` y de su test, ya unificados; solo queda MEN-2, en un test, anotado por el implementador)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-1

## Alcance

Ficheros del diff que casaron con el dominio: `crates/tc2/src/desinstalar/mod.rs`, `init/inventario.rs`, `instalacion.rs`, `lectura.rs` (solo doc), `plataforma/errores.rs` y `tablero.rs`. Sin `#[wasm_bindgen]` ni tipos que cruzan el limite JS-WASM: no hay cambio de firma exportada. `Sistema::comillas` es una funcion `pub` nueva y aditiva en `instalacion.rs`; no cambia ninguna firma existente (se borra `init::inventario::comillas`, `pub(super)`, sin usos fuera).

## Reproduccion

- Clon: `git clone --branch fix/task-152-regla-4d-saneado-de-texto-y-escape-de-or` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-152-r1\clon` (HEAD b05b17c: el commit revisado e14f2d5 mas la peticion de revision), con `CARGO_TARGET_DIR` propio. Repo original sin tocar.
- Build nativo: compilado como parte de `cargo test`; no hay objetivo `wasm32` en esta tarea (solo codigo nativo del CLI).
- `cargo fmt --all --check`: exit 0. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: exit 0, sin avisos.
- Suite, una sola vez: `cargo test --workspace`: 51 binarios, 873 ok, 0 fallidos, 13 ignorados (coincide con lo que anota el implementador). No es la linea base de un commit con peticion verificada: la peticion no traia verificacion en verde.
- Busqueda de usos fuera del diff: `git grep` de `comillas`, `replace('\'', "''")`, `'\\''`, `200B`/`202E`/`FEFF`, `is_control()`, `sanear(` y `orden_borrar`. El escape solo vive en `Sistema::comillas`; la lista de formato solo en `dato::es_de_formato` y en tests. `solape::sanear` delega en `tablero::sanear` (hereda el cambio). `plataforma/http.rs:365` (`tipo_error`) tiene un filtro propio de controles sin formato, pero su salida llega a los diagnosticos a traves de `errores::sanear` (`errores.rs:218-236`, `app_github.rs:334-382`), asi que no es una via de entrada de texto bidi.
- Mutantes propios (cada uno restaurado despues; el clon quedo sin cambios):
  - M1: quitar el filtro `es_de_formato` de `errores::sanear`: rojo `plataforma::errores::tests::sanear_quita_los_de_formato`.
  - M2: `tablero::sanear` con una lista parcial (200B..200F, 202A..202E, 2066..2069, FEFF): rojo `tablero::tests::sanear_quita_los_de_formato_de_dato` y `sanear_quita_controles_y_formato_y_acota` (U+00AD).
  - M3: `Sistema::comillas` en Windows con `'\''` en vez de `''`: rojo `instalacion::tests::comillas_para_sh_y_powershell`.
  - M4: rama Windows de `orden_borrar` con el escape de `sh`: sobrevive (MEN-1).
  - M5: `init` con `Sistema::Linux` en vez de `Sistema::actual()`: sobrevive (en un host Windows el resultado solo difiere con `'` en la ruta; ver MEN-1).

## Revisado sin hallazgos

- `tablero::sanear` y `errores::sanear`: el orden (controles a espacio, quitar formato, cortar) es correcto; en `errores::sanear` el `take(200)` va despues del filtro, asi que los de formato no gastan longitud. Los dos tests nuevos fallan con el comportamiento revertido (M1, M2).
- `Sistema::comillas`: misma salida que las dos copias anteriores (comparadas con el diff); el test cubre `sh` y PowerShell, `;`, `$` y `` ` `` y la `'` aislada; falla con el cambio de escape (M3).
- `orden_borrar` rama Linux/Mac: salida identica a la anterior y cubierta por el test existente.
- `init::inventario`: el `use crate::instalacion::Sistema` esta usado; `Sistema::actual()` decide por `cfg!`, igual que el `cfg!(windows)` que sustituye.
- Docs de `lectura.rs` y `errores.rs` coinciden con el comportamiento. Sin `unwrap`, `expect`, `panic!` ni `unsafe` nuevos.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/dato.rs` (lineas 45-145): para comprobar la lista de `es_de_formato` y su uso en `plano`.
- `crates/tc2/src/plataforma/http.rs` (350-366), `solape.rs` (395-420), `progreso/linea.rs` (253): para buscar copias del saneado fuera del diff.
- `crates/tc2/src/desinstalar/mod.rs` (636-655) y `tests/init.rs` (986): para saber que cubren los tests de `orden_borrar` y de la orden de `init`.
