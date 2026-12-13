# Informe de revision — TASK-067a (ronda 1)

- Commit revisado: 149a037c588bde981ae83d755bb16554e5e5ccb7
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| R1-1 | MENOR | aceptado | crates/tc2/src/git/estado.rs (`mod tests_stdin`, `git_falso`) | implementacion |

**R1-1.** Los git falsos de `tests_stdin` localizan el subcomando por posicion (`%7`/`$7`): cada `-c` nuevo de `Git::comando` los desplaza y el interceptor deja de coincidir en silencio (ya hubo que pasar de 5 a 7). Documentado y hoy en verde; fragilidad futura. Mejora posible: buscar el subcomando saltando los pares `-c`.

## Reproduccion

- Linea base (Windows, git 2.56.0.windows.4): `actualizar_proyecto` 25 ok, `inyeccion` 4 ok, `seguridad` 3 ok, `verificar` 16 ok y 1 ignorado; `--lib` 747 ok y 2 ignorados.
- Mutacion propia: sin `.args(["-c", SIN_HOOKS])` en `puerto.rs`, `el_pr_y_la_config_hostiles_no_ejecutan_nada` en rojo en SEG-05 (`tc2 new`; testigo con `reference-transaction` y `pre-push`).
- `git -c core.hooksPath=/dev/null commit` en Windows no ejecuta el hook, sin avisos; en Unix se afirma por la semantica de `access()` (ENOTDIR), sin ejecutarlo.
- No ejecuto fmt, clippy ni wasm32 (CLI nativo; el cambio de produccion es una constante y una linea).

## Otros caminos de ejecucion

Ninguna llamada a git de produccion fuera de `Git::comando` (las `Command::new("git")` de `estado/montaje.rs`, `git/estado.rs:752` y `git/prueba.rs` son de test). Filtros, fsmonitor, textconv, `diff.external` y `core.sshCommand` exigen config local que un PR no versiona: fuera del alcance; defensa en profundidad posible con `-c core.fsmonitor=false` en una tarea futura. `SIN_HOOKS` tambien desactiva los hooks propios de `.git/hooks`, como pretende y documenta la constante.

## Regla 4D

- Duplicacion: cumple (catalogo solo en `comun/catalogo.rs`; `SIN_HOOKS` unica)
- Desviacion: cumple (una constante y una linea en el punto unico; los reajustes de tests son consecuencia directa)
- Diluvio: cumple
- Disfraz: cumple (controles positivos y rojo con la mutacion)

## Lecturas fuera del contexto permitido

`crates/tc2/src/git/prueba.rs` y `crates/tc2/src/estado/montaje.rs` (344-430), y `git grep` sobre `src/`, para comprobar que las demas llamadas a git son de test.
