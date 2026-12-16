# Plan — TASK-193b: release, cli.lock por PR e instalacion real (parte b de TASK-193)

(Consolidado por el unificador a partir de 2 roles lanzados en paralelo, arquitectura y riesgos; son 2 porque la complejidad declarada es media y la heuristica, simple, y se toma la mayor. Los desacuerdos se senalan, no se promedian.)

## Enfoque propuesto
Duracion estimada: 120 min
Senales: unos 3 ficheros de codigo (`crates/tc2/tests/plugin.rs`, `xtask/src/lanzadores.rs` y, solo con la opcion B, `crates/distribucion/src/lib.rs` y `crates/tc2/tests/actualizar_cli.rs`), 2 documentos, 5 criterios y 2 esperas de CI (`release.yml` con el tag `v*` y el PR del lock). No se trocea mas: ya es la parte b, y cada paso depende de un tag que publica el anterior (version, luego `v0.1.0-rc.1` publicado, luego `SHA256SUMS`, luego el lock, luego `plugin-v0.1.0-rc.1` y al final la instalacion). Partirla dejaria ramas esperando a un tag.
Orden, en el que coinciden arquitectura y riesgos: (1) version y candados de test, en la rama; (2) `cargo xtask comprobar-tag v0.1.0-rc.1` tiene que decir `prerelease` (lo pide riesgos); despues, push del tag `v0.1.0-rc.1` y `verificar-release` en verde; (3) `gh release download`, `cargo xtask cli-lock` y el test del lock en `lanzadores.rs`, en un PR; (4) tag `plugin-v0.1.0-rc.1` sobre el commit del lock y `git ls-remote`; (5) instalacion aislada y documentacion en `instalar.md` y `releases.md`; merge a `develop` solo cuando `plugin-v` ya exista.

## Reutilizacion (Regla 4D)
- `distribucion::clase_de_tag` — `crates/distribucion/src/lib.rs:352` — fuente unica de la clase de tag. La leen `comprobar-tag` (`xtask/src/main.rs:87-89`), `cli_lock` (`lib.rs:374`) y `publicar` (segun arquitectura). Nadie la duplica en el workflow: arquitectura descarta forzar `--prerelease` alli.
- `leer_lock_con_los_dos` — `xtask/src/lanzadores.rs:254`; sus usos son `:288` y `:299`, comprobados con grep — el test del lock real va junto a esa funcion y no se escribe otro parser (en esto coinciden los dos roles).
- `cargo xtask cli-lock` y `comprobar-tag` — xtask — el lock se genera con el comando y nunca a mano (arquitectura).
- Candado existente en `crates/tc2/tests/plugin.rs:70` — se extiende, no se crea otro test.

## Desacuerdos entre roles, y como se resuelven
- Version del workspace — arquitectura: `0.1.0-rc.1`, ampliando `clase_de_tag` (version con sufijo y resto vacio da `Prerelease`) y arreglando `actualizar_cli.rs:176` / riesgos: `0.1.0` con el tag `v0.1.0-rc.1`, sin tocar `clase_de_tag` — **no se resuelve aqui; lo decide la persona** (ver la ultima seccion). Los dos roles parten del mismo hecho, que el coordinador comprobo: con el workspace en `0.1.0-rc.1`, el tag `v0.1.0-rc.1` sale `Estable` y `preparar` lo rechaza fuera de `main`.
- Objecion de arquitectura a A: `plugin.rs:70` obligaria a usar `plugin-v0.1.0`, que chocaria con el tag de la estable / la opcion A del coordinador cambia ese test para que exija `ref` = `plugin-` + el tag del lock. Esto responde a la objecion, pero abre el hueco de parser que se describe en Riesgos.
- Ubicacion del test del lock — el criterio 3 pide `crates/tc2/tests/plugin.rs` / los dos roles piden `xtask/src/lanzadores.rs` — ganan los roles: `tc2` no depende de xtask y el criterio prohibe un segundo parser. Se reescribe el criterio.
- Subir la siguiente version de desarrollo en `develop` — lo pide el criterio 4 / riesgos se opone: con el `ref` atado a `plugin-v<workspace>` y `develop` como rama por defecto, el marketplace apuntaria a un tag inexistente — gana riesgos, y el coordinador esta de acuerdo. En esta tarea no se sube; `releases.md` solo lo escribe como paso posterior.
- `releases.md:40-43` dice «merge en `main`» tambien para las prereleases — lo senala arquitectura y riesgos no lo trata — se corrige en el documento, segun la opcion que se elija.

## Riesgos aceptados y que los contiene
- Que el tag salga `Estable` por error — arquitectura y riesgos — lo contiene `comprobar-tag` diciendo `prerelease` antes del push. Es un punto sin retorno, porque los binarios y la attestation quedan publicos (riesgos).
- Que `tc2 --version` salga de otro binario, del PATH o de una cache sin rehash (N7) — riesgos — se contiene usando el lanzador por su ruta absoluta y `LOCALAPPDATA`/`XDG_CACHE_HOME` vacios y aislados.
- Que se ensucie la configuracion real de Claude — riesgos — se contiene con un `CLAUDE_CONFIG_DIR` aislado y una foto (hash y mtime) de `~/.claude/plugins` y `~/.claude.json` antes y despues; si algo cambia, se para.
- Que `publicar` quede a medias — riesgos — se sigue `releases.md:65-69`: se borra solo el borrador y se relanza; nunca se mueve ni se borra un tag.
- Que el commit del lock no llegue a `develop` (squash o rebase) — riesgos — se contiene con merge `--no-ff` y `git merge-base --is-ancestor`.
- Sin cubrir: con la opcion A, que `plugin.rs` lea la `base_url` de `cli.lock` desde `tc2` puede ser un segundo parser, contra la 4D y contra el propio criterio. Ningun rol lo trato; lo decide quien implemente, y lo vigila el revisor.
- Suposicion no verificada: con A, la cache `...\cli\<v>` usaria `0.1.0` tanto para la rc como para la futura estable, y el camino caliente no revalida el hash. Es un dato de riesgos (N7) aplicado a A. Habria que mirar la clave de la cache del lanzador.
- Suposicion no verificada: que `claude plugin` respeta `CLAUDE_CONFIG_DIR` y funciona sin sesion ni gasto — riesgos — se mira en la foto antes y despues.
- Suposicion no verificada: que `marketplace add <ruta>` respeta el `git-subdir` y el `ref`; que `tests/cli.rs` y `humo.sh` aceptan el sufijo (solo con B) — arquitectura.
- Suposicion no verificada: que `verificar-instaladores` acepta que aun no haya ninguna estable, y que «Re-run failed jobs» reutiliza los `bin-*` — riesgos.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio):
- El `ref` del marketplace es `plugin-` mas un tag valido de la version (A, via `clase_de_tag`), o `plugin-v<workspace>` (B) — en `plugin.rs` — se pone rojo si el `ref` queda en `plugin-v0.1.0` o en `develop` — lo pide el coordinador.
- El lock real tiene la version del workspace y una `base_url` con el tag publicado — en `lanzadores.rs`, con `leer_lock_con_los_dos` — se pone rojo si se cambia la version o el tag de la `base_url` — lo piden los dos roles.
- Solo con B: `clase_de_tag("v0.1.0-rc.1","0.1.0-rc.1")` da `Prerelease`, y `actualizar_cli.rs:176` usa de verdad una version anterior — en `distribucion` — se pone rojo si se quita la rama del sufijo — lo pide arquitectura.
- Evidencia manual, no test: `comprobar-tag`, `verificar-release`, `git ls-remote` y la instalacion aislada con la foto antes y despues — lo pide riesgos.

## Lo que necesita decision de una persona
- Version del workspace. Recomendada por el coordinador: **A** (workspace `0.1.0` y tag `v0.1.0-rc.1`). Es el contrato que el codigo ya asume (`lanzadores.rs:245`, `actualizar_cli.rs:127-129`), no toca `clase_de_tag` ni tests existentes, y el binario dice `0.1.0`. **B** (workspace `0.1.0-rc.1`): se amplia `clase_de_tag` y se arregla `actualizar_cli.rs:176`; el binario dice `0.1.0-rc.1`. No lo decide el unificador porque cambia un contrato y el criterio 2 que ya aprobo la persona.
- Con A, que version llevan `plugin.json` y `marketplace.json` (`0.1.0` o `0.1.0-rc.1`), y si se acepta compartir la cache `0.1.0` con la futura estable. Ningun rol lo fijo.
- La aprobacion del plan entero con `taskctl approve`. Hasta entonces no se implementa nada.

### Decidido por la persona (2026-12-15)
- Opcion B: workspace en `0.1.0-rc.1`. Se amplia `distribucion::clase_de_tag` (version con sufijo y resto vacio = prerelease) y se arregla `crates/tc2/tests/actualizar_cli.rs:176`. Motivo añadido por el coordinador: la cache del lanzador va por la version del lock (`plugin/bin/tc2:245` y `:256`); con A, la rc y la futura `0.1.0` estable compartirian `cli/0.1.0`, y el camino caliente no vuelve a comprobar el hash (N7).
- Se aprueba entera, sin trocear mas: cada paso espera al tag que publica el anterior.

## Criterios reescritos (opcion B, copiados a tarea.md)
- [ ] `distribucion::clase_de_tag` da `Prerelease` para `v<version>` cuando la version del workspace ya lleva sufijo, con test en `crates/distribucion`; `crates/tc2/tests/actualizar_cli.rs` sigue en verde con una version anterior fija; `cargo xtask comprobar-tag v0.1.0-rc.1` dice `prerelease`
- [ ] Workspace, `plugin/.claude-plugin/plugin.json` y `.claude-plugin/marketplace.json` (version y `ref` `plugin-v0.1.0-rc.1`) en `0.1.0-rc.1`, con `cargo test -p tc2 --test plugin` en verde
- [ ] Prerelease `v0.1.0-rc.1` publicada con `verificar-release` en verde; si se corta a medias, se sigue `docs/distribucion/releases.md:65-69` sin mover tags
- [ ] `plugin/cli.lock` generado con `cargo xtask cli-lock <SHA256SUMS publicado> --tag v0.1.0-rc.1`, con un test en `xtask/src/lanzadores.rs` que lo lee con `leer_lock_con_los_dos` y exige la version del workspace y una `base_url` con `v0.1.0-rc.1`
- [ ] Tag `plugin-v0.1.0-rc.1` sobre el commit del lock, con `git ls-remote --tags origin plugin-v0.1.0-rc.1` como evidencia; el orden escrito en `docs/distribucion/releases.md` (y corregidas sus lineas 40-43: solo la estable exige `main`); la siguiente version de desarrollo NO se sube en esta tarea
- [ ] `docs/distribucion/instalar.md` con la evidencia de `claude plugin marketplace add`, `claude plugin install taskcodetwo@taskcodetwo-marketplace` y `tc2 version` lanzado por ruta absoluta dentro del plugin instalado, con `CLAUDE_CONFIG_DIR` y la cache aislados, la foto antes y despues de `~/.claude/plugins` y `~/.claude.json`, el sistema probado y lo que no se verifico

### Tras el cierre
- [ ] `git merge-base --is-ancestor plugin-v0.1.0-rc.1 develop` tras el merge `--no-ff`
