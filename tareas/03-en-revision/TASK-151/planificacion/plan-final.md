# Plan — TASK-151: Regla 4D: Identidad de tarea y arreglo de formato-1

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 60 min

Señales: 7 ficheros de código (`tarea/modelo.rs`, `git/mod.rs`, `estado/tareas.rs`, `alta.rs`, `estado/dueno.rs`, `ciclo/mod.rs`, `toma/mod.rs`), dos capas (modelo de tarea y órdenes) y 3 criterios. La ola ya está dimensionada en la auditoría (`docs/auditoria-4d-2026-11-25.md`, ola 1). **No se trocea**: los tres criterios tocan los mismos ficheros y la suite completa es una sola.

Un commit por ID del informe:

1. **4D-01: una sola regla de ID.** La fuente es `tarea::id_valido` (`crates/tc2/src/tarea/modelo.rs:109`): `TASK-` y al menos tres cifras, con una minúscula final opcional (troceo).
   - `git::es_id` (`git/mod.rs:258`) delega en ella. Así `start`, `review`, `plan`, `approve`, `descartar`, `pausa`, `liberar`, `progreso`, `estimacion`, `seleccion --tarea`, `comprobar-id`, `worktree` y `AnotacionConDueno` aceptan `TASK-012a`.
   - Se añade `tarea::id_de_carpeta(carpeta) -> Option<String>`. Compara el prefijo sin distinguir mayúsculas, como hoy, y aplica `id_valido` a lo demás. La usan `estado::es_tarea_md` (`estado/tareas.rs:17`) y `alta::numero`/`alta::es_tarea_md` (`alta.rs:537` y `:634`). El alta sigue sin contar las carpetas con sufijo para el siguiente número ni para las parecidas, como hoy, pero lo dice sobre la regla común.
   - `hallazgos::es_id` (`hallazgos/mod.rs:615`) es el ID de un hallazgo y no el de una tarea: no se toca.
   - El extractor de IDs de las ramas (`git/rama.rs:54-60`) solo busca el número para el siguiente ID: se comprueba que una rama `feature/task-012a-x` no rompe `ids_con_rama` ni `comprobar_id`, con un test.
2. **4D-02: una sola decisión del arreglo de formato-1.** En `estado/dueno.rs` se crea `con_arreglo(i: Informe) -> Informe`: en un rechazo con `motivo=formato-1` añade `arreglo=tc2 actualizar`. La usan `con_dueno` (`dueno.rs:98`), `ciclo::con_rechazo` (`ciclo/mod.rs:297`) y `toma::rechazo_de_toma` (`toma/mod.rs:124`), y desaparecen los tres brazos `"formato-1"`. El de `pausada` (`tc2 reanudar`) es propio de toma y se queda.
3. **4D-03: AnotacionConDueno cumple lo que promete.** `leer` (`dueno.rs:77-87`) acepta un número de hito como id cuando la orden es `approve-hito`, que es lo que escribe `AprobarHito::anotacion` (`plan/aprobar.rs:363-371`). En las demás órdenes sigue exigiendo un ID de tarea. Se actualiza el doc del campo.

## Reutilizacion (Regla 4D)

- Se reutiliza `tarea::id_valido`, que ya existe y es la regla más completa: la del modelo, que valida el `id:` de cada `tarea.md` (`modelo.rs:421`). No se crea una regla nueva. `git::es_id` queda como envoltorio de una línea para no tocar sus 25 llamadas; si el revisor lo considera diluvio, se sustituyen las llamadas.
- `id_de_carpeta` es nueva porque la lectura del estado necesita el ID desde una ruta. Sustituye a dos funciones (`estado::es_tarea_md` por dentro y `alta::es_tarea_md`/`numero`), así que el balance es de una función menos.
- `con_arreglo` sustituye tres brazos `match` iguales. Vive en `estado::dueno` junto a `con_dueno`, el ayudante de rechazos de A8-09.
- Buscado con `git grep`: `es_id(`, `id_valido(`, `es_tarea_md(`, `"formato-1"` y `tc2 actualizar`. No hay más copias de la regla de ID de tarea. `plataforma/credenciales.rs:231` (`id_valido`) es el id de una App de GitHub, otro concepto.

## Riesgos aceptados y que los contiene

- **Lo que ya no se lee.** Carpetas `TASK-1/` o `TASK-01/` (menos de tres cifras) dejan de leerse como tareas y dejan de contar en el siguiente ID del alta. Lo contiene que su `tarea.md` ya fallaba al leer el `id:` con `id_valido`. El cambio de expectativa en `estado/tareas.rs:188-210` se anota en el Resultado.
- **Más IDs aceptados.** Aceptar sufijo en la capa git abre `start TASK-012a`. Lo contienen el test de la rama con sufijo (enfoque, paso 1) y un test de punta a punta de `start` con un ID troceado.
- **Solape con otras olas.** Las demás olas también tocan `estado/dueno.rs` y `toma/mod.rs` (olas 4 y 5). Esta va primero y las siguientes parten de develop.

## Plan de pruebas

Tests nuevos por criterio:

- **4D-01 (3 tests):**
  - `id_de_carpeta`, con la tabla de rutas válidas e inválidas y el cambio de `TASK-1` anotado;
  - `git::es_id` acepta `TASK-012a` y rechaza `TASK-01ab`;
  - punta a punta: `tc2 start TASK-012a` sale del uso y llega a la operación, en `tests/toma.rs` o en la tabla de `lib.rs:903`.
  - Mutante esperado en rojo: volver a la regla sin sufijo en `es_id`.
- **4D-02 (1 test):** `con_arreglo` sobre un rechazo `formato-1` de las tres órdenes. Mutante: quitar la llamada en una de ellas pone en rojo su test. Los tests existentes de `start` con una tarea de formato 1 siguen en verde.
- **4D-03 (1 test):** ida y vuelta de `approve-hito|4|7|ana`, y una orden normal con un número sigue dando `None`.
- **Tests pesados:** ninguno.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-25: «empezamos con TASK-151», modo automático con la opción recomendada):

1. Todas las órdenes aceptan IDs troceados (`TASK-012a`): sí.
2. Las carpetas de la rama de estado conservan el prefijo sin distinguir mayúsculas: sí.
3. MEN-1: `leer` acepta el número de hito en `approve-hito`, en vez de quitar la promesa: sí.
