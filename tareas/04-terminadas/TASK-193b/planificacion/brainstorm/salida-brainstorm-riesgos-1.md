# Brainstorm — TASK-193b, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: ab330b67c4641477f

## Riesgos, de mayor a menor dano

- **Con el workspace en `0.1.0-rc.1`, el tag `v0.1.0-rc.1` es ESTABLE y `preparar` lo rechaza fuera de `main`.**
  - `clase_de_tag` (`crates/distribucion/src/lib.rs:352`) quita la `v` y la version; si no queda resto, es `Estable`.
  - `release.yml:83-88` exige `main` para las estables.
  - Comprobado por el coordinador al leer el codigo.
  - Mitigacion: workspace `0.1.0` con tag `v0.1.0-rc.1`, y `cargo xtask comprobar-tag v0.1.0-rc.1` debe decir `prerelease` antes de empujar.
- **Subir `develop` a la siguiente version rompe la instalacion para todos.** `plugin.rs` ata el `ref` a `plugin-v<workspace>`, y la rama por defecto es `develop`. Mitigacion: no subir la version dentro de esta tarea, y dejar escrito que `ref` lleva `develop` entre releases.
- **La evidencia de `tc2 --version` puede salir de otro `tc2`.** Puede venir de un `tc2` en el PATH o de una cache previa en `%LOCALAPPDATA%\taskcodetwo\cli\<v>` (el camino caliente no vuelve a comprobar el hash, N7). Mitigacion: el lanzador por su ruta absoluta dentro del plugin instalado, con `LOCALAPPDATA`/`XDG_CACHE_HOME` vacios y aislados.
- **La instalacion ensucia la configuracion real de Claude Code.** Pasaria si `claude plugin` no respeta `CLAUDE_CONFIG_DIR`. Mitigacion: foto (hash y mtime) de `~/.claude/plugins` y `~/.claude.json` antes y despues; si algo cambia, parar.
- **`publicar` a medias.** Seguir `releases.md:65-69`: borrar solo el borrador y relanzar. Nunca borrar ni mover el tag.
- **El commit del lock fuera de `develop`** (squash o rebase). Con merge `--no-ff` sigue alcanzable. Comprobarlo con `git merge-base --is-ancestor`.
- **Gasto o sesion.** El repo es publico (comprobado en la 193a). Usar solo `claude plugin ...`, sin `-p`.

## Puntos sin retorno

- Empujar `v0.1.0-rc.1`: los binarios y la attestation quedan publicos.
- Empujar `plugin-v0.1.0-rc.1`: es lo que instala el marketplace, y moverlo cambia lo que reciben quienes reinstalan.

## Descartado a proposito

- Que `plugin-v*` dispare `release.yml` (no casa con `v*`).
- Dos runs a la vez (grupos de `concurrency` distintos).
- Tests que fijen `0.0.0`: solo `plugin.rs`, los JSON, `Cargo.toml` y `Cargo.lock` siguen al workspace.

## Desacuerdos previstos

- **Con arquitectura, sobre la version del workspace:** `0.1.0-rc.1` en el workspace es incompatible con `clase_de_tag`. Hay que reescribir el criterio antes de empezar.
- **Con arquitectura, sobre la siguiente version en `develop`:** no dejar el marketplace apuntando a un tag inexistente.

## Suposiciones no verificadas

- Que `claude plugin` respeta `CLAUDE_CONFIG_DIR`, incluida la cache de plugins.
- Que `claude plugin` funciona sin sesion y sin gasto.
- Que `verificar-instaladores` acepta que aun no haya ninguna estable.
- Que «Re-run failed jobs» reutiliza los artefactos `bin-*`.
