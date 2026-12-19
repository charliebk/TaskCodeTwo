# Informe de revision — TASK-068b (ronda 1)

- Commit revisado: 9e627d8d38951188902e475cc74d07f827f3b858
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/tests/seguridad.rs:394-423 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/tests/seguridad.rs:349-383 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

**MEN-1 — el detector es textual y se esquiva con un alias de `Command`.** Busca las subcadenas `Command::new` y `process::Command`. Un fichero nuevo que importe con llaves y renombre no se detecta. Reproduccion (en el clon, ficheros temporales ya borrados):
- `use std::process::{self, Command as C}; fn f(){ let _ = C::new("x"); }` en `src/mut_a.rs`: el test sigue en verde.
- `use std::process::{\n    Command as Cmd,\n};` y `Cmd::new("x")`: sigue en verde.
- `std::process::Command::new("x")` suelto: rojo (`lanzan procesos sin estar declarados: ["mut_a.rs"]`). Un `// Command::new` en un comentario tambien da rojo (falso positivo, aceptable, y mas seguro que lo contrario).
Es una red contra descuidos, no contra un esquivo deliberado, y no se ve un camino accidental: el estilo del repo (`use std::process::{Command, Stdio}` y `Command::new(..)`) si se detecta. Se pide como mucho dejar escrito en el doc del test que no cubre alias, o anadir `Command as`. MENOR.

**MEN-2 — la lista se aplica por fichero entero, y las entradas "solo en tests" no se hacen cumplir.** `estado/montaje.rs`, `git/estado.rs` y `seleccion/mod.rs` se declaran "solo en mod tests", pero el test solo mira que el fichero nombre el patron, no que sea dentro de `#[cfg(test)]`. Un `Command::new` de produccion anadido a esos ficheros pasaria sin avisar (hoy: `montaje.rs` 348-422 tras la linea 344 `#[cfg(test)]`; `git/estado.rs` 752 y 882 tras 606/685; verificado leyendo). Ademas `seleccion/mod.rs` no lanza ningun proceso: solo contiene el literal `"Command::new"` (linea 1440) de su test `sin_red_ni_modelo`, que ya protege ese nucleo; la lista y el nombre del test ("declarados lanzan procesos") lo presentan como si lanzara. El motivo escrito ("nombre prohibido en el nucleo") es veraz pero la entrada es un falso positivo tolerado. MENOR: cortar en `#[cfg(test)]` esas tres entradas o dejar la salvedad en el comentario de la constante. Nota: el propio doc dice "tampoco en sus tests: cortar en mod tests dejaria sin mirar lo que va detras", decision consciente que explica el coste.

## Alcance

`crates/tc2/tests/seguridad.rs` (test nuevo, 90 lineas). Sin firmas exportadas con `#[wasm_bindgen]` ni limite JS-WASM: no aplica.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-068b-rev-rust`, rama `feature/task-068-f9-6-auditoria-externa-repetida-con-el-m` (HEAD 0aa9338d), `CARGO_TARGET_DIR` dentro del clon.
- `cargo test -p tc2 --test seguridad`: 5 passed, 0 failed (el nuevo `solo_los_modulos_declarados_lanzan_procesos` ok). No se corrio la suite entera ni E2E ni red.
- `cargo fmt --check -p tc2` limpio; `cargo clippy -p tc2 --test seguridad --locked -- -D warnings` sin avisos. Sin build wasm32 (no aplica).
- Lista contra `src`: `grep` de `Command` en `crates/tc2/src` da exactamente los 9 ficheros declarados; `verificacion/ejecutar.rs` no nombra `Command` (usa `proceso::orden_de_shell` y `proceso::grupo_propio`), coherente con el comentario. `i18n/catalogo/referencia.rs` y `plataforma/entorno_git.rs` nombran "Command" solo en texto sin el patron. Los motivos de cada entrada se leyeron contra su codigo y son correctos.
- Rutas de Windows: `fuentes` normaliza `\` a `/` antes de comparar con la lista; el test pasa en Windows, asi que funciona.
- Mutaciones: ver MEN-1 (fichero con `std::process::Command::new` en rojo; comentario en rojo; dos alias en verde). Mutaciones del autor (entrada de la lista sin lanzamientos) no repetidas; el lado "sobran" se ve en el codigo (assert segundo).

## Revisado sin hallazgos

- El recorrido recursivo, el `assert!(todos.len() > 50)` contra un directorio vacio o mal resuelto y los `unwrap` (aceptables en un test).
- Que el test no depende del orden de `read_dir` ni de separadores.
- Que la lista de nueve entradas coincide con los ficheros reales y que cada motivo es cierto.

## Regla 4D

- Duplicacion: cumple (el barrido no repite `sin_red_ni_modelo`: recorre todo `src`)
- Desviacion: cumple (solo toca `tests/seguridad.rs`, sin tocar firmas ni codigo de `src`)
- Diluvio: cumple (una constante, un helper y un test)
- Disfraz: cumple (no es un test vacio: mutado da rojo; ver MEN-1 y MEN-2 para sus limites)

## Lecturas fuera del contexto permitido

ninguna
