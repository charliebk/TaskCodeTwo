# Informe de revision — TASK-187c (ronda 2)

- Commit revisado: ef36b83935aefbf75452e11fb8eaaa36c9138ff5
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:113 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:171 | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/migrar/marcador.rs:67 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

**Sin hallazgos CRITICO ni IMPORTANTE nuevos.** La correccion no abre ningun fallo de comportamiento.

**MEN-1 (ronda 1), corregido.** `parada` ya anade `marcador=<ruta>`, `causa=` (el `motivo` o el `git` de la vuelta atras) y un diagnostico con el fallo, la parada y como deshacer a mano. Verificado con `fallo_y_vuelta_atras_parada` (nuevo en `actualizar_proyecto.rs`): con `tareas.lock` y `packed-refs.lock` vacios, la salida es `git=branch vuelta-atras=parada paso=ramas causa=update-ref marcador=...` y el diagnostico cita los dos bloqueos y «Para deshacerla a mano». Pasa. Es el caso reproducido en la ronda 1 como IMP-2 (el IMP-2 lo lleva el revisor de calidad).

**MEN-2 (ronda 1), corregido por lectura.** En `hasta_fijar` ahora se guarda `cache = borrar_cache_subtree(comun)`, luego `h?` y despues `cache?`: si `construir` falla, su motivo gana al de la cache. El orden es correcto. No reproducido: requiere que `construir` falle y, a la vez, que no se pueda borrar `subtree-cache` (permisos), poco fiable en Windows. Sin test que lo cubra; el riesgo original era menor.

**MEN-3 (nuevo, introducido por la correccion), abierto.** El catalogo de `MARCADOR_INVALIDO` (`{deshacer}`) reutiliza `a_mano`, que da por hecho un marcador legible: «borra las ramas ... si siguen en los SHA de "formato2" y "estado" del marcador», «quita la linea /tareas/ si "exclude_tareas" es true» y «borra .git/subtree-cache y la carpeta del marcador». Cuando el marcador no se entiende (JSON roto) o es de otra version (`version` distinta), esos campos pueden no leerse, y el consejo no es ejecutable tal cual. Hallazgo por lectura del texto y de `leer` (`marcador.rs`): no reproducido con un marcador roto. Sin perdida de datos: solo afecta al texto de ayuda. Propuesta: en ese caso decir que abra el marcador a mano y que, si no puede leer los SHA, no borre ramas por nombre.

## Alcance

- Ficheros `.rs` del diff `9a93791e..HEAD` en `crates`: `escritura.rs`, `git/rama.rs`, `i18n/catalogo/actualizar.rs`, `migrar.rs`, `migrar/aplicar.rs`, `migrar/marcador.rs`, `progreso/fichero.rs` (commit `bc610900`, por aviso 4D), `tests/actualizar_proyecto.rs`.
- Limite JS-WASM: no aplica. Crate nativo, sin cambios de firma `#[wasm_bindgen]`.

## Reproduccion

- Clon propio en `C:\Users\nullcad2025\AppData\Local\pruebas-claude\TaskCodeTwo\task-187c-r2-rust`, rama `feature/task-187-transaccion-vuelta-atras-y-reanudacion-d`, HEAD `ef36b839` (incluye `bc610900`, y `4c64d878`/`ef36b839` solo son de tareas/).
- `cargo test -p tc2 --lib -- migrar progreso escritura i18n`: 66 ok, 0 fallos.
- `cargo test -p tc2 --test actualizar_proyecto`: 20 ok, 0 fallos (incluye los dos tests nuevos `exclude_previo_no_se_toca` y `fallo_y_vuelta_atras_parada`).
- `cargo clippy -p tc2 --all-targets -- -D warnings`: sin avisos.
- `cargo fmt -p tc2 --check`: sin diferencias.
- `bc610900` (`escritura::si_existia`, `borrar_carpeta`, `progreso::fichero::quitar_si_existe`): mismo comportamiento que antes (NotFound es exito; otros errores salen). Los tres usos (`progreso`, `marcador::borrar_carpeta`, `aplicar::borrar_cache_subtree`) quedan como envoltorios finos del helper comun. Sin cambio de comportamiento.
- Notas fuera de la tabla (no abren ronda): el unit test `parada_con_su_causa` solo comprueba el diagnostico en `Idioma::Es`; el texto anidado en ingles no se prueba.

## Revisado sin hallazgos

- Orden de errores en `ejecutar`: las cuatro combinaciones `(hecho, vuelta_atras)` son exhaustivas; `(Ok, Err)` pasa `fallo=None` y el diagnostico no pierde nada.
- `borrar_propia` etiquetado con `git=update-ref`: `borrar_rama` solo lanza `update-ref -d`, asi que la causa es la correcta.
- `pub(super) a_mano` visible desde `marcador.rs` (hijo de `migrar`): compila y los tests pasan.
- `i18n`: cada placeholder nuevo aparece en `es` y `en` (`{deshacer}`, `{paso}`, `{parada}`, `{fallo}`, `{resto}`, `{formato2}`, `{estado}`, `{ruta}`), y el guarda de literales pasa.
- `unsafe`: ninguno.

## Regla 4D

- Duplicacion: cumple (los candidatos del informe automatico, `borrar_carpeta` ~ `quitar_si_existe` y `parada` ~ `parada`, ya son envoltorios del helper comun o nombres de dominios distintos).
- Desviacion: cumple (crate nativo, sin firma exportada).
- Diluvio: cumple.
- Disfraz: cumple (los dos tests nuevos comprueban la salida real de la CLI y los campos del informe, no un `Ok` provisional).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/migrar/marcador.rs` (`leer`, `ruta`), completo: para verificar la ruta de `MARCADOR_INVALIDO` y el origen de `version`/`exclude_tareas` (MEN-3).
- `crates/tc2/src/git/puerto.rs` (`borrar_rama`), solo la firma: para verificar que `borrar_propia` solo usa `update-ref -d` (causa `update-ref`).
