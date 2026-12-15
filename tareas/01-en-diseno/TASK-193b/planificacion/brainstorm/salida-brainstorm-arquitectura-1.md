# Brainstorm — TASK-193b, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a6578307888b0a09d

## Enfoque

La secuencia del coordinador vale, salvo una premisa: con el workspace en `0.1.0-rc.1`, el tag `v0.1.0-rc.1` es ESTABLE. `clase_de_tag` (`crates/distribucion/src/lib.rs:352-365`) devuelve `Estable` si tras quitar `v` y la version no queda resto. Entonces `preparar` exige `main` (`release.yml:83-89`) y `publicar` no pasa `--prerelease` (`release.yml:473`).

Propuesta: ampliar esa regla (si la version ya lleva sufijo, es `Prerelease`) antes de crear el tag, y arreglar el test que rompe la subida.

## Piezas y limites

- **`distribucion::clase_de_tag`.** Se extiende: con el resto vacio y la version con `-`, devuelve `Prerelease`. Es el unico punto que leen `xtask comprobar-tag` (`xtask/src/main.rs:87-89`), `cli_lock` (`lib.rs:374`) y el job `publicar`.
- **La version.** Esta en `Cargo.toml:8`, en `Cargo.lock`, en `plugin.json:4` y en `marketplace.json` (`ref` y `version`). El candado ya existe en `crates/tc2/tests/plugin.rs`.
- **La prueba de `plugin/cli.lock`.** Va en `xtask/src/lanzadores.rs`, junto a `leer_lock_con_los_dos` (`:254`). Exige la version del workspace y una `base_url` con el tag. No puede ir en `tc2`, que no depende de xtask.
- **`plugin/cli.lock`.** Lo genera `cargo xtask cli-lock rel/SHA256SUMS --tag v0.1.0-rc.1`, nunca a mano.
- **`releases.md`.** Las lineas 40-43 dicen «sobre el merge en `main`» tambien para las prereleases, pero el codigo solo lo exige a la estable. Hay que añadir la seccion del orden. El ejemplo de `:76` (`comprobar-tag v0.0.0`) deja de valer.
- **`instalar.md`.** Lleva la evidencia de la instalacion. Los ejemplos `v0.0.0-prueba.1` de `:26` y `:30` deberian pasar a `v0.1.0-rc.1`.

## Orden de construccion

1. **`clase_de_tag` y el arreglo de `crates/tc2/tests/actualizar_cli.rs:176`.** Ese test usa `format!("{VERSION_X}-anterior")`, y con `0.1.0-rc.1` da `0.1.0-rc.1-anterior`, que en semver es mayor y no anterior.
2. **Subir la version en los cinco ficheros y empujar la rama.** `release.yml` corre en modo ensayo.
3. **Tag `v0.1.0-rc.1` y push.** Corren `publicar` (con `--prerelease`) y `verificar-release`.
4. **El lock.** `gh release download`, `cargo xtask cli-lock`, la prueba en `lanzadores.rs` y el commit del lock. Despues, el tag `plugin-v0.1.0-rc.1` sobre ese commit y `git ls-remote`.
5. **La instalacion y la documentacion.** Instalacion con `CLAUDE_CONFIG_DIR` aislado, la evidencia en `instalar.md` y el orden en `releases.md`.

## Alternativa descartada

- **Workspace en `0.1.0` y tag `v0.1.0-rc.1`.** Es el contrato que asume hoy el codigo (`actualizar_cli.rs:127-129`; el lock de ensayo de `lanzadores.rs:245` usa `2.0.0` con `v2.0.0-rc.1`). Se descarta por la decision de la persona («version 0.1.0-rc.1») y porque `plugin.rs:70` obligaria a usar `plugin-v0.1.0` para una rc, que chocaria con el de la estable.
- **Forzar `--prerelease` en el workflow segun el sufijo.** Duplicaria la regla fuera de `distribucion` (4D).

## Desacuerdos previstos

- **Con el coordinador.** «La prerelease no necesita `main»` es falso con la version `0.1.0-rc.1` y el codigo actual.
- **Con el criterio 3.** La prueba del lock va en `xtask/src/lanzadores.rs`, no en `crates/tc2/tests/plugin.rs`.

## Suposiciones no verificadas

- Que xtask y `distribucion` heredan la version del workspace.
- Que el lanzador no falla con el sufijo al comparar la version.
- Que `marketplace add <ruta local>` respeta el `git-subdir` y baja de GitHub en el `ref`.
- Que `tests/cli.rs` y `humo.sh` aceptan una version con sufijo.
