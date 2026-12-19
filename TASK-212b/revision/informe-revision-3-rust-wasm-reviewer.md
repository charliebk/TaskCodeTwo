# Informe de revision — TASK-212b (ronda 3)

- Commit revisado: 14c4e02b025e197f0b29f5ee8e4468cd4e5a71e2
- Revisor: rust-wasm-reviewer (agente general-purpose, haiku, verificacion acotada en clon propio en 6d394731; correccion 3f1700f7)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos. La correccion es solo de test (`git_taskcode_solo_lee_lo_que_va_al_legado`, `migrar.rs`), sin cambios de produccion.

- `cargo test --locked -p tc2 --lib git_taskcode`: 1 passed.
- Mutacion `} else if legado::al_legado(&ruta).is_some() {` a `} else if true {`: rojo (`left: [".git/taskcode/cadena.lock", ".git/taskcode/gitflow/x.log"]`), revertida.
- `cargo test --locked -p tc2 --lib migrar::`: 53 passed, 0 failed.
- El test usa `crate::git::prueba::carpeta` (nombre unico, borrado en `Drop`); `unwrap` solo en `mod tests`; la expectativa sale de la regla del legado, no del valor devuelto.

Nota sin verificar, fuera del diff de la ronda: `leer_git_taskcode` usa `DirEntry::file_type()` (no sigue enlaces) y `fs::read` (si los sigue); un enlace simbolico en `.git/taskcode/` con nombre que va al legado podria copiar un fichero externo. No reproducido (en Windows crear enlaces pide permisos). Ya anotado como R1-04 aceptado en la ronda 1 de calidad.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/mod.rs` y `git/prueba.rs` 14-47: declaracion de `prueba` y `Carpeta`.
- `crates/tc2/src/migrar/legado.rs` 185-270: por que `cadena.lock` no va al legado.
