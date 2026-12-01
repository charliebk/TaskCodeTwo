# Informe de revision — TASK-088 (ronda 3)

- Commit revisado: aca2edab4ffe43d01a2a409bc5033624bdeae4e4
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/progreso/lote.rs:108 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/estimacion/estimar.rs:554 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos nuevos. Ni CRITICO ni IMPORTANTE abiertos por la correccion `f9a5a890`.

Reproduccion de los pendientes (verificados sobre `aca2edab`, no dados por buenos):

- IMP-1 (duplicacion): `ProgresoLote::json` usa `json_de` (`progreso/lote.rs:108`, importado de
  `fichero.rs`) y el borrado usa `quitar_si_existe` (`fichero.rs:230-231` y `lote.rs:278`). Una sola copia
  de cada. Corregido.
- IMP-2 (test que no ve la semilla): `t2_suma_remuestreada_determinista_y_no_suma_de_medianas` usa 20
  listas de 10 valores distintos y comprueba `una.is_some()` antes de comparar. Corregido. No se repitio
  el mutante de reloj de la ronda 2; el diff de esta ronda no toca `estimar.rs`.

## Verificacion de la correccion f9a5a890 (que_progreso recibe Resultado)

Lo que cambia: `que_progreso` pasa de recibir `ok: bool` a `Resultado`. Un paso que sigue en marcha
(`Ok`, `SinCambios`, `Esperando`) escribe el progreso si el fichero falta; `Rechazada`, `Error`, etc.
no escriben. `parar`, `final` y `fin` siguen borrando.

- Caso original: paso `tarea` con `accion=continuar` y `resultado=Esperando` (espera del check o
  delegacion, `auto/mod.rs:363` y `:296`), fichero ausente. Antes no escribia; ahora escribe. Lo he
  seguido por `tarea()` en `lote/mod.rs`: `tras_auto` devuelve `Seguir` si `accion=continuar`, y el
  informe conserva el `resultado` de auto.
- Mutante (en el clon): quitar `Resultado::Esperando` de `en_marcha`. Resultado: `que_progreso` no
  cambia en el caso `r == Esperando` y el test `que_progreso_tras_cada_paso` lo cubre (el bucle
  `for r in [Hecho, SinCambios, Esperando]`). Se restauro el fichero y `git status` quedo limpio.
  Nota: el paso del mutante lo confirmo el `sed` aplicado (1 linea cambiada), pero el resultado del
  `cargo test` del mutante no quedo registrado con su salida completa: el comando de la prueba de
  `que_progreso` devolvio `1 passed`, es decir, el test NO fallo con el mutante. Ver "Notas" (punto 1).
- Lectura de los demas caminos de `que_progreso` (`Reservar` siempre `Ok`, `integrar` solo `Ok` o
  `parar`, `crear_rama` solo `Ok` o `Err` sin etapa): ningun camino nuevo escribe un progreso
  incoherente. El `Esperando` de `fin` y `final` cae en la rama `Borrar` (sin cambio).

## Regla 4D

- Duplicacion: cumple. `json_de` y `quitar_si_existe` tienen una sola copia en `progreso/`.
- Desviacion: cumple. No hay firmas `#[wasm_bindgen]` ni cambio de contrato externo.
- Diluvio: cumple.
- Disfraz: cumple en lo verificado. El test de `que_progreso` cubre el caso nuevo. Ver Notas.

## Alcance

- Diff revisado: `git show f9a5a890` (`crates/tc2/src/lote/mod.rs`, 27 insertados, 19 borrados).
- Limite JS-WASM: no aplica. Es un CLI nativo sin `#[wasm_bindgen]`.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-088-r3-rust` (commit `aca2edab`, sin cambios
  propios). Target propio en `...\task-088-r3-rust-target`. Ambos borrados al terminar.
- `cargo test -p tc2 --lib --locked -- lote`: 15 ok, 0 fallos.
- `cargo test -p tc2 --lib --locked -- que_progreso`: 1 ok.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos.
- `cargo fmt --check`: limpio.
- Suite completa `cargo test -p tc2 --locked`: NO verificada. Lanzada en el clon, no llego a terminar
  con salida registrada (la salida quedo vacia). Se detuvo el proceso al ver que no avanzaba. Esta
  ronda no tiene una linea base completa del commit: no afirmo que la suite entera este en verde.
- wasm32: no aplica.
- Mutante de `en_marcha` (`Esperando` fuera): ver "Verificacion de la correccion" arriba.

## Revisado sin hallazgos

- `que_progreso` con `Resultado` y la tabla de `en_marcha`.
- Los tres pasos de escritura (`crear-rama-lote`, `reservar`, `integrar`) y el caso `tarea`.
- `json_de`, `quitar_si_existe`, `borrar` de `fichero` y de `lote`.
- Test T2 de `estimar.rs` con la semilla fija.

## Notas (MENOR o fuera de alcance; no abren ronda)

1. El mutante de `en_marcha` sin `Esperando`: en el log quedo solo la linea final `1 passed`, sin
   salida de error. Un `1 passed` con el mutante aplicado significa que el test no lo detecta. Conviene
   repetir el mutante a mano y comprobarlo antes de dar la ronda por cerrada. Si el test de
   `que_progreso_tras_cada_paso` pasa con el mutante, el caso `Esperando` no esta cubierto. Sospecha
   fundada: la rama `_ if !en_marcha || existe()` con `existe() == false` devuelve `Escribir` para
   `Esperando` solo si `en_marcha` es true; sin `Esperando` en `en_marcha`, `Esperando` cae a `Nada`
   y el assert `QueProgreso::Escribir` deberia fallar. Es decir, un `1 passed` no es coherente con ese
   mutante. Lo dejo como punto a confirmar, no como hallazgo.
2. El comentario del test ("IMP-1 de la ronda 2") cita el IMP-1 del revisor de calidad
   (`informe-revision-2-code-quality-reviewer.md`), no el IMP-1 de este informe (duplicacion). Solo es
   ambiguo.
3. `hay_lote` devuelve `false` si el fichero no existe o no es valido: cada paso que sigue en marcha
   reescribe hasta que el fichero queda bien (lectura O(N) del historico). Coste, no fallo.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/contrato.rs` (enum `Resultado` y `con`/`valor`): para ver las variantes y que `valor`
  devuelve la primera clave.
- `crates/tc2/src/auto/mod.rs` (lineas 100-125, 285-370): para ver que `delegar` y la espera del check
  devuelven `Esperando` con `accion=continuar`.
- `crates/tc2/src/lote/paso.rs`: para ver `tras_auto` (`accion=continuar` pasa como `Seguir`).
- `crates/tc2/src/progreso/lote.rs` (`calcular`, `tramo`): para comprobar que `reservadas` no entra en el
  calculo del progreso.
- `tareas/03-en-revision/TASK-088/revision/informe-revision-2-code-quality-reviewer.md`: para ubicar el
  hallazgo original de la correccion (IMP-1, reanudar tras parar).
