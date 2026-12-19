## Riesgos, de mayor a menor daño
- La confianza aparenta cubrir lo que ejecuta la verificación y no lo cubre (disfraz) — `cargo xtask verificar` lanza `cargo test --workspace --locked` y `clippy` (`xtask/src/main.rs`, líneas 294-313), así que compila y ejecuta todo `crates/**`: tests, `build.rs` y macros. Un PR que solo toca `crates/tc2/tests/*.rs` sigue `confiado` — `tc2 verificar` ejecuta código del PR y el `confiar ok` se lee como protección — Mitigación: dejar escrito en la config, el ADR o el `## Resultado` que la confianza cubre al orquestador y no al código que se prueba, o subir esto a dominio antes de dar el criterio por cumplido.
- La lista del criterio no cubre lo que se compila dentro del propio `xtask` — `xtask/Cargo.toml` depende de `crates/distribucion`, y `run -p xtask` lee el `Cargo.toml` raíz (`[patch]`, `members`, perfiles) y `rust-toolchain.toml` (un `path =` cambia el compilador). Ninguno de los tres está en `xtask/**`, `.cargo/**` ni `Cargo.lock` — un cambio en ellos cambia el binario que corre y la huella no se mueve — Añadir `crates/distribucion/**`, `Cargo.toml` y `rust-toolchain.toml`, o justificar por escrito por qué se quedan fuera.
- Un fichero sin versionar no entra en el cierre — el índice sale de `git ls-files -z` (`confianza/mod.rs:107`). Un `xtask/build.rs` sin hacer `git add`, o un `.rs` nuevo bajo `xtask/src/`, lo compila cargo sin que cambie ningún fichero versionado — el código nuevo se ejecuta y el estado sigue `confiado` — Comprobar el segundo criterio también con un fichero NUEVO sin versionar, no solo con uno modificado.
- Varios worktrees comparten una sola entrada por clave — el almacén se nombra por el directorio común de Git (`mod.rs:11-16`) y guarda una huella por clave. Con dos worktrees de tareas en paralelo y `xtask/**` distinto en cada uno, cada `confiar` pisa al otro — vaivén de `cambiado` y de nuevas confianzas; la gente se acostumbra a confiar sin mirar — Asumirlo y documentarlo; si molesta, lo decide arquitectura (varias huellas por clave).
- `tc2 confiar` dice `ok` aunque un glob no case con nada — con `globs_vacios` solo sale un aviso por stderr con código 0 (`mod.rs:398-419`). Un glob mal escrito deja fuera un fichero sin que nadie lo note — En la evidencia del criterio 1, exigir que la salida no traiga `globs-sin-ficheros` y anotar el número de `ficheros=`.
- El segundo criterio solo se comprueba en Windows — la cache por `(tamaño, mtime)` y la comparación de rutas sin distinguir mayúsculas solo en Windows y macOS (`cierre.rs:63-69`) se comportan distinto en Linux — Reproducir en las dos plataformas, o decir en qué plataforma se comprobó.

## Puntos sin retorno
- ninguno — es una clave en `.taskcode/config.yml` y una entrada en `%LOCALAPPDATA%\taskcodetwo\confianza\<sha>.json`, fuera del repo. Si se quita la clave, la entrada pasa a `cambiado` por `insuficiente` (`mod.rs:204`) y `confiar` vuelve a dar `sin-ejecutable`: un revert basta.

## Descartado a propósito
- Cambio de contenido que conserva tamaño y mtime — es la cache D2a de F1-8, ya decidida.
- `.cargo/config.toml` de carpetas padre o de `CARGO_HOME` — fuera del repo y del modelo de amenazas de un PR.
- Que se interrumpa a mitad de `confiar` — la escritura del almacén es atómica y un almacén ilegible falla cerrado.

## Desacuerdos previstos
- Con dominio — sobre si `confiar ok` con esos tres globs cumple el objetivo — mi posición: no lo cumple, porque lo que se ejecuta es todo el workspace. O se declara el límite por escrito o la tarea promete más de lo que da.
- Con testing — sobre el criterio 2 — «modifico un `.rs` de `xtask/` y sale `cambiado`» no basta. El caso que muerde es el fichero nuevo sin versionar y la dependencia `crates/distribucion`.

## Suposiciones no verificadas
- Que ningún hook ni workflow de CI llame hoy a `tc2 verificar` en este repo — revisar `.github/workflows` a mano.
- Que la herramienta del ciclo no valida `.taskcode/config.yml` de forma estricta ni rechaza la clave nueva — ejecutar `tc2 doctor` con la clave puesta.
- Que el commit revertido `23a9dbac` solo cambiaba la config — mirar `git show 23a9dbac`.
- Que la PR de esta tarea, al tocar `.taskcode/**`, se verifica entera en CI (decisión 7 de F1-8) — lo dice el ADR F1-8 (fila A7); no ejecutado.
