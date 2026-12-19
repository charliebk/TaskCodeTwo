# Informe de revision — TASK-154 (ronda 2)

- Commit revisado: a9214c379f3c51659c732b32cac07ec92c265548
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/confianza/mod.rs:327 y crates/tc2/src/verificacion/ejecutar.rs:210 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos nuevos en esta ronda (ni CRITICO ni IMPORTANTE ni MENOR).

### Verificacion de IMP-1 (corregido)

- Estado: corregido. Los dos cierres que escribian `i.comando = NOMBRE.to_owned()` a mano pasan ahora por `i.renombrado(NOMBRE)` (`crates/tc2/src/confianza/mod.rs:327` y `crates/tc2/src/verificacion/ejecutar.rs:210`).
- Comprobacion: `git grep '\.comando = '` y `git grep 'clone_into(&mut i.comando'` sobre `crates/tc2/src` no devuelven nada; `git grep '\bcomando\s*=[^=]'` tampoco encuentra otras asignaciones directas.
- Equivalencia: `Informe::renombrado` (`crates/tc2/src/contrato.rs:139`) hace `op.clone_into(&mut self.comando)` y no toca nada mas. Con el cierre antiguo, la asignacion deja el mismo `comando` y el mismo resto de campos. El cambio es de forma, no de comportamiento.
- Regresion abierta por la correccion: ninguna. El tipo que llega al `map_err` sigue siendo `Informe` en ambos sitios, compila, clippy sin avisos, y la suite pasa.
- Nota (no es hallazgo): ninguno de los tests que cubren esos dos cierres fija el `comando` de un fallo de `del_arbol` en esos caminos. Esa cobertura no cambia con el diff: el cierre antiguo tampoco la tenia.

### Verificacion de MEN-1 (corregido, comprobado por quien coordina; no reverificado)

- `docs/adr/F1-6-identidades-agente-revisor-persona.md:985`: nueva adenda que dice que `Git::con_entorno_extra` se unifico en `Git::con_entorno` y que sus menciones se leen como `con_entorno`. Es la opcion que propuso la ronda 1.
- Las menciones originales de `con_entorno_extra` (lineas 784, 837 y 928) siguen en el texto, cubiertas por la adenda. Esto es lo que se propuso, no un hallazgo.

## Reproduccion

- Clon: `git clone --branch fix/task-154-regla-4d-capa-de-ordenes-de-git-y-estado` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-154-r2\clon`, `CARGO_TARGET_DIR` propio en `...\task-154-r2\target`. HEAD del clon `ec17f5c`, que solo anade la peticion sobre `a9214c3` (`git diff --stat a9214c3 ec17f5c` fuera de `tareas/` vacio). El repo original no se ha tocado.
- Puerta determinista:
  - `cargo fmt --all --check`: limpio (exit 0).
  - `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos (exit 0).
  - Suite `cargo test --locked --workspace --no-fail-fast`, una sola pasada sobre `a9214c3` (el mismo codigo que `ec17f5c`): **51 binarios de test, 882 ok, 0 fallidos, 13 ignorados**. Coincide con la ronda 1 (que tambien dio 882 ok, 0 fallidos, 13 ignorados).
- Sin mutacion adicional en esta ronda: el cambio de IMP-1 es una equivalencia de forma, y el mutante de `Informe::renombrado` ya se comprobo en la ronda 1 (rojo en `contrato::tests::renombrado_cambia_solo_el_comando`).

## Alcance

Diff de la correccion: `git diff 61390fa..a9214c3` restringido a `crates/tc2/src/confianza/mod.rs`, `crates/tc2/src/verificacion/ejecutar.rs` y `docs/adr/F1-6-identidades-agente-revisor-persona.md`. Limite JS-WASM: no aplica (crate de CLI nativo, sin firmas `#[wasm_bindgen]` tocadas en esta ronda).

## Revisado sin hallazgos

- Equivalencia del cierre nuevo frente al antiguo en los dos modulos (ver IMP-1).
- No quedan asignaciones directas de `comando` en `crates/tc2/src`.
- Formato, clippy y suite en verde sobre el commit revisado.
- La adenda del ADR no introduce ningun nombre nuevo que no exista en el codigo: el nombre que cita, `Git::con_entorno`, es el que queda en `crates/tc2/src` (`git grep 'con_entorno_extra'` fuera de `docs/auditoria-4d*` y `tareas/` solo devuelve las lineas del ADR).

## Regla 4D

- Duplicacion: cumple (IMP-1 corregido: los dos cierres usan `Informe::renombrado`, sin copias restantes).
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- crates/tc2/src/contrato.rs (lineas 130-150 y `git grep 'fn renombrado'`): definicion de `Informe::renombrado`, para comprobar la equivalencia de IMP-1.
- crates/tc2/src/ (varios `git grep`): busqueda de asignaciones de `comando` y de usos de `confianza` y `del_arbol` en tests, para comprobar que no quedan cierres a mano.
- docs/adr/F1-6-identidades-agente-revisor-persona.md (solo las lineas de `git grep 'con_entorno_extra'`): comprobar que la adenda cubre las menciones de MEN-1.
- tareas/03-en-revision/TASK-154/revision/informe-revision-1-rust-wasm-reviewer.md: contexto de IMP-1 y MEN-1 (lo que se pidio corregir).
- Skills de revision (`rust-wasm-reviewer/SKILL.md` y `task-workflow/revision.md`): reglas de la plantilla y del veredicto.
- No se leyo `tareas/03-en-revision/TASK-154/tarea.md` ni la planificacion: la verificacion de IMP-1 y MEN-1 no las necesitaba.

## Veredicto recomendado

`aprobada`: no quedan CRITICO ni IMPORTANTE abiertos. IMP-1 esta corregido y verificado, MEN-1 esta resuelto con la adenda, la correccion no abre ningun fallo nuevo y la suite, el formato y clippy estan en verde sobre el commit revisado. El veredicto final lo escribe `taskctl veredicto`; esta linea queda como PENDIENTE segun la peticion.
