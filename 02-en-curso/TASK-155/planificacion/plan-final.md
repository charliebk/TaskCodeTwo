# Plan — TASK-155: Regla 4D: Preambulo de ordenes con dueno

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 60 min

Señales: unos 12 ficheros de código, con cambios pequeños y repetidos:
- las operaciones con dueño de `plan`, `revision`, `ciclo` y `toma`;
- `estado/dueno.rs`, `estado/tareas.rs`, `estado/transaccion.rs` y `git/mod.rs`.

Dos capas (estado y órdenes) y 3 criterios. **No se trocea**: la ola viene dimensionada de la auditoría (`docs/auditoria-4d-2026-11-25.md`, ola 5). Un commit por ID.

### 1. 4D-15 (A8-07 parcial): un solo preámbulo con dueño

- **Tipo `estado::Dueno`.** Se crea en `estado/dueno.rs` y envuelve el `RefCell<Option<String>>`. Tiene `limpiar()`, `guardar(Option<String>)` y `login() -> Option<String>`, y `Default`.
  - Las 8 operaciones que hoy tienen `dueno: RefCell<Option<String>>` pasan a `dueno: Dueno` (en `ciclo/operacion.rs`, `plan/aprobar.rs` x2, `plan/guardar.rs`, `plan/operacion.rs`, `revision/guardar.rs`, `revision/operacion.rs` y `toma/operacion.rs`).
  - `tarea_propia` recibe `&Dueno`.
  - Los 11 métodos `fn dueno(&self) -> Option<String>` idénticos se sustituyen por llamadas `op.dueno.login()` desde quien los usa, con el campo `pub(crate)`. Si alguna llamada pasa por un trait o por un tipo genérico, se deja un único método en un trait común en vez de once copias.
- **`Fallo::de_tarea(motivo, m, id)`.** Se crea en `estado/transaccion.rs`: es `Fallo::rechazada(motivo, m.con("id", id))`.
  - Sustituye a los tres `fn rechazo(&self, motivo, m: Mensaje)` iguales de `plan/aprobar.rs:499`, `plan/guardar.rs:86` y `plan/operacion.rs:216`, al de `toma/operacion.rs:137` y al cierre `rechazo` de `aprobable`.
  - El `rechazo(motivo, m, n)` de `plan/aprobar.rs:336`, de `AprobarHito` y con el número del hito, es otra cosa y se queda.
- **`Aprobar::aplicar` usa `tarea_propia`.** El chequeo de otra persona sale de `aprobable`, que deja de devolver la tupla `(Fallo, Option<String>)` y pasa a devolver `Result<Option<Cambio>, Fallo>`.
  - `AprobarHito`, que aprueba varias tareas, hace su chequeo por tarea con `de_otra_persona` antes de llamar a `aprobable`. El orden de las comprobaciones de F4-2 no cambia: otra persona va primero en los dos caminos.
- **`toma` usa `tarea_propia`.** Hoy mira primero si la tarea es suya y ya está empezada, y después otra persona. Es equivalente llamar antes a `tarea_propia`, porque con la tarea propia `de_otra_persona` da `None`, y luego mirar «mía y empezada».

### 2. 4D-16: un solo `traer`

`plan::traer` (`plan/mod.rs:405`), que localiza el principal y hace `fetch` si hay remoto, pasa a `git::traer(g, dir, op) -> Result<(), Informe>` en `git/mod.rs`. Lo usan:
- `plan`;
- las dos copias en línea de `ciclo/mod.rs` (`:201-209` y `:330-338`);
- `revision/mod.rs:200-207`;
- `toma/mod.rs:133-140`.

Antes de sustituir, se comprueba que cada copia hace exactamente lo mismo (mismo `op` en `hay_remoto`, mismo informe de fallo). Si alguna difiere, la diferencia entra como parámetro y queda anotada.

### 3. 4D-17: una sola escritura de la fase en `tarea.md`

Se crea `estado::cambio_de_fase(t, cuerpo, ahora, fase, modo, decidido_por) -> Cambio` en `estado/tareas.rs`. Pone `actualizado` con `instante[..10]`, añade la transición con la fecha, la fase, el modo, `decidido_por` y `VERSION`, y devuelve el `Cambio` de `{id}/tarea.md`.

Sustituye a las copias de:
- `revision/operacion.rs:162-175`;
- `ciclo/operacion.rs:96-110` (`Lanzada::escribir`, que se borra o pasa a llamarla);
- `plan/aprobar.rs:257-273`;
- `plan/operacion.rs:493-507`;
- `toma/operacion.rs:236-246`.

El estado nuevo de la tarea lo sigue poniendo cada operación antes de llamarla.

## Reutilizacion (Regla 4D)

- Se reutiliza `estado::tarea_propia`, el preámbulo de A8-07, y `de_otra_persona` en el hito. `Dueno` sustituye a 8 campos `RefCell` y 11 métodos iguales, y `Fallo::de_tarea` a 4 métodos y un cierre.
- `git::traer` es la función que ya existía en `plan`, ahora usada por cinco llamadores.
- `cambio_de_fase` sustituye a cinco copias, entre ellas la ya extraída en ciclo, que desaparece.
- Balance: −15 funciones o métodos, aproximadamente, y +3.
- Buscado con `git grep`: `dueno: RefCell`, `fn dueno(&self)`, `fn rechazo(&self`, `de_otra_persona(`, `hay_remoto(`, `git::fetch(`, `anadir_transicion(` y `Transicion {`.

## Riesgos aceptados y que los contiene

- **Toca las operaciones de cuatro órdenes.** Las salidas no cambian; lo contienen los tests de contrato y de integración (`tests/aprobar.rs`, `ciclo`, `plan`, `revision`, `toma`), que comparan líneas exactas.
- **Orden de comprobaciones en `toma` y `approve`.** Lo contienen los tests existentes de «de otra persona» y de «ya empezada», y uno nuevo si alguno no lo cubre.
- **Solape con la ola 6.** La ola 6 toca la transacción con el ROADMAP en `toma`, `revision` y `lib`, y parte de develop con esta integrada.

## Plan de pruebas

Tests nuevos por criterio:

- **4D-15 (2 tests):**
  - `Dueno` limpia, guarda y devuelve el login;
  - `approve` de una tarea de otra persona y de un hito con una tarea de otra persona dan el rechazo con `asignado=`.
  - Mutante: no guardar el login en `tarea_propia` → rojo.
- **4D-16 (1 test):** `git::traer` sin remoto no hace `fetch`, y con un remoto inaccesible devuelve el informe del `fetch`. Mutante: hacer siempre `fetch` → rojo.
- **4D-17 (1 test):** `cambio_de_fase` pone la fecha y la fila de transición con su versión. Mutante: no añadir la transición → rojo. Las salidas de las cinco órdenes las cubren sus tests.
- **Tests pesados:** ninguno.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»):

1. El chequeo de otra persona sale de `aprobable` y lo hace cada llamador (`tarea_propia` en una tarea, `de_otra_persona` por tarea en el hito): sí (opción recomendada).
2. `git::traer` en el módulo `git`: sí.
