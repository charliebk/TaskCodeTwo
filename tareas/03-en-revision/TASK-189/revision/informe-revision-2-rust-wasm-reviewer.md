# Informe de revision — TASK-189 (ronda 2)

- Commit revisado: 43fabaca54c7164bc83c3b0f51101cd23fc915a2
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:294 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/git/puerto.rs:936 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — la correccion cubre los fallos sin `fatal:`, pero un pre-push que imprime `fatal:` sigue en `sinred` con 3 ejecuciones del hook

La rama nueva de `intento_push` exige `!s.stderr.contains("fatal:")`. Un pre-push
que sale con error y cuyo propio texto contiene `fatal:` (un script que llama a
`git` y falla, por ejemplo) no entra en esa rama: cae en el `_` y se clasifica
como `sinred`. Resultado: se reintenta, el hook corre otra vez por intento y el
diagnostico dice "sin red", que es el sintoma original de IMP-1.

Reproduccion (clon propio, test temporal anadido a `tests/git_push.rs` y revertido):
hook `pre-push` con `echo 'fatal: lint' >&2; exit 1`, `guardar` y luego `push`
con `SIN_ESPERA`. Salida medida: `push sinred rama=feature/task-008-lfs intentos=3`,
testigo `pre-push` x3. Con las esperas de produccion son 3 s de espera y 3 ejecuciones.

Lo que si queda resuelto (verificado): el caso sin `fatal:` (hook que sale 1 con
o sin texto, o con `lint: fallo`) da `denegada motivo=hook-local` en un intento
(`tests/git_push.rs::guardar_y_push_corren_los_hooks_del_proyecto`, que pasa).

## Alcance

Diff de la ronda (43fabaca..HEAD, codigo): `crates/tc2/src/git/puerto.rs`,
`crates/tc2/src/git/remoto.rs`, `crates/tc2/src/i18n/catalogo/git.rs`,
`crates/tc2/tests/git_push.rs` y los ADR F1-4 y F1-8. No hay `#[wasm_bindgen]`
ni cambios de `Cargo.lock`: el limite JS-WASM no se toca.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-189-r2-rust` (rama de la tarea, `CARGO_TARGET_DIR` dentro del clon). El clon se borra al terminar.
- `cargo test -p tc2 --locked --test git_push --test git_casos_limite`: git_casos_limite 7 ok, git_push 4 ok (incluye `guardar_y_push_corren_los_hooks_del_proyecto`).
- `cargo test -p tc2 --locked --lib git::puerto`: 10 ok.
- No ejecutado (fuera del encargo): `cargo fmt --check`, `cargo clippy`, suite completa del workspace y build `wasm32`. La ronda 1 ya los dejo como base y esta ronda no toca codigo Rust nuevo fuera de los tests.
- Mutacion de MEN-1: `Drop` de `HooksDeLaPersona` con `self.git.hooks.set(false)` en lugar de `set(self.antes)`. Resultado: `los_hooks_de_la_persona_solo_en_commit_y_push` FALLA en la aserción `anidado` (puerto.rs:936); el resto del modulo en verde. Revertido (`git checkout`, clon limpio). La aserción anidada cubre ahora la regresion que la ronda 1 dejo sin test.
- Respuesta a la pregunta de la peticion (¿puede un fallo real caer en la rama nueva con el guardia activo?): en los casos probados con git 2.56, no. Todo fallo de red o del remoto que probe lleva `fatal:` en stderr: remoto inexistente (`'<ruta>' does not appear to be a git repository` + `fatal: Could not read from remote repository`), receive-pack que muere (`fatal: the remote end hung up unexpectedly`), receive-pack que cierra stdin (`fatal: the remote end hung up unexpectedly` + `fatal: unable to write flush packet`). Un corte a mitad de envio no lo he reproducido; por lo que hay en el binario de git (`[remote failure]`, `unexpected disconnect`), deberia dejar linea de porcelana y no caer en la rama, que exige que no la haya. Queda como verificacion no hecha. Con refspec sin ref local, git da `error: src refspec ... does not match any` sin `fatal:` y la rama lo clasificaria como `hook-local`; pero `push_paso` publica la rama actual, que existe, asi que en produccion no se alcanza (nota, no hallazgo). Un hook que no arranca (`cannot spawn`) da `hook-local`, que es lo correcto.

## Revisado sin hallazgos

- Compilacion del cambio de firma `que_hacer_al_publicar(r, motivo)`: unico llamador en `informe_publicacion`; el motivo llega por `p.motivo`, sin copias ni errores nuevos.
- `con_hooks()` solo lee el `Cell<bool>`; no cambia el contrato de `Git` (`!Sync` ya lo era por `RefCell`).
- Catalogo `QUE_HACER_HOOK_LOCAL` con es/en: presente y usado solo por la rama `hook-local`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (MEN-1 queda cubierto: la mutacion de `Drop` hace fallar el test)

## Lecturas fuera del contexto permitido

- `/ucrt64/bin/../libexec/git-core/git.exe` (solo `grep -a` de cadenas de error de git 2.56, para comprobar `[remote failure]` y `unexpected disconnect`): no es fichero del repo; motivo, confirmar que la porcelana de un corte de envio no cae en la rama nueva.
- `crates/tc2/tests/git_push.rs`, `crates/tc2/src/git/remoto.rs` y `puerto.rs`: dentro del contexto permitido.
