# Informe de revision — TASK-212b (ronda 2)

- Commit revisado: ef2f673dea7c4b6ae44a3a34b25eb20ec17f7d2f
- Revisor: code-quality-reviewer (agente general-purpose, haiku, verificacion acotada en clon propio en 97ee53d4; codigo de crates/ identico a a11a25e6)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| R2-01 | IMPORTANTE | corregido (3f1700f7) | crates/tc2/src/migrar.rs:479 | implementacion |
| R2-02 | MENOR | aceptado | crates/tc2/src/migrar.rs:484 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

R1-01 (ronda 1) verificado como corregido: el mutante `.is_some_and(|_| false)` en el token de lo versionado pone `token_y_ruta_invalida_bloquean` en rojo (`precondiciones=3`).

### R2-01 (IMPORTANTE): la guarda nueva de lectura de `.git/taskcode/` no tiene test

`migrar.rs:479` (`else if legado::al_legado(&ruta).is_some()`) y su tratamiento de errores no los ejerce ningun test. Mutante: `} else if legado::al_legado(&ruta).is_some() {` a `} else {`; `cargo test -p tc2 --test actualizar_proyecto legado` da 3 passed, sobrevive. Sugerencia: un test que compruebe que la guarda filtra por ruta. No se pudo montar un fichero ilegible (symlink pide administrador; `share_mode(0)` rompe `instantanea`).

### R2-02 (MENOR): un fichero que si va al legado y desaparece se omite en silencio

`migrar.rs:484`: si desaparece entre `read_dir` y `read`, sale del plan sin aviso; el estado es coherente con que no existiera. Borde de carrera, sin reproducir.

### Reproduccion

- `cargo test -p tc2 --test actualizar_proyecto`: 39 passed, 0 failed (163 s).
- `cargo test -p tc2 --lib migrar`: 52 passed, 0 failed.
- `cargo fmt -p tc2 -- --check`: exit 0.
- Mutantes: token versionado desactivado, rojo; guarda `al_legado` quitada, verde (R2-01).

Resolucion: R2-01 corregido en 3f1700f7 (test unitario `git_taskcode_solo_lee_lo_que_va_al_legado` en `migrar.rs`: `cadena.lock` no se lee y `gitflow/x.log` si; el mutante `} else {` lo pone en rojo). R2-02 aceptado: el fichero ya no existe, no hay dato que perder.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: R2-01

## Lecturas fuera del contexto permitido

- `crates/tc2/src/migrar.rs` 526-562 y busquedas de `locales` y `al_legado`: si `plan.locales` depende de los ficheros no legado (no depende).
- `crates/tc2/tests/actualizar_proyecto.rs` (helpers `instantanea`, `hash_simulado`, `plan_sin_escribir`).
