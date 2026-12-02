# Informe de revision — TASK-170c (ronda 3)

- Commit revisado: d12979338628ccac85557ac7934fd8bb2942de7f
- Revisor: rust-wasm-reviewer (agente independiente, verificacion acotada de IMP-1, IMP-2 e IMP-3 de la ronda 2)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/orden.rs:782 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/git/diff.rs:58 | implementacion |
| IMP-3 | IMPORTANTE | aceptado | crates/tc2/src/hallazgos/orden.rs:795 | implementacion |
| IMP-4 | IMPORTANTE | aceptado | crates/tc2/src/git/diff.rs:76 | implementacion |

**IMP-3 (abierto): la copia real de un fichero movido sigue perdiendose segun el orden de las rutas.** La correccion descarta el par (vieja, nueva) que git marca como renombrado. Pero cuando el fichero movido tiene una copia real trackeada con identico contenido, git puede emparejar la ruta vieja con la copia en vez de con el fichero movido. Entonces se descarta la copia y el fichero movido sale como copia de su ruta vieja. Reproducido (clon en d1297933, `git mv src/a.rs src/nuevo/a.rs` mas `src/<copia>.rs` con el contenido de `a.rs`, `git add -A`):
- copia `src/a_copia.rs` (ordena antes que `src/nuevo/a.rs`): sale `src/nuevo/a.rs:1 ~ src/a.rs:1` y la copia NO sale. Resultado incorrecto.
- copia `src/zz_copia.rs` (ordena despues): sale `src/zz_copia.rs:1 ~ src/a.rs:1` y `src/nuevo/a.rs` NO sale. Resultado correcto.
- Lo mismo con ruta con espacios y tilde (`src/mi fichero ñ.rs` movido a `src/nuevo dir/mi fichero ñ.rs`, copia `src/copia ñ.rs`): sale el fichero movido y la copia no. Y con el movido ya commiteado en la rama (escenario S5): mismo resultado que el primer caso.
La correccion funciona solo si la copia no empieza antes que el fichero movido en el orden de git. El test de la ronda no cubre este caso.

**IMP-4 (abierto, nuevo, introducido por la correccion): un fichero movido y reescrito en menos de un 50 % vuelve a salir como copia de su ruta vieja.** `renombres` usa la deteccion de git con su umbral por defecto (50 %). Si el renombrado queda por debajo, git lo muestra como borrado mas nuevo, y la ruta vieja ya no se descarta en `leer_candidatos`. Es la regresion del MEN-1 de la ronda 1 que la ronda 2 cerraba. Reproducido: `git mv src/a.rs src/nuevo/a.rs`, el fichero reescrito con `A_RS` mas 200 lineas distintas, `git add -A`. Sale `src/nuevo/a.rs:1 ~ src/a.rs:1` (en la ronda 2 no salia). La severidad IMPORTANTE la fija el coordinador si no lo ve asi: es un falso positivo en un caso real (mover y reescribir a medias), no de borde.

**IMP-1 y IMP-2 (corregidos).**
- IMP-2: la prueba `candidatos_con_prefijos_mnemonicos_y_fichero_movido` pasa con `diff.mnemonicPrefix=true` y las rutas salen sin prefijo. Las rutas con espacios y tilde salen bien (escenario S4).
- IMP-1: el tope de tamano sigue en `listar_arbol_hasta` antes de leer los blobs (orden.rs:782 y siguientes), sin cambios en esta ronda. No reproduje un binario grande de la base; lo doy por corregido por lectura del codigo, no por ejecucion.

## Reproduccion

- Clon: `git clone` de la rama en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-170c-r3`, checkout de d1297933. Nota: HEAD de la rama es 5dfe98ac (el commit de la peticion); entre d1297933 y 5dfe98ac no cambia ningun fichero de `crates/`, asi que el codigo revisado es el mismo.
- Suite acotada: `cargo test --locked -p tc2 --lib -- regla4d:: hallazgos:: git::` sobre d1297933: 75 passed, 0 failed (4,19 s; compilacion 14 s). Sin «Acceso denegado» ni lentitud anomala. No repetido en la verificacion de los escenarios: solo se ejecuto `zz_escenarios_movido` y `zz_orden_de_la_copia`.
- Escenarios temporales (en el clon, no commiteados; el clon se borra al final):
  - S1: `git mv` mas copia trackeada `src/copia.rs`: sale `src/nuevo/a.rs:1 ~ src/a.rs:1` y la copia no sale. IMP-3.
  - S2: `git mv` con retoque de una linea (similitud alta, R<n>): `src/nuevo/a.rs` no sale. Correcto.
  - S3: `git mv` con reescritura mayor del 50 % (D + A): sale `src/nuevo/a.rs:1 ~ src/a.rs:1`. IMP-4.
  - S4: ruta con espacios y tilde movida, con copia `src/copia ñ.rs`: mismo resultado que S1 (IMP-3). La decodificacion de la ruta es correcta: `src/nuevo dir/mi fichero ñ.rs` sale tal cual.
  - S5: movido y copiado ya commiteado en la rama: mismo resultado que S1 (IMP-3). El renombrado commiteado se detecta bien.
  - S7 (control): copia `src/nuevo/a.rs` sin mover el original: sale `src/nuevo/a.rs:1 ~ src/a.rs:1`. Correcto.
  - Orden de la copia: dos variantes con el mismo contenido (`src/a_copia.rs` y `src/zz_copia.rs`): el resultado cambia segun el orden alfabetico, como arriba.
- Mutacion: no hecha. Los escenarios bastan para IMP-3 y IMP-4.
- Build por objetivo (nativo y wasm32), `cargo fmt --check` y `cargo clippy`: no ejecutados. El diff no toca wasm ni la firma de nada exportado, y la verificacion acotada no lo pedia.

## Alcance

- Ficheros del diff que casan con los patrones: `crates/tc2/src/git/diff.rs`, `crates/tc2/src/git/mod.rs`, `crates/tc2/src/hallazgos/mod.rs`, `crates/tc2/src/hallazgos/orden.rs`.
- Limite JS-WASM: sin cambios de firma exportada con `#[wasm_bindgen]` ni de tipos que crucen el limite. No hay llamador TypeScript que leer.

## Revisado sin hallazgos

- `texto_de_rama` y `renombres` comparten el mismo `desde` (merge-base): no hay desfase entre el diff de contenido y el de renombrados.
- El parser de `renombres` con `-z`: `R<n>\0vieja\0nueva\0` y los estados que no son R ni C avanzan bien; la cola vacia del final se ignora.
- `ruta_nueva` decodifica bien las rutas con comillas y octales (escenario S4).
- Sin `unwrap`, `expect` ni `panic!` nuevos en codigo no de test.

## Regla 4D

- Duplicacion: cumple. La funcion nueva `renombres` no copia logica existente.
- Desviacion: cumple. Ninguna firma publica de una tarea interna cambia de forma que rompa a otros.
- Diluvio: cumple. Sin traits ni estructuras nuevas para un calculo sencillo.
- Disfraz: cumple con nota. La prueba `candidatos_con_prefijos_mnemonicos_y_fichero_movido` es real (comprueba la salida exacta), pero solo cubre un movido sin copia; por eso IMP-3 pasa sin que la prueba lo note. Es un hueco de cobertura, no un test vacio.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/regla4d/duplicacion.rs` (struct `Candidato` y la funcion `candidatos`): para entender como se generan los originales que filtra la correccion.
- `crates/tc2/src/git/prueba` (helpers `repo_con_copias`, `sh`, `carpeta`): para construir los escenarios. Solo se uso el helper existente; no se modifico.
- `tareas/03-en-revision/TASK-170c/revision/informe-revision-3-rust-wasm-reviewer.md` (esta plantilla): solo la cabecera y la tabla de ejemplo.
- `tareas/03-en-revision/TASK-170c/revision.md` y la skill `task-workflow/revision.md` no se leyeron por estar fuera del contexto permitido; la regla de reproducir antes de reportar se siguio igualmente.

Veredicto propuesto: cambios-solicitados (IMP-3 sigue abierto y la correccion introduce IMP-4).
