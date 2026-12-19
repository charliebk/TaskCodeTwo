---
formato: 2
id: "TASK-159"
titulo: "Regla 4D: tests/comun, entornos y git"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-159-regla-4d-tests-comun-entornos-y-git"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2319154
tokens_implementacion: 43721433
tokens_revision: 6448156
creado: "2026-11-26"
actualizado: "2026-11-27"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

entorno ssh y sin red, puerto cerrado, clave ssh, hook que deniega, ficheros de la rama de estado, identificar y un git aislado que puede fallar, todo desde tests/comun. (docs/auditoria-4d-2026-11-25.md, ola 9)

## Criterios de aceptacion
- [ ] 4D-32 (Duplicacion IMPORTANTE, crates/tc2/tests/init.rs:45) corregido y comprobado contra el informe: git_ssh, git_sin_red y git_con_ssh son idénticos a crates/tc2/tests/identidad.rs:138-162 y rehacen Fixture::entorno_ssh y entorno_sin_red (tests/comun/remoto.rs:34-62); más variantes en siguiente.rs:138-148, frescura.rs:26-34 y tablero.rs:465-472. Residuo...
- [ ] 4D-33 (Duplicacion IMPORTANTE, crates/tc2/tests/identidades.rs:385) corregido y comprobado contra el informe: Puerto local cerrado (bind a 127.0.0.1:0 y soltar) cuatro veces: aquí y en línea en crates/tc2/tests/actualizar_cli.rs:218-221, identidad.rs:316-319 y plataforma.rs:493-496. Además Arnes::intentar_con solo reenvía (plataforma_e2e.rs:95-103)
- [ ] 4D-34 (Duplicacion IMPORTANTE, crates/tc2/tests/estado_casos.rs:477) corregido y comprobado contra el informe: La clave SSH desechable (ssh-keygen ed25519 sin frase) está en línea aquí, en crates/tc2/src/git/estado.rs:630-636, en el helper clave() de tests/aprobar.rs:122-132 y en identidades.rs:45 y :54
- [ ] 4D-35 (Duplicacion IMPORTANTE, crates/tc2/tests/git_casos_limite.rs:111) corregido y comprobado contra el informe: El hook pre-receive que deniega (guion y chmod 755) aparece en git_casos_limite.rs:111-117, :135-147 y crates/tc2/tests/estado_casos.rs:147-153
- [ ] 4D-36 (Duplicacion IMPORTANTE, crates/tc2/tests/estado_casos.rs:186) corregido y comprobado contra el informe: ls-tree de la rama de estado en línea en estado_casos.rs:186, :285, :517 y :537; crates/tc2/tests/estado_bordes.rs:18-23 ya lo tiene como ficheros()
- [ ] 4D-37 (Duplicacion IMPORTANTE, crates/tc2/tests/tablero.rs:643) corregido y comprobado contra el informe: Rehace en línea comun::remoto::identificar (crates/tc2/tests/comun/remoto.rs:242-246)
- [ ] 4D-38 (Desviacion MENOR, crates/tc2/tests/estado_casos.rs:36) corregido y comprobado contra el informe: git lanzado sin aislar la configuración del usuario, contra la regla de A8-20; igual en crates/tc2/tests/revision.rs:477-485. comun no ofrece un git aislado que pueda fallar
- [ ] 4D-39 (Desviacion MENOR, crates/tc2/tests/actualizar_cli.rs:130) corregido y comprobado contra el informe: Lanza la copia del binario sin la base de orden_tc2 (LC_ALL, GIT_TERMINAL_PROMPT y tokens quitados)
- [ ] 4D-40 (Desviacion MENOR, crates/tc2/tests/agente_git/mod.rs:56) corregido y comprobado contra el informe: Rehace la carpeta temporal, el gitconfig aislado y el Drop de Fixture::nueva (crates/tc2/tests/comun/mod.rs:42-63)
- [ ] 4D-41 (Desviacion MENOR, crates/tc2/tests/progreso.rs:266) corregido y comprobado contra el informe: Crea una carpeta temporal fuera de una Fixture que nadie borra

## Resultado

Que se hizo, por ID (en el orden del plan; rutas relativas a `crates/tc2/`):

- **4D-38 — `55242c0`.** Nuevo `comun::git::git_intento(dir, entorno, args) -> Output`:
  la misma asercion de `GIT_CONFIG_GLOBAL` y las mismas variables que
  `git_salida`, sin exigir exito. `git_salida` pasa a ser `git_intento` mas la
  asercion de exito. Lo usan `tests/estado_casos.rs` (merge-base) y
  `tests/revision.rs` (el `git show` del informe). Arrastre: `tests/soporte.rs`
  (`salida_rechaza_stderr_en_un_exito`) pasa a `git_salida` con una `Fixture`.
  Test nuevo: `git_intento_devuelve_el_fallo_y_exige_gitconfig_propio`.
- **4D-39 — `3aa3e87`.** Nuevo `comun::lanzador::orden_de(exe)` con la base de
  `orden_tc2`; `orden_tc2()` es `orden_de(Path::new(BINARIO))`. Lo usan
  `lanzar_con` de `tests/actualizar_cli.rs` y, como arrastre, los cuatro
  `--version`. Test nuevo: `el_lanzador_de_otro_binario_lleva_la_misma_base`; las
  comprobaciones de la base pasan a una funcion local de `soporte.rs`
  (`base_del_lanzador`) que usan este y el test que ya habia.
- **4D-40 — `bd36740`.** `Clon` de `tests/agente_git/mod.rs` guarda una
  `Fixture` (y su `entorno()` como `aislado`); se borran la carpeta, el
  gitconfig y el `Drop` propios.
- **4D-41 — `68cd592`.** `Fixture::nueva` y el nuevo `Fixture::en_target`
  delegan en un constructor privado `Fixture::en(base, nombre)` (el segundo
  bajo `CARGO_TARGET_TMPDIR`, con el motivo del antivirus en su doc). Se borra
  `struct Carpeta` de `actualizar_cli.rs` (sus 12 usos pasan a `en_target`).
  `progreso.rs` usa una `Fixture::nueva` para su PATH sin git. Arrastre:
  `carpeta()` de `hallazgos.rs` (6 usos), `inyeccion.rs` y `plataforma_e2e.rs`
  pasan a `en_target`. Test nuevo:
  `la_fixture_en_target_nace_vacia_y_se_borra_al_soltarla`.
- **4D-32 — `fecb670`.** Nuevo `Fixture::entorno_con_ssh(guion)`;
  `entorno_ssh` y `entorno_sin_red` se reescriben sobre el. Nuevos
  `Fixture::git_remoto()` y `Fixture::git_sin_red()` (los usa tambien
  `Fixture::transaccion`). Se borran `git_ssh`, `git_con_ssh` y `git_sin_red`
  de `init.rs` e `identidad.rs`. `siguiente.rs` pasa a
  `.envs(f.entorno_sin_red())`; `frescura.rs` cambia su `entorno_denegado` por
  la constante `SSH_DENEGADO` con `f.entorno_con_ssh(..)`; `tablero.rs` usa
  `f.entorno_ssh()`. Las 7 copias de `Git::nuevo().con_entorno(f.entorno_..)`
  (estimacion x2, frescura x3, progreso x2) pasan a los metodos nuevos.
- **4D-33 — `db488b5`.** Nuevo `comun::http_mock::puerto_cerrado()`. Se borra
  el de `identidades.rs` y sustituye a las copias de `actualizar_cli.rs`,
  `identidad.rs` y `plataforma.rs`. Se borra `Arnes::intentar_con` de
  `plataforma_e2e.rs`; sus tres llamadas y `Arnes::intentar` usan
  `cliente.intentar_con`. El de `plataforma_gitlab_e2e.rs` se queda (plan).
  Test nuevo: `en_el_puerto_cerrado_no_escucha_nadie`.
- **4D-34 — `73b3b64`.** Nuevos `comun::ssh_keygen(args, fichero) -> Output`
  (exige exito) y `Fixture::clave_ssh()` (ed25519 sin frase en `<raiz>/clave`).
  Los usan `estado_casos.rs` y `aprobar.rs` (se borra su `clave`, 5 usos).
  `clave_rsa` de `identidades.rs` se queda y sus dos llamadas pasan por
  `ssh_keygen`. El test unitario de `src/git/estado.rs` se queda con una nota
  (decision 1): es un comentario dentro de su `mod tests` (`cfg(test)`); no se
  toca codigo que compile en el binario.
- **4D-35 — `31f9542`.** Nuevo `comun::hook_que_deniega(bare) -> PathBuf`.
  Sustituye a las dos copias de `git_casos_limite.rs` y a la de
  `estado_casos.rs`. Test nuevo:
  `el_hook_que_deniega_rechaza_el_push_hasta_que_se_borra`.
- **4D-36 — `a13ace8`.** `Fixture::ficheros_estado(repo)` junto a `rama_en`;
  se borra `ficheros()` de `estado_bordes.rs` (5 usos). La usan las cuatro
  copias de `estado_casos.rs` y, como arrastre, `planificacion()` de
  `plan.rs` (sale su `RAMA_ESTADO`, ya sin uso). Se quedan, por ser otra
  consulta, `estado_concurrencia.rs:125`, `revision.rs:330` e `init.rs`.
- **4D-37 — `18b0890`.** `tablero.rs` usa `comun::remoto::identificar(&clon, 7, "ana")`.
  Arrastre: los literales `Cuenta { GitHub, .. }` de `identidad.rs` (3),
  `revision.rs` (`ana()` y el de beto), `solape.rs` y `toma.rs` pasan a
  `comun::remoto::cuenta`. Se queda el de `identidad.rs` cuyo proveedor varia.
- **Estilo — `d9be294`.** `cargo fmt`; por clippy (`needless_borrow`), `d` y
  `dir` de hallazgos, inyeccion y plataforma_e2e pasan a `PathBuf`, y
  `progreso.rs` deja de borrar a mano la carpeta del PATH (ya la borra la
  `Fixture`).

Arrastre de TASK-158 (plan, paso 3 y Enfoque):

- `struct Carpeta` de `actualizar_cli.rs` borrada (4D-41).
- `comun::ops::sin_catalogo` y `comun::remoto::cuenta` llevan una linea de
  doc que nombra a su gemelo `pub(crate)` de `src/estado/prueba.rs` (4D-37).
- `ana()` de `revision.rs` se queda, construida con `cuenta` (4D-37).

Suposiciones del plan comprobadas:

- Host del sin red de `init` e `identidad` (de `git.ejemplo.test` a
  `github.com`): ningun test mira el host; `init` (25) e `identidad` (7) en
  verde.
- Guion `case` (acepta `receive-pack`) en `identidad` y `tablero`: en verde
  (7 y 6).
- Texto del hook unificado: `estado_casos` y `git_casos_limite` en verde; solo
  miran `motivo=remoto-rechaza`.
- `agente_git` hereda el gitconfig de `Fixture`: solo compila (`cargo test -p
  tc2 --no-run`); los E2E no se ejecutan.
- Carpetas de `target/tmp` borradas al acabar: lo comprueba el test nuevo de
  `en_target` y su mutante del `Drop`.

Divergencias y lo que queda fuera del plan:

- `Fixture::en_target` no nace vacia del todo: lleva su `gitconfig`, como toda
  `Fixture`. El test lo comprueba asi (`["gitconfig"]`). En `actualizar_cli`
  no estorba, porque todo va en subcarpetas (`bin`, ...). El PATH sin git de
  `progreso.rs` es la raiz de la fixture, con solo ese gitconfig.
- Test 1 del plan: `el_lanzador_quita_credenciales_y_fija_el_idioma` ya existia
  y se conserva; el nuevo cubre `orden_de(otro)` con la misma comprobacion.
- El paso 3 del plan sale en dos commits, uno por ID (4D-40 y 4D-41), mas un
  commit de estilo al final.
- `tablero.rs`: su ayudante `tc2()` recibe pares `&str`, asi que el entorno de
  `f.entorno_ssh()` se pasa convertido a `&str`; no se toca la firma de `tc2()`.
- `frescura.rs`: `entorno_denegado` pasa a una constante con el guion, no a
  una funcion de una sola llamada.
- **Sin hacer (fuera del plan):** `solape.rs:386`, `:451` y `:495` repiten
  `tc2::git::Git::nuevo().con_entorno(e.f.entorno_ssh())`. El plan solo cita
  7 copias y estas no estan entre ellas; pasarian a `e.f.git_remoto()`.
- Comprobacion `rg` del plan sobre `crates/tc2/tests`, en codigo (sin
  comentarios): `GIT_SSH_COMMAND`, `upload-pack`, `temp_dir()` y `ssh-keygen`,
  solo en su ayudante de `comun`; `TcpListener::bind("127.0.0.1:0")`, solo en
  `http_mock.rs` (`puerto_cerrado` y el listener del propio `Mock`);
  `Command::new("git")`, solo en `comun/git.rs`; `pre-receive`, solo en
  `hook_que_deniega` y en la asercion de su test; `Cuenta {`, en `cuenta()` y en
  el de `identidad.rs` con proveedor variable (se queda por plan).

Verificacion:

- `cargo fmt --all`: aplicado.
- `cargo clippy -p tc2 --all-targets -- -D warnings`: sin avisos.
- `cargo test -p tc2 --no-run`: compila todo, E2E incluidos.
- **Suite completa** (`cargo test --workspace --no-fail-fast`, target propio en
  `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-159`): 51 binarios,
  **900 en verde, 0 fallos, 13 ignorados**, exit 0 (TASK-158 dejo 895: +5
  tests nuevos de `soporte.rs`). No hubo fallos intermitentes ni relanzamientos.

## Autorrevision

- 4D — d9be294: helper buscado, usos buscados, criterios citados, 5 tests mutados
  - M1 (4D-39): `orden_de` ignora `exe` y lanza `BINARIO`. ROJO:
    `el_lanzador_de_otro_binario_lleva_la_misma_base` (programa distinto).
    Restaurado.
  - M2 (4D-38): `git_intento` sin la asercion de `GIT_CONFIG_GLOBAL`. ROJO:
    `git_intento_devuelve_el_fallo_y_exige_gitconfig_propio` (no hace panic sin
    gitconfig). Restaurado.
  - M3 (4D-38): `git_intento` exige exito. ROJO: el mismo test (panic en el
    git que falla). Restaurado.
  - M4 (4D-33): `puerto_cerrado` no suelta el listener (`mem::forget`). ROJO:
    `en_el_puerto_cerrado_no_escucha_nadie` (conecta). Restaurado.
  - M5 (4D-35): el hook sale con `exit 0`. ROJO:
    `el_hook_que_deniega_rechaza_el_push_hasta_que_se_borra` (el remoto acepta).
    Restaurado.
  - M6 (4D-35): `hook_que_deniega` devuelve otra ruta (`pre-receive.sample`).
    ROJO: el mismo test (tras borrar esa ruta el push sigue rechazado).
    Restaurado.
  - M7 (4D-41): `en_target` usa `temp_dir()`. ROJO:
    `la_fixture_en_target_nace_vacia_y_se_borra_al_soltarla` (no esta bajo
    `CARGO_TARGET_TMPDIR`). Restaurado.
  - M8 (4D-41): el `Drop` de `Fixture` solo borra el gitconfig. ROJO: el mismo
    test (la carpeta sigue tras soltarla). Restaurado.
- rust-wasm-reviewer — b3c1bf6

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T02:03:50Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T02:22:50Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T02:22:54Z | start | automatico | persona | 0.19.0 |
| 2026-11-27T03:49:44Z | review | automatico | persona | 0.19.0 |
| 2026-11-27T04:42:48Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T02:22:48Z | diseno | agente:a40867eb17154b82e | 64 | 107926 | 2178788 | 32376 | 66 | 2319154 | - | - |
| 2026-11-27T03:49:44Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 28 | 14661 | 9211744 | 4867 | 0 | 9231300 | - | - |
| 2026-11-27T03:49:44Z | implementacion | agente:afee3fb8162d58e01 | 342 | 286146 | 34112074 | 91571 | 33 | 34490133 | - | - |
| 2026-11-27T04:21:26Z | revision | agente:acc8c535bedf4069b | 84 | 188825 | 6240532 | 18715 | 3 | 6448156 | 1 | rust-wasm-reviewer |

## Duracion

- Estimada: 95 min
- Real (de la rama abierta al cierre con merge, sin pausas): 140 min
- Paso de la hora: 140 min reales frente a 95 estimados
- Cierre (finish): 1281 s, de 2026-11-27T04:21:27Z a 2026-11-27T04:42:48Z
