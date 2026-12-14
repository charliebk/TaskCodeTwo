# Informe de revision — TASK-189 (ronda 2)

- Commit revisado: 43fabaca54c7164bc83c3b0f51101cd23fc915a2
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:297 (intento_push) | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/tests/git_push.rs (bloque actualizar_rama) | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/git/puerto.rs:925 (test unitario) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/tests/git_push.rs (guardar y caso de hook que falla) | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/i18n/catalogo/git.rs:114 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### Verificacion de la ronda

Clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-189-r2-cal` (rama de la tarea, `CARGO_TARGET_DIR` dentro del clon). El HEAD del clon es f03968b3 (solo anade `tareas/`); `git diff 43fabaca HEAD -- crates docs` esta vacio, asi que el codigo revisado es el de 43fabaca.

Ordenes ejecutadas, solo las pedidas:

- `cargo test -p tc2 --locked --test git_push`: 4 de 4 en verde.
- `cargo test -p tc2 --locked --lib git::puerto`: 10 de 10 en verde.

La suite entera no se ha corrido: la peticion no trae una verificacion de la ronda en verde para este commit y se acotaron los comandos a esos dos. Los mutantes se aplicaron con `sed` en el clon y se revirtieron con `git checkout` tras cada uno.

### IMP-1 — un pre-push que falla se denegaba como sinred y se reintentaba: corregido

Reproduccion del fallo original: quitando la rama nueva de `intento_push` (`None if false && git.con_hooks()`), el test de integracion sale en rojo con `push sinred rama=feature/task-008-lfs intentos=3` (esperado `Denegada`). Es exactamente el sintoma de la ronda 1.

Con la correccion: `push` devuelve `Denegada`, `motivo=hook-local` e `intentos=1`, y el hook corre una sola vez (`pre-commit\npre-push\n`). Las adendas de F1-4 y F1-8 describen ese comportamiento y coinciden con el codigo.

### IMP-2 — el guardia de actualizar-rama sin test: corregido

Mutacion: se quita `let _hooks = git.hooks_de_la_persona();` del bloque de `actualizar` (remoto.rs:542). `cargo test --test git_push` pasa a rojo en el bloque nuevo de `actualizar_rama`: `assertion left == right failed: actualizar-rama ok base=origin/develop commit=6254fdfb publicada=si`, con `left: ""` y `right: "pre-push\n"`. Tres tests verdes y uno rojo.

### MEN-1 — `Tag` como negativo en el unitario: corregido

Mutacion: `matches!(sub, Subcomando::Commit | Subcomando::Push)` pasa a `... | Subcomando::Push | Subcomando::Tag` (puerto.rs:640). `cargo test --lib git::puerto` pasa a rojo en `los_hooks_de_la_persona_solo_en_commit_y_push`, panico en puerto.rs:927 (la asercion de `sin_hooks_en` dentro del bucle, que ahora incluye `Tag`). Nueve verdes y uno rojo.

### MEN-2 — resultado de `guardar` comprobado y caso de hook que falla: corregido

El resultado de `git::guardar` ya se comprueba (`assert_eq!(i.resultado, Resultado::Ok, ...)`). Y hay un caso de pre-push que falla (`exit 1`) con sus asercion de `Denegada`, `motivo=hook-local` e `intentos=1` (ver IMP-1, que es ese test).

Queda sin cubrir un pre-commit que falla dentro de `guardar`, que la adenda de F1-8 da por hecho ("un hook que falla hace fallar `guardar`"). No es un hallazgo de esta ronda: el MEN-2 de la ronda 1 pedia el caso del push, y ese se cubre.

### MEN-3 — ortografia del texto nuevo: abierto

`crates/tc2/src/i18n/catalogo/git.rs:114`, el texto `QUE_HACER_HOOK_LOCAL` (es): "un hook del proyecto (pre-push) paro el push". Es pretérito, debe ser "paró". Lo introduce la correccion, asi que entra en esta ronda. Es un cambio de una letra; no bloquea el cierre si se corrige con `taskctl verificar-menores`.

### Mutaciones que se ponen rojas

| Mutacion | Test | Resultado |
|---|---|---|
| Quitar guardia de `actualizar` (remoto.rs:542) | `git_push` | rojo (IMP-2) |
| `Tag` con hooks (puerto.rs:640) | `git::puerto` | rojo (MEN-1) |
| Rama `hook-local` desactivada (remoto.rs:297) | `git_push` | rojo, `sinred intentos=3` (IMP-1) |
| `Drop` del guardia que no restaura (puerto.rs:~433) | `git::puerto` | rojo en la prueba de guardia anidado (puerto.rs:936) |

Las cuatro proteccion nuevas tienen un test que se pone rojo al quitarla.

### Nota fuera de la tabla (no es hallazgo de esta ronda)

- La rama `hook-local` exige que stderr no tenga `fatal:`. Si un pre-push propio imprime una linea `fatal:` antes de salir con error, el push cae en la rama antigua y se reintenta. No lo he reproducido: la regla de la peticion limita los comandos a los dos tests. Queda como caso a comprobar con el pre-push real de LFS si alguna vez imprime `fatal:`.
- El `guardar` con pre-commit que falla no tiene test (ver MEN-2).

## Regla 4D

- Duplicacion: cumple. Un unico guardia (`hooks_de_la_persona`) y un accesor `con_hooks` que lee el mismo `Cell`. La cadena `"hook-local"` esta en una constante `MOTIVO_HOOK_LOCAL`.
- Desviacion: cumple. El diff solo toca la correccion de la ronda 1 y su documentacion.
- Diluvio: cumple. Un helper de 3 lineas y una rama de `match`.
- Disfraz: cumple. IMP-2 y MEN-1 quedaron resueltos: los tests nuevos se ponen rojos con sus mutantes.

## Lecturas fuera del contexto permitido

- `taskctl` `revision.md` y la skill `code-quality-reviewer` (instrucciones del proceso, no codigo): para aplicar la plantilla del informe y la clasificacion.
- `tareas/03-en-revision/TASK-189/revision/informe-revision-1-code-quality-reviewer.md`: para cerrar los hallazgos de la ronda 1 (los IDs y su severidad), que la peticion cita.
