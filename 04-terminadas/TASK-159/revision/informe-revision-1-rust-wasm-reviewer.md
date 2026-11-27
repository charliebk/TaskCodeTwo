# Informe de revision — TASK-159 (ronda 1)

- Commit revisado: 4aa17490b613a1512d23b78e93b17138615eb706
- Revisor: rust-wasm-reviewer (agente general-purpose independiente)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos. Veredicto recomendado: aprobada.

Notas que no son hallazgos de esta tarea:

- Las copias del lanzador de tests (helper `(codigo, stdout, stderr)`, `es_hora`, fotos de carpeta y git, `Fixture::preparar` repetido, `tarea()` de prueba, `bloque`/`leer2` de estimacion, `try_wait` de progreso) quedan para la ola 10 (TASK-160).
- `src/git/estado.rs:628` conserva su `ssh-keygen` en linea (gemelo de `Fixture::clave_ssh`): decision 1 del plan, aprobada por la persona; solo se anade un comentario dentro de `mod tests_stdin` (cfg(test)).
- `tests/plataforma_gitlab_e2e.rs:189` conserva su `Arnes::intentar_con`: compone URL y cuerpo `{}`, no es un reenvio (plan).

## Alcance

Los 30 ficheros de la peticion (1 de `src` bajo `#[cfg(test)]` y 29 de `tests/`). Sin cambios de firma `#[wasm_bindgen]` ni de codigo de produccion: no hay limite JS-WASM afectado. Todo el cambio vive en el soporte de tests de integracion (`tests/comun/`).

## Reproduccion

- Clon de la rama `fix/task-159-regla-4d-tests-comun-entornos-y-git` (HEAD 40f89b1; respecto al commit revisado 4aa1749 solo cambia la carpeta `tareas/`) en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-159-r1\clon`, con `CARGO_TARGET_DIR` propio.
- Suite: `cargo test --workspace --no-fail-fast`, una sola vez: 51 binarios, **900 en verde, 0 fallos, 13 ignorados**, exit 0. Coincide con el recuento declarado en `## Resultado`.
- Busqueda de todos los usos fuera del diff (en `tests/` y `src/`): `GIT_SSH_COMMAND`, `GIT_SSH_VARIANT` y `upload-pack` solo en `comun/remoto.rs`; `ssh-keygen` solo en `comun/mod.rs` (mas el test unitario de `src`, ver notas); `pre-receive` solo en `hook_que_deniega` y la asercion de su test; `Command::new("git")` solo en `comun/git.rs`; `TcpListener::bind("127.0.0.1:0")` solo en `puerto_cerrado` y el `Mock`; `temp_dir()` solo en `Fixture::nueva` (en tests); `CARGO_TARGET_TMPDIR` solo en `en_target` (mas una constante local de `hallazgos.rs` para un PATH sin git y el test nuevo); `Cuenta {` solo en `cuenta()` y en el de `identidad.rs:216` (proveedor variable en el plan); `con_entorno(` restantes con entorno propio distinto (init sin usuario, firma, GIT_TRACE, agente). Los `ls-tree` restantes son otras consultas (`estado_concurrencia`, `revision`, `init`, `alta`, `ciclo`).
- Mutantes propios (sobre el clon, restaurados con `git checkout`):
  - M1 `Fixture::ficheros_estado` lee `develop` en vez de la rama de estado: ROJO en `estado_bordes` (4 tests).
  - M2 `entorno_con_ssh` pone `GIT_SSH_COMMAND=false`: ROJO en `init` e `identidad` (6 tests o mas, entre ellos `origin_sin_rama_base_no_es_sin_red` y `sin_red_no_toca_la_cache_...`).
- No se corrio `clippy` ni `fmt` por separado (la peticion no los exige y la tarea declara ambos limpios); no hay wasm32 afectado.

## Revisado sin hallazgos

- `comun::git::git_intento` / `git_salida`: misma aserción de `GIT_CONFIG_GLOBAL`, sin panics nuevos fuera de tests.
- `orden_de` / `orden_tc2`: la copia del binario lleva ahora la base comun (idioma, sin tokens, sin prompt de git); los cuatro `--version` de `actualizar_cli` pasan por ella.
- `Fixture::en` / `nueva` / `en_target`: nombre unico por pid y contador, `Drop` borra la carpeta; `progreso`, `hallazgos`, `inyeccion`, `plataforma_e2e`, `agente_git` ya no dejan carpetas sin borrar. `en_target` nace con su `gitconfig` (documentado y comprobado por el test nuevo).
- `entorno_con_ssh`, `git_remoto`, `git_sin_red`: cubiertos por los usos (mutante M2).
- `puerto_cerrado`, `hook_que_deniega`, `ssh_keygen`, `clave_ssh`, `ficheros_estado`, `identificar`/`cuenta`: usos revisados uno a uno; ninguna copia en linea queda.
- Los 5 tests nuevos de `soporte.rs` ejercen la promesa (devuelven fallo sin panic, el puerto no escucha, el hook rechaza y deja de rechazar al borrarlo, la fixture se borra al soltarla); ninguno descarta el resultado.
- Menor sin consecuencia: la segunda mitad de `git_intento_devuelve_el_fallo_y_exige_gitconfig_propio` repite la comprobacion del `#[should_panic]` ya existente de `git_en` sin `GIT_CONFIG_GLOBAL`; no se reporta.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `skills/task-workflow/revision.md` (Regla 4D y plantilla) y `skills/rust-wasm-reviewer/SKILL.md`: instrucciones de la revision.
- `tests/arnes_e2e/mod.rs:38` y `tests/plataforma_gitlab_e2e.rs:189`: comprobar que `Cliente::intentar_con` es el unico y que el de GitLab no es un simple reenvio.
- `tests/doctor.rs`, `tests/alta.rs`, `tests/ciclo.rs`, `tests/init.rs:578` y demas `tests/` solo por busqueda de usos de los patrones (Regla 4D, todos los usos).
