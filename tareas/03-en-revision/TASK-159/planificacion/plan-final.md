# Plan — TASK-159: Regla 4D: tests/comun, entornos y git

Plan del rol brainstorm-arquitectura, el único que resolvió `taskctl plan`, a partir del borrador del orquestador y contrastado con `develop` después de las olas 1 a 8. Las rutas son relativas a `crates/tc2/`. No se han lanzado los roles de riesgos, testing ni dominio.

## Enfoque propuesto

Duracion estimada: 95 min

Todo el cambio vive en el soporte del crate de tests de integración (`tests/comun/`), que es una hoja: nada de `src` depende de él. No se toca código de producción. El test unitario de `src/git/estado.rs:626` se queda, con una nota.

**No se trocea**, aunque pasa de 60 min por el arrastre añadido. Las dos mitades naturales tocan los mismos dos ficheros (`comun/mod.rs` y `comun/remoto.rs`): en paralelo chocarían y en serie no se ahorra nada. Se entrega en una rama, con un commit por ID. Si hubiera que trocear, el corte limpio sería (A) 4D-32, 4D-37 y los literales de `Cuenta`, y (B) el resto.

Orden: primero el ayudante en `comun`, después las sustituciones, y la suite en verde tras cada paso.

1. **4D-38: git aislado que puede fallar.**
   - Se crea `comun::git::git_intento(dir, entorno, args) -> Output`, con la misma aserción de `GIT_CONFIG_GLOBAL` y las mismas variables que `git_salida`, pero sin exigir éxito.
   - `git_salida` pasa a ser `git_intento` más la aserción de éxito.
   - Lo usan `tests/estado_casos.rs:36` y `tests/revision.rs:488`.
   - Arrastre: `tests/soporte.rs:106` pasa a `git_salida` con una `Fixture`.
2. **4D-39: lanzar una copia del binario.**
   - Se crea `comun::lanzador::orden_de(exe: &Path) -> Command`, con la base de `orden_tc2`, y `orden_tc2()` pasa a ser `orden_de(Path::new(BINARIO))`.
   - Lo usan `tests/actualizar_cli.rs:130` y, como arrastre, los cuatro `--version` de `:283`, `:296`, `:336` y `:635`.
3. **4D-40, 4D-41 y `struct Carpeta`.**
   - `Fixture::nueva(nombre)` y un constructor nuevo, `Fixture::en_target(nombre)`, delegan en un constructor privado: el primero usa `temp_dir/tc2-tests` y el segundo `CARGO_TARGET_TMPDIR/tc2-tests` (motivo del antivirus, documentado en `actualizar_cli.rs:24-28`).
   - Se borra la `struct Carpeta` de `tests/actualizar_cli.rs:29-48`.
   - `tests/agente_git/mod.rs:56` guarda una `Fixture` y su entorno.
   - `tests/progreso.rs:266` pasa a `Fixture::nueva`.
   - Arrastre: `carpeta()` de `tests/hallazgos.rs:42-47`, `tests/inyeccion.rs:672` y `tests/plataforma_e2e.rs:754` pasan a `Fixture::en_target`.
4. **4D-32: entornos ssh y sin red.**
   - Se crea `Fixture::entorno_con_ssh(guion)`, y `entorno_ssh` y `entorno_sin_red` se reescriben sobre él.
   - Se añaden `Fixture::git_remoto()` y `Fixture::git_sin_red()`.
   - Se borran `git_ssh`, `git_con_ssh` y `git_sin_red` de `tests/init.rs:47-73` y de `tests/identidad.rs:136-162`.
   - `siguiente.rs:138-148` pasa a `.envs(f.entorno_sin_red())`.
   - `frescura.rs:26-34` llama a `f.entorno_con_ssh(<su guion de Permission denied>)`.
   - `tablero.rs:465-477` pasa a `f.entorno_ssh()`.
   - Las 7 copias de `Git::nuevo().con_entorno(f.entorno_ssh()|f.entorno_sin_red())` pasan a los métodos nuevos: `estimacion.rs:594` y `:751`, `frescura.rs:458`, `:485` y `:523`, y `progreso.rs:273` y `:574`.
5. **4D-33: puerto cerrado.**
   - Se crea `comun::http_mock::puerto_cerrado()`, que sustituye a `identidades.rs:385` (se borra) y a las copias en línea de `actualizar_cli.rs:218`, `identidad.rs:316` y `plataforma.rs:479`.
   - Se borra `Arnes::intentar_con` de `plataforma_e2e.rs:95-103`, que solo reenvía, y sus llamadas usan `cliente.intentar_con`.
   - El de `plataforma_gitlab_e2e.rs:189` se queda: compone la URL y el cuerpo, así que no es un reenvío.
6. **4D-34: clave SSH.**
   - En `comun/mod.rs` se crean `ssh_keygen(args, fichero) -> Output`, que exige éxito, y `Fixture::clave_ssh()`, una ed25519 sin frase.
   - Los usan `estado_casos.rs:477` y `aprobar.rs:121-131` (se borra su `clave`).
   - `clave_rsa` de `identidades.rs:43-67` es una RSA en PEM con exportación: se queda, pero sus dos llamadas pasan por `ssh_keygen`.
   - `src/git/estado.rs:626` se queda, con una nota (decisión 1).
7. **4D-35:** se crea `comun::hook_que_deniega(bare) -> PathBuf`, que devuelve la ruta para poder borrarlo. Sustituye a `git_casos_limite.rs:111` y `:135` y a `estado_casos.rs:147`.
8. **4D-36:**
   - `Fixture::ficheros_estado(repo)` va junto a `rama_en`; se borra `ficheros()` de `estado_bordes.rs:18-23`.
   - La usan `estado_casos.rs:186`, `:285`, `:517` y `:537`, y como arrastre `planificacion()` de `plan.rs:33`.
   - Se quedan, porque son otra consulta: `estado_concurrencia.rs:125`, `revision.rs:330` e `init.rs:178`.
9. **4D-37 y literales de `Cuenta`.**
   - `tablero.rs:643-652` pasa a `comun::remoto::identificar(&clon, 7, "ana")`.
   - Arrastre: los literales `Cuenta { GitHub, id, login }` pasan a `comun::remoto::cuenta`: `identidad.rs:336`, `:368` y `:455`, `revision.rs:120` (cuerpo de `ana()`) y `:590`, `solape.rs:389` y `toma.rs:570`.
   - Se queda `identidad.rs:245`, porque su proveedor varía.

**Arrastre de TASK-158:**
- `struct Carpeta` es un duplicado real y se borra (paso 3).
- `comun::ops::sin_catalogo` y `comun::remoto::cuenta` son la única copia dentro del crate de integración; su gemelo en `src/estado/prueba.rs` es `pub(crate)` y no se ve desde los tests de integración. Se añade una línea de doc que nombra al gemelo.
- `ana()` de `revision.rs` es única en su crate y devuelve otro tipo: se queda, construida con `cuenta`.

## Reutilizacion (Regla 4D)

- **Se usa:** `Fixture::entorno`, `entorno_ssh`, `entorno_sin_red`, `git`, `crudo` y `rama_en`; `comun::git::git_salida`; `orden_tc2`; `http_mock`; `remoto::cuenta` e `identificar`; `arnes_e2e::Cliente::intentar_con`.
- **Lo nuevo, y por qué no basta lo que hay:**
  - `git_intento`: `git_salida` exige éxito.
  - `orden_de`: `orden_tc2` lleva el binario fijo.
  - `en_target`: `nueva` usa `%TEMP%`.
  - `entorno_con_ssh`: el guion de `frescura` es distinto.
  - `git_remoto` y `git_sin_red`: unifican 7 copias y los ayudantes de `init` e `identidad`.
  - `puerto_cerrado`, `ssh_keygen`, `clave_ssh`, `hook_que_deniega` y `ficheros_estado`: no había ningún equivalente en `comun`.
- **Se borran:** los tres ayudantes de `init` y de `identidad`, `puerto_cerrado` de `identidades`, `clave` de `aprobar`, `ficheros` de `estado_bordes`, `struct Carpeta`, `carpeta()` de `hallazgos` y `Arnes::intentar_con` de GitHub.
- **Diluvio:** no se crea ningún fichero nuevo en `comun`; cada ayudante va junto a su pariente.
- **Búsquedas hechas:** `GIT_SSH_COMMAND`, `GIT_SSH_VARIANT`, `upload-pack`, `TcpListener::bind("127.0.0.1:0")`, `ssh-keygen`, `pre-receive`, `ls-tree -r --name-only`, `Command::new(`, `temp_dir()`, `CARGO_TARGET_TMPDIR`, `impl Drop for`, `Cuenta {`, `fn sin_catalogo`, `fn ana`, `fn cuenta`, `intentar_con(` y `con_entorno(f.entorno_`.

## Riesgos aceptados y que los contiene

- **El host del sin red pasa de `git.ejemplo.test` a `github.com`** en `init` e `identidad`. Lo contiene que `tc2` clasifica por `connect to host` y que ningún test mira el host.
- **El guion pasa de `upload-pack` solo al `case` que acepta también `receive-pack`** en `identidad` y `tablero`. Lo contiene que los push de esos tests van por la ruta del bare y no por ssh; se confirma al implementar.
- **El texto del hook se unifica.** Ningún test lo mira; los tests comprueban `motivo=remoto-rechaza`.
- **`agente_git` hereda el `gitconfig` de `Fixture`.** Lo contiene que `entorno_git` fija `GIT_AUTHOR_*` y `GIT_COMMITTER_*`, que ganan a la configuración. Los E2E solo se compilan.
- **Las carpetas en `target/tmp` ahora se borran al acabar.** Es lo que pide 4D-41.

## Plan de pruebas

- **5 tests nuevos en `tests/soporte.rs`**, el sitio del soporte (A8-16 y A8-20):
  1. el lanzador quita credenciales y fija el idioma con `orden_tc2()` y con `orden_de(otro)`;
  2. `git_intento` con un git que falla devuelve el `Output` sin hacer panic, y sin `GIT_CONFIG_GLOBAL` hace panic;
  3. no se puede conectar al puerto de `puerto_cerrado`;
  4. con `hook_que_deniega` el push falla, y deja de fallar al borrar la ruta devuelta;
  5. `Fixture::en_target` nace vacía y se borra al soltarla.

  Cada uno con su mutante en rojo.
- **Sin test propio**, porque los cubren sus usos: `entorno_con_ssh`, `git_remoto`, `git_sin_red`, `clave_ssh` y `ficheros_estado`.
- **Comprobación con `rg` sobre `crates/tc2/tests`:** al terminar, cada patrón queda solo en su ayudante de `comun`: `GIT_SSH_COMMAND`, `TcpListener::bind("127.0.0.1:0")`, `ssh-keygen`, `pre-receive`, `Command::new("git")`, `temp_dir()`, `Cuenta {` y `upload-pack`.
- **Suite:** el mismo recuento más los 5 nuevos; los E2E se compilan con `--no-run`, y `clippy -D warnings` sale limpio.
- **Tests pesados:** ninguno.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»):

1. La clave SSH del test unitario de `src/git/estado.rs` se queda, con una nota: sí (opción recomendada).
2. Se amplía el alcance con el arrastre del mismo patrón que el informe no cita (`soporte.rs:106`, los `--version` de `actualizar_cli`, `hallazgos.rs`, `inyeccion.rs:672`, `plataforma_e2e.rs:754`, `plan.rs:33`, los literales de `Cuenta` y las 7 llamadas a `Git::nuevo().con_entorno(f.entorno_..)`): sí (opción recomendada).
3. No se trocea aunque pase de 60 min: sí (opción recomendada).

## Cambios respecto al borrador

- **Duración:** de 60 a 95 min, por el arrastre.
- **4D-32:** `entorno_con_ssh` pasa a ser firme, y se añaden `git_remoto` y `git_sin_red`.
- **4D-33:** se corrige la línea de `plataforma.rs`, y el `intentar_con` de GitLab se queda.
- **4D-34:** `identidades.rs` no usa una ed25519 sino una RSA en PEM, así que se unifica por debajo con `ssh_keygen`.
- **4D-35:** el hook es una función libre que devuelve su ruta.
- **4D-36:** el ayudante se llama `ficheros_estado` y se añade `plan.rs:33`.
- **4D-38 y 4D-39:** `git_intento` y `orden_de` son la base sobre la que se construyen `git_salida` y `orden_tc2`, y se añade su arrastre.
- **4D-40 y 4D-41:** se añade `Fixture::en_target`.
- **Arrastre de TASK-158:** queda decidido (ver Enfoque).
- **Pruebas:** 5 tests en `tests/soporte.rs` más la comprobación con `rg`.
