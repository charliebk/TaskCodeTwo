# Brainstorm — TASK-193, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a3a901448114beac8

## Enfoque

El repo pasa a ser su propio marketplace, como decide el ADR F1-14 (l.14 y D3a):

- `.claude-plugin/marketplace.json` en la raiz, con `"source": "./plugin"`.
- `plugin/.claude-plugin/plugin.json`.
- Los dos con el nombre `taskcodetwo`.

`plugin/cli.lock` va versionado y se regenera con la orden que ya existe, `cargo xtask cli-lock`, a partir del `SHA256SUMS` de la release publicada. La release no hace commits. El test de coherencia va en xtask, junto a los de los lanzadores.

## Piezas y limites

- **`.claude-plugin/marketplace.json` en la raiz (nuevo).** Toma la forma del de referencia (`~/.claude/plugins/marketplaces/taskcode-marketplace/.claude-plugin/marketplace.json`, con source relativo). Se descarta `git-subdir` con `ref`, porque obliga a un commit por tag.
- **`plugin/.claude-plugin/plugin.json` (nuevo).** Copia la forma del de `taskcode-plugin` 0.23.0. El nombre tiene que ser `taskcodetwo`, que es el que dan por hecho `recursos` (`arreglo=claude plugin install taskcodetwo`, `instalar.md:335`) y `desinstalar/maquina.rs`. La version es la del workspace: un solo tren de versiones.
- **`plugin/cli.lock`.** Va en la ruta que ya espera el lanzador (`$dir/../cli.lock`, `plugin/bin/tc2:237`) y solo lo escribe `distribucion::cli_lock`, a traves de `cargo xtask cli-lock`.
- **`xtask/src/plugin.rs` (`#[cfg(test)]`, nuevo).** Comprueba que el nombre coincide en el marketplace, en `plugin.json` y en `taskcodetwo`; que la version de `plugin.json` es la del workspace y la de `cli.lock`; y que el source es `./plugin`. Lee `cli.lock` con `leer_lock_con_los_dos` de `lanzadores.rs`, sin un tercer parser, y reutiliza `instaladores::leer_del_repo`.
- **`xtask/Cargo.toml`.** Gana `serde_json` como dev-dependency (ya esta en el lockfile).
- **`release.yml`.** `lanzador-ensayo` monta el plugin con su forma real: una copia de `plugin/` con `.claude-plugin`, y el `lock/cli.lock` de ensayo como `plugin/cli.lock`. Los 9 assets no cambian.

## Orden de construccion

1. `plugin.json`, `marketplace.json` y `xtask/src/plugin.rs`, sin `cli.lock`. El test acepta que falte mientras no haya release. Se puede entregar solo.
2. `lanzador-ensayo` con la forma real del plugin.
3. La primera prerelease publicada (`vX-rc.N`, gratis en GitHub).
4. Un commit de `plugin/cli.lock` hecho desde el `SHA256SUMS` publicado (`releases.md:86-89`), en una tarea con su PR. A partir de ahi el test lo exige.
5. `/plugin marketplace add` e `install` de punta a punta en una maquina, con la evidencia en `docs/distribucion/instalar.md`.

## Alternativa descartada

- **Que la release haga el commit de `cli.lock` o abra el PR con `contents: write`.** Saltaria el ciclo de tareas, y F1-14 pide que el lock se revise en su PR. Ademas romperia F1-8 (un job, una clase de permisos).
- **Publicar `cli.lock` como un asset mas.** Rompe D3a (el hash viene del repo y el binario de la release) y la D4 de TASK-114.

## Desacuerdos previstos

- **Con riesgos.** El lock siempre va una release por detras del tag: hay una ventana en la que `main` ofrece el CLI anterior. Se acepta.
- **Con riesgos y dominio.** «`cli.lock` generado en la release» significa que lo genera la orden de la release y entra por PR, no que lo publique la release.

## Suposiciones no verificadas

- Que Claude Code instala desde la rama por defecto con un source relativo y que añade el `bin/` del plugin al PATH.
- Que Claude Code no reinstala si `version` no cambia.
- Que la rama por defecto en GitHub es `main` y no `develop`.
- Que el esquema admite el marketplace en la raiz con el plugin en `./plugin` (comprobable con `claude plugin validate`).
- Que `plugin/skills/auto/SKILL.md` es compatible con el descubrimiento de skills.
