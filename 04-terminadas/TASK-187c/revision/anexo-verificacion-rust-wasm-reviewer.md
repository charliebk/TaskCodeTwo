# Anexo de verificación — rust-wasm-reviewer (TASK-187c, ronda 3)

- **Revisor:** rust-wasm-reviewer (verificación acotada, independiente).
- **Commit revisado (HEAD):** `fe3aedb945e50dba651dbede2873a6c80f550cb6` (`fe3aedb9`, rama `feature/task-187-transaccion-vuelta-atras-y-reanudacion-d`).
- **Alcance:** `d4911dde..HEAD -- crates`, es decir `bc610900` (aviso 4D: `escritura::si_existia`, `borrar_carpeta`, `progreso::fichero::quitar_si_existe`) y `9b2ef695` (MEN-4 y MEN-3 de la ronda 2).

## Ejecutado

Trabajé sobre un clon propio en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-187c-v-rust`, en la rama de la tarea. El repo original no se modificó salvo este anexo. Clon borrado al terminar.

| Verificación | Resultado |
|---|---|
| `cargo test -p tc2 --lib -- migrar progreso escritura i18n` | 67 passed, 0 failed |
| `cargo test -p tc2 --test actualizar_proyecto` | 20 passed, 0 failed |
| `cargo clippy -p tc2 --all-targets -- -D warnings` | Sin incidencias |

### Mutaciones (cada una en el clon, restaurada con `git checkout`)

| Mutación | Corrección que cubre | Resultado |
|---|---|---|
| M1: `(Err(i), Err(_)) => Err(i)` (sin `cache-subtree=sin-borrar`) | MEN-4 | Rojo: `fallo_de_construir_antes_que_la_cache` (aserción en `aplicar.rs:365`) |
| M2: `(Err(_), Err(c)) => Err(c.con(...))` (gana el fallo de la caché) | MEN-4 | Rojo: `fallo_de_construir_antes_que_la_cache` (aserción en `aplicar.rs:364`) |
| M3: `si_existia` sin tolerancia a `NotFound` | `bc610900` | Rojo: 4 tests de lib (`ida_y_vuelta`, `anterior_y_fichero_a_medias`, `t6_leer_valida_y_tramo_sanea`, `exclude_solo_si_la_anadio`) y 4 de integración (`fallo_en_fijar_vuelve_atras`, `plan_valido_ensaya_y_deja_limpio`, `adelantar_falla_tras_formato_2`, `exclude_previo_no_se_toca`) |
| M4: sin los argumentos `formato2` y `estado` en `MARCADOR_INVALIDO` (`marcador.rs`) | MEN-3 | Rojo: `marcador_con_los_sha_y_paro` (integración). Los tests de lib siguen verdes |

Las mutaciones M1 a M4 pasan a rojo, así que las dos correcciones tienen red. El texto de `MARCADOR_INVALIDO` queda cubierto por un test de integración.

## Lectura del diff

- **`bc610900`:** `si_existia` conserva la semántica anterior (`NotFound` es éxito, el resto sale). `borrar_carpeta` y `quitar_si_existe` son envoltorios finos. Sin cambio de comportamiento.
- **MEN-4 (`con_la_cache`):** las cuatro combinaciones son correctas. Con los dos fallos gana `construir` y añade `cache-subtree=sin-borrar`, que es lo que pide la ronda 2. Con un solo fallo, se propaga ese. Se mantiene el orden: `construir` se ejecuta antes de borrar la caché, como antes.
- **MEN-3 (texto de `MARCADOR_INVALIDO`):** el texto nuevo ya no pide leer los SHA como paso incondicional. Lo condiciona: «si aun se leen sus SHA, borra las ramas ... solo si siguen en ellos; si no, compara esas ramas con git log antes de borrarlas». Eso recoge la propuesta de la ronda 2 (no borrar ramas por nombre si no se pueden leer los SHA). Queda un residuo, ver hallazgo VR-1.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| VR-1 | MENOR | abierto (no bloquea) | `crates/tc2/src/i18n/catalogo/actualizar.rs:142-143` | Residuo de la ronda 2, rust-wasm MEN-3 (cierre parcial) |

**VR-1 (MENOR).** Tras el paso condicionado de las ramas, el texto de `MARCADOR_INVALIDO` sigue con pasos incondicionales: «quita /tareas/ de .git/info/exclude si no la pusiste tu, borra .git/subtree-cache y la carpeta del marcador». Cuando el marcador no se entiende, el campo `exclude_tareas` no se puede leer, así que la persona no sabe si la línea la puso la herramienta. El texto puede llevarla a quitar una línea que no debe tocar. Propuesta: condicionar también ese paso a que el marcador sea legible, o decir que, si no se lee, se revise `info/exclude` a mano. No hay pérdida de datos y el texto no se ejecuta solo, por eso no es IMPORTANTE. No se cubre con ningún test.

Sin hallazgos CRÍTICO ni IMPORTANTE en el alcance `d4911dde..HEAD -- crates`.

## Veredicto propuesto

**Aprobado**, con el MENOR VR-1 documentado en el `## Resultado` de la tarea. Las dos correcciones de la ronda 2 (MEN-4 y MEN-3) y el cambio compartido de `bc610900` se verifican con evidencia (tests en rojo al mutar, tests y clippy en verde). No hay commits del revisor: el anexo queda sin commitear.
