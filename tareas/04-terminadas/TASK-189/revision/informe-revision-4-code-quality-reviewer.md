# Informe de revision — TASK-189 (ronda 4)

- Commit revisado: 4e0dc5eff3c2f47160b6451327ba5768735372d6
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:286 (intento_push) | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/tests/git_push.rs (bloque actualizar_rama) | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/git/puerto.rs (pre_push_fallido) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos nuevos: ningun CRITICO, y la correccion no abre ningun fallo nuevo (ver las notas al final). Los tres pendientes de la ronda 3 quedan resueltos.

### Verificacion de los pendientes de la ronda 3

**IMP-1 — corregido.** La correccion pone los brazos `Some('=') if s.exito()` y `Some(' ' | '*') if s.exito()` por delante de `_ if hook.is_some()`. Ambos exigen codigo 0 del push, y un pre-push que falla hace fallar el push, asi que no puede haber hook fallido con push exitoso: el brazo del hook sigue cubriendo el caso que motivo IMP-1. Verificado por lectura del diff de la peticion. El test de integracion `guardar_y_push_corren_los_hooks_del_proyecto` no se ha ejecutado ni mutado en esta ronda (fuera del comando acotado).

**IMP-2 — corregido.** El bloque `actualizar` de `crates/tc2/tests/git_push.rs` (lineas 236-242) no cambia en esta ronda: sigue la aserción `corridos() == "pre-push\n"`. Verificado por lectura; no se ha repetido el mutante de la ronda 3.

**IMP-3 — corregido.** Reproduccion:
- Codigo de HEAD (clon propio): `cargo test -p tc2 --locked --lib git::puerto` da 11 passed, 0 failed, incluido `el_pre_push_fallido_se_lee_solo_del_git_del_push`. El commit 7961858b (HEAD de la rama) solo difiere de 4e0dc5ef en `tareas/`; el codigo es el mismo.
- Mutacion: en el clon, `todos.iter().filter(|e| e["sid"] == sid.as_str())` se cambio por `todos.iter()`. Resultado: `el_pre_push_fallido_se_lee_solo_del_git_del_push` FAILED, `assertion left == right failed`, `left: None`, `right: Some(1)` (puerto.rs:1015). El unitario se pone rojo sin el filtro. El fichero se restauro despues (`git checkout`).
- Caso de la ronda 3 (child_exit con `child_id` 1 y `code` 0 de un git anidado antes que el del hook): es la traza que monta `traza(0, 1)` del test, y el resultado correcto (`Some(1)`) lo da el filtro.
- Test de integracion con el git anidado (`git -c alias.zz='!true' zz` en el hook de `git_push.rs`): no ejecutado en esta ronda. Por lectura, el filtro por `sid` deja fuera los eventos del hijo (su `sid` es `P/...`), pero no lo he comprobado con el binario.

## Regla 4D

- Duplicacion: cumple. El filtro reutiliza la misma lista `eventos`; no hay helper nuevo duplicado en produccion.
- Desviacion: cumple. La correccion toca `puerto.rs`, `remoto.rs`, el test de `git_push.rs` y la adenda F1-8, todo de IMP-1 a IMP-3.
- Diluvio: cumple.
- Disfraz: cumple para el unitario nuevo (se pone rojo sin el filtro, por mutacion). El test de integracion no se ha mutado en esta ronda: no concluido.

## Notas (fuera de la tabla, no abren ronda)

**Adenda F1-8 (limites), dice la verdad.** Se comprueba contra el codigo:
- "filtrado por su sid": cierto (`pre_push_fallido` toma el `sid` del primer evento y filtra).
- "si esa carpeta no se puede crear no hay traza y el fallo se clasifica como antes": cierto (`push_con_traza` da `hook = None` si `create_dir` falla).
- "durante ese push, un `GIT_TRACE2_EVENT` de la persona queda sustituido": cierto (`cmd.env` lo sobrescribe).
- "un fallo de red dentro del propio hook es `hook-local`": cierto (el brazo `_ if hook.is_some()` va antes del de red).
- No verificado: que el campo `sid` exista en todas las versiones de git que use la persona. La adenda no lo acota.
- Omision (MENOR): la linea `Tests:` de la adenda no nombra `git::puerto::tests::el_pre_push_fallido_se_lee_solo_del_git_del_push`.

**Comentarios de proceso (MENOR).** `crates/tc2/src/git/puerto.rs` lineas 717 y 997 citan "ronda 3 de revision de TASK-189". Es una referencia que caduca; conviene dejar el motivo tecnico.

**Orden de los brazos en `intento_push` (nota).** Si un pre-push fallido coincidiera con un push exitoso, ahora daria `Publicado` y antes `Fallo`. Por el comportamiento de git no puede ocurrir, y no hay test que lo cubra. No lo tomo como hallazgo.

**Commit revisado (nota).** La peticion cita 4e0dc5ef y el HEAD de la rama es 7961858b; el diff entre ambos solo toca `tareas/`.

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-189/revision/informe-revision-3-code-quality-reviewer.md`: la peticion pide verificar IMP-1 a IMP-3 contra ese informe.
- `crates/tc2/` (busqueda por `pre_push_fallido`, `GIT_TRACE2`, `push_con_traza`, `sid`): para localizar el codigo; de los resultados solo se leyeron `puerto.rs` y `git_push.rs`.
