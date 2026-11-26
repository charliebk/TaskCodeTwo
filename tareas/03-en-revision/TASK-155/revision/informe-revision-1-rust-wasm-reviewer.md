# Informe de revision — TASK-155 (ronda 1)

- Commit revisado: 0848468e918d8ec7a96150b9c159d4a27301c623
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/estado/tareas.rs:71 | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/src/plan/operacion.rs:435 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/estado/tareas.rs:114 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/ciclo/mod.rs:294 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — Duplicacion: el cierre `rechazo` de `tarea_de` y de `de_otra_persona` es `Fallo::de_tarea`
- Donde: crates/tc2/src/estado/tareas.rs:71 (y la misma linea en :41, dentro de `tarea_de`).
- Que pasa: la tarea crea `Fallo::de_tarea(motivo, m, id)` (`estado/transaccion.rs:58`, `Fallo::rechazada(motivo, m.con("id", id))`) para sustituir los `rechazo(&self, ..)` identicos. En `estado/tareas.rs` quedan dos cierres locales `let rechazo = |motivo: &str, m: Mensaje| Fallo::rechazada(motivo, m.con("id", id));` (lineas 41 y 71) que son exactamente el mismo concepto, en el mismo arbol `estado` donde ya vive el helper. El propio `## Resultado` lo reconoce y lo deja como "candidatos a otra ola". Es el caso que la regla 4D pide no dejar: una copia del concepto recien extraido, anotada «para otra ola», cuando `de_otra_persona` y `tarea_de` son justo los dos que `tarea_propia` (el preambulo que arregla 4D-15) llama. Ademas, `ciclo/liberar.rs:142` y `:159` arman `Fallo::rechazada(.., Mensaje.con("id", id).con(..))` a mano, el mismo patron con claves extra (secundario: ahi el `id` va antes que las demas claves, asi que migrarlos exige cuidar el orden).
- Reproduccion: `git grep -n 'Fallo::rechazada(motivo, m.con("id", id))' -- crates/tc2/src` devuelve `estado/tareas.rs:41`, `estado/tareas.rs:71` y `estado/transaccion.rs:59` (el propio `de_tarea`). Mutacion que confirma que es la misma funcion: cambiar el cuerpo de `Fallo::de_tarea` a `{ let _ = id; Self::rechazada(motivo, m) }` deja `cargo test -p tc2 --lib` en verde (451 ok) pero pone en rojo 4 tests de integracion (`--test aprobar --test plan --test toma --test revision`: `aprobar` 10 ok y un binario posterior con 3 ok y 4 fallos), y ninguno de los dos cierres de `tareas.rs` se entera de ese cambio: dos sitios que tienen que cambiar a la vez.
- Impacto: el criterio 4D-15 pide un solo sitio para el preambulo y `rechazo`; sigue habiendo tres definiciones del mismo rechazo con `id=`. Si el formato del rechazo cambia (p. ej. la clave `id`), hay que acordarse de tres sitios, y los dos de `tareas.rs` son los de `terminada`/`de-otra-persona`/`no-existe`, los rechazos mas visibles.
- Sugerencia: sustituir los dos cierres por `Fallo::de_tarea(motivo, m, id)` (un cambio de dos lineas; `estado/tareas.rs` ya importa `Fallo` de `super::transaccion`) y valorar migrar los dos de `liberar.rs`. No hace falta ola nueva.

### MEN-1 — Queda otra copia de «el dia de un instante»
- Donde: crates/tc2/src/plan/operacion.rs:435
- Que pasa: `cambio_de_fase` deriva el dia con `instante.get(..10).unwrap_or_default()` (`estado/tareas.rs:104`) y `plan/operacion.rs:435` repite `instante.get(..10).unwrap_or_default().to_owned()` para `Datos.fecha`. Son dos copias de la misma expresion (`git grep 'get(\.\.10)'` da solo esas dos).
- Reproduccion: `git grep -n 'get(\.\.10)' -- crates` → `estado/tareas.rs:104` y `plan/operacion.rs:435`.
- Impacto: ninguno hoy; si el formato del instante cambia hay que tocar los dos.
- Sugerencia: un `fecha::dia(&instante) -> &str` usado por los dos, o aceptarlo y anotarlo. Un solo uso extra: MENOR.

### MEN-2 — Dos decisiones del plan sin test que las fije (mutantes vivos)
- Donde: crates/tc2/src/estado/tareas.rs:114 (y `crates/tc2/src/git/mod.rs:60`)
- Que pasa: (a) `cambio_de_fase` escribe en `{id}/tarea.md` del ID pedido y no de `t.id`; las divergencias del plan lo cuentan como decision expresa («para no cambiar donde se escribe si no coinciden»). El test nuevo usa `id == t.id` ("TASK-007" las dos veces), asi que no la fija. (b) `git::traer` pasa `op` a `hay_remoto`; ningun test comprueba que llega.
- Reproduccion: (a) cambiar a `format!("{}/tarea.md", t.id)` en `estado/tareas.rs:114`: `cargo test -p tc2 --lib` verde (451 ok, mutante vivo). (b) cambiar `hay_remoto(git, &principal, op)` por `hay_remoto(git, &principal, "zzz")` en `git/mod.rs:62`: `cargo test -p tc2 --lib` verde (mutante vivo).
- Impacto: bajo; son pasos de parametros que hoy se usan bien en las 5 + 4 llamadas, pero una regresion no se veria.
- Sugerencia: en el test de `cambio_de_fase`, un `t` con otro `id` que el pedido; para `traer`, comprobar el `comando` del informe de un `ls-remote` que falle (o aceptar que `op` solo etiqueta errores y no testearlo).

### MEN-3 — `base` de `Dejar`, `Descartar` y `Pausar` pasa a `pub(super)` solo para leer el dueno
- Donde: crates/tc2/src/ciclo/mod.rs:294 (y `ciclo/liberar.rs:78`, `ciclo/operacion.rs:122` y `:169`)
- Que pasa: para borrar los tres `fn dueno()` se abre todo `base: Lanzada` al modulo `ciclo`, y `ciclo/mod.rs` lee `op.base.dueno.login()`, `d.base.dueno.login()`, atravesando la operacion hasta su estado interno. Los otros siete tipos exponen `dueno` como campo `pub(crate)`, que es coherente; estos tres exponen ademas `base` entera (id, asignado, ahora...).
- Reproduccion: `git grep -n 'base\.dueno' -- crates/tc2/src/ciclo`.
- Impacto: ninguno funcional; menos encapsulacion que antes (el accesorio solo daba el login).
- Sugerencia: aceptable tal cual (es lo que el plan eligio). Si se quiere, un unico accesorio en `Lanzada`; no merece ronda.

## Regla 4D

- Duplicacion: IMP-1 (y MEN-1)
- Desviacion: cumple (solo la tarea; `Aprobacion` pierde el campo `asignado` que ya no se usaba, dentro del objetivo)
- Diluvio: cumple (`Dueno` es un envoltorio fino pero sustituye 8 campos `RefCell` y 10 metodos; `Lanzada::escribir` tiene 4 usos y adapta 3 argumentos, no es de una sola llamada; balance -9 funciones)
- Disfraz: cumple (los tests nuevos se ponen rojos con los mutantes que importan; solo hay mutantes vivos en pasos de parametro, MEN-2)

## Alcance

Los 17 ficheros `.rs` del diff casaron con el patron `**/*.rs`: `ciclo/{liberar,mod,operacion}.rs`, `estado/{dueno,mod,tareas,transaccion}.rs`, `git/mod.rs`, `plan/{aprobar,guardar,mod,operacion}.rs`, `revision/{guardar,mod,operacion}.rs` y `toma/{mod,operacion}.rs`. Limite JS-WASM: no hay firma exportada con `#[wasm_bindgen]` ni tipo que cruce el limite en el diff (es el crate nativo `tc2`, CLI); no aplica. Sin `unsafe`, `unwrap` ni `panic!` nuevos.

## Reproduccion

- Clon de la rama `fix/task-155-regla-4d-preambulo-de-ordenes-con-dueno` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-155-r1\clon` (HEAD 1ed5580 = commit revisado 0848468 mas la peticion de revision), con `CARGO_TARGET_DIR` propio en esa misma carpeta. Sin tocar el repo original salvo este informe.
- Suite: `cargo test --workspace --no-fail-fast` una vez: 51 binarios de test, **886 ok, 0 fallidos, 13 ignorados** (coincide con lo que anota la tarea).
- `cargo fmt --all --check`: limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos.
- No se compilo a `wasm32`: el diff es del crate nativo y no hay exportaciones WASM.
- Mutantes propios (cada uno sobre el clon, revertido con `git checkout` despues):
  1. `Fallo::de_tarea` sin el `id` → lib verde (451 ok); `--test aprobar --test plan --test toma --test revision`: un binario con 4 fallos (muerto por integracion). Ver IMP-1.
  2. `cambio_de_fase` con `t.id` en la ruta → lib verde (vivo). Ver MEN-2.
  3. `git::traer` con `hay_remoto(.., "zzz")` → lib verde (vivo). Ver MEN-2.
  4. `Lanzada::escribir` con `"persona"` fijo en vez de `self.decidido_por` → lib: 4 fallan; `--test ciclo --test liberar`: 4 fallan (muerto).
- Busquedas de usos fuera del diff: `dueno: RefCell`, `fn dueno(`, `.dueno()`, `fn rechazo`, `de_otra_persona(`, `tarea_propia(`, `hay_remoto(`, `fetch(`, `anadir_transicion(`, `Transicion {`, `get(..10)`, `Fallo::rechazada(..con("id"`, `tarea_de(`. `fetch(` solo queda en `git::traer`; `localizar_principal`+`hay_remoto` fuera de `traer` son frescura/montaje (otro concepto); `anadir_transicion(` en produccion solo en `cambio_de_fase`; `tarea_de(` fuera de `tarea_propia`: `liberar.rs:239,322` (su preambulo propio con `activa`/`requiere-persona`, distinto, correcto) y lectores sin chequeo de dueno.
- Comportamiento: el orden de comprobaciones en `approve` (otra persona primero), el hito (por tarea con `de_otra_persona`) y `start` (otra persona antes de «mia y empezada») se conserva; la unica diferencia observable, no usada tras un rechazo, es que `Tomar::rama()` queda `None` en un rechazo de otra persona y `approve` ya no lee `plan-final.md` antes de rechazar (lo anota la tarea).

## Revisado sin hallazgos

- `Dueno` (limpiar, guardar, login) y su uso en `tarea_propia`, las 8 operaciones y `ciclo/mod.rs`: correcto, `limpiar` al empezar cada intento; el test `dueno_limpia_guarda_y_devuelve_el_login` y `tarea_propia_ajena_heredada_e_inexistente` lo atan.
- `git::traer`: devuelve el principal, `fetch` solo con `origin`, propaga el informe del fallo; los 9 llamadores usan su `op` de antes.
- `cambio_de_fase`: mismo `actualizado`, misma fila de transicion y misma ruta que las cinco copias; la `Cambio` del test coincide con `t.escribir(&c)`.
- `AprobarHito`: otra persona antes de `aprobable` por tarea; `aprobable` devuelve `Result<Option<Cambio>, Fallo>` sin perder rechazos.
- Errores: ningun `unwrap`/`expect`/`panic!` nuevo; el `Err` de `traer` se propaga con `?`.

## Lecturas fuera del contexto permitido

- crates/tc2/src/git/estado.rs (`hay_remoto`, `url_origin`): para saber para que sirve el parametro `op` de `traer` (MEN-2).
- crates/tc2/src/git/rama.rs (`localizar_principal`): para confirmar que `traer` conserva su error.
- Resto del arbol `crates/tc2/src` por `git grep` (usos del concepto fuera del diff, IMP-1 y MEN-1); `crates/tc2/tests/` solo para ejecutar los mutantes.
- tareas/03-en-revision/TASK-155/revision/peticion-revision-1-rust-wasm-reviewer.md (la peticion, con el diff y los candidatos 4D).

## Respuesta a la ronda 1 (orquestador)

- IMP-1 corregido: `Fallo::de_tarea` en `tarea_de`, `de_otra_persona`, `por_estado`, `liberar` (activa, requiere-persona), `revision` (sin-rama, carril-no-soportado, sin-worktree) y `toma` (rama-invalida, tipo-release); `git grep` de `Fallo::rechazada(` con `con("id"` queda vacio. Mutante «`de_tarea` sin id» ya rojo en la lib (2 tests).
- MEN-2 corregido en su parte de ruta (test con `id:` distinto del ID pedido; mutante `t.id` en rojo). La parte del `op` de `hay_remoto` en `traer` se acepta: solo nombra el informe si `hay_remoto` falla, y probarlo exige un repo roto a proposito.
- MEN-1 aceptado: `plan/operacion.rs:435` necesita el dia antes de llamar a `cambio_de_fase` (datos del brainstorm); es un `get(..10)` sin regla propia.
- MEN-3 aceptado: `base` pasa a `pub(super)` dentro de `ciclo`, sin salir del modulo; un accesor seria un envoltorio de una linea.
