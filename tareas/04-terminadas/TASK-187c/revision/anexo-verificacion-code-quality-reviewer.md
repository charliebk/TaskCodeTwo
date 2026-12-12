# Anexo de verificacion — TASK-187c (code-quality-reviewer, ronda 3)

- Revisor: code-quality-reviewer
- Commit revisado: fe3aedb9 (HEAD de la rama `feature/task-187-transaccion-vuelta-atras-y-reanudacion-d`)
- Alcance: `d4911dde..HEAD -- crates` (44 lineas añadidas y 15 quitadas en 5 ficheros; incluye las correcciones de ronda 2, bc610900 y 9b2ef695)
- Tipo: verificacion acotada de lo que entró tras la peticion de la ronda 2. No es una revision completa nueva.

## Ejecutado

Clon propio en `C:\Users\nullcad2025\AppData\Local\pruebas-claude\TaskCodeTwo\task-187c-v-cq`, rama de la tarea. Repo original sin tocar.

| Comando | Resultado |
|---|---|
| `cargo test -p tc2 --lib -- migrar progreso escritura i18n` | 67 ok, 0 fallos (672 filtrados) |
| `cargo test -p tc2 --test actualizar_proyecto` | 20 ok, 0 fallos |

Mutaciones (cada una sobre el clon y restaurada con `git checkout`; el árbol quedó limpio tras cada una):

| Mutacion | Resultado |
|---|---|
| MEN-4: en `con_la_cache`, la rama `(Err(i), Err(_))` devuelve `Err(i)` sin `cache-subtree=sin-borrar` | Rojo: `migrar::aplicar::tests::fallo_de_construir_antes_que_la_cache` (aplicar.rs:365). Corregido, con red. |
| MEN-3: `actualizar.rs` vuelto a `d4911dde` (texto antiguo con `{deshacer}`) | Rojo en `actualizar_proyecto` (`marcador_con_los_sha_y_paro`). Pero el rojo viene del hueco `{deshacer}` sin valor (`debug_assert` en `i18n/mod.rs:161`), no de comprobar el texto. |
| MEN-3, solo texto: se altera el texto nuevo (`Abrelo a mano XX`) | Verde en los dos comandos. Ningun test fija el contenido de `MARCADOR_INVALIDO`. |
| Refactor bc610900: `si_existia` traga todos los errores (`Err(e) if false`) | Verde en los dos comandos. Ningun test comprueba que un error distinto de `NotFound` se propague por `si_existia`, `borrar_carpeta` ni `quitar_si_existe`. |

Comprobacion del texto de `MARCADOR_INVALIDO` (MEN-3):

- Es cierto. `actualizar --simular` existe (lo dice el propio uso del catalogo, actualizar.rs:42). Los placeholders `{formato2}` y `{estado}` se rellenan en `marcador.rs` con `RamaPropia::Formato2` y `RamaPropia::Estado`, que son los nombres de las ramas. `.git/subtree-cache` y la carpeta del marcador son los mismos sitios que borra la vuelta atras (aplicar.rs:248).
- Dice qué hacer: abrir el marcador a mano, borrar las ramas solo si siguen en sus SHA (o comparar con `git log` si no), quitar `/tareas/` de `info/exclude` si no se añadió a mano, borrar la cache y la carpeta, y repetir `--simular`.
- Limitaciones del texto: el paso de `/tareas/` dice «si no la pusiste tu» sin saber si el marcador es legible. Lo asumo válido, porque el texto solo aplica cuando el marcador no se entiende.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-5 | MENOR | abierto (no bloquea) | crates/tc2/src/i18n/catalogo/actualizar.rs:142 | implementacion |
| MEN-6 | MENOR | abierto (no bloquea) | crates/tc2/src/escritura.rs:38 | implementacion |
| MEN-7 | MENOR | abierto (no bloquea) | crates/tc2/src/migrar/aplicar.rs:182 | implementacion |

MEN-5: el texto nuevo de `MARCADOR_INVALIDO` no tiene test que lo fije. Una alteracion del texto pasa en verde (mutacion de solo texto). Ademas, la ortografia del texto nuevo no sigue la regla de tildes de la sesion: «Abrelo» (debe ser «Ábrelo»), «aun» («aún»), «Despues» («Después»), y «solo si siguen en ellos» deja ambiguo el referente. El catalogo ya tiene textos sin tilde anteriores a esta tarea (p. ej. «despues» en `DESHACER_A_MANO`), así que es convencion del catalogo, no regresion. Recomendacion: corregirlo cuando se toque el catalogo; no bloquea.

MEN-6: `si_existia` es el unico punto de la regla de «no existe = exito» y ningun test comprueba la rama de error. Si alguien la cambia a `_ => Ok(())`, la suite sigue verde. Un test que cree un fichero sin permiso (o una ruta que no sea carpeta) y compruebe que `quitar_si_existe` y `borrar_carpeta` devuelven `Err` cubriría la rama. No bloquea.

MEN-7: en `con_la_cache`, cuando fallan `construir` y el borrado de la cache, se devuelve el error de `construir` con `cache-subtree=sin-borrar`, pero se descartan la ruta y el texto del error de la cache. Es lo que pidió la ronda 2 y el test lo fija. Solo queda sin el detalle de la cache, que el operador tendría que buscar a mano. No bloquea.

Sin hallazgos CRITICO ni IMPORTANTE en el alcance verificado. Las dos correcciones de ronda 2 (MEN-4 y MEN-3) estan verificadas: MEN-4 con test en rojo bajo mutacion; MEN-3 correcto en su contenido, aunque sin test que lo fije.

## Veredicto propuesto

Aprobada. Las correcciones MEN-4 y MEN-3 son correctas. MEN-5, MEN-6 y MEN-7 son MENORES documentados que no bloquean el cierre, según la regla de ciclo corto de la sesion. Si se toca otra vez el catalogo o `escritura.rs`, conviene cerrar MEN-5 y MEN-6 con un test.
