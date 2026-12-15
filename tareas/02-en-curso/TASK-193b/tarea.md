---
id: TASK-193b
titulo: "release, cli.lock por PR e instalacion real (parte b de TASK-193)"
tipo: feature
sprint: 0
etiquetas: [distribucion, plugin]
complejidad: media
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-193-plugin-instalable-desde-el-marketplace-n
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1145914
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-15
dependencias: [TASK-193a]
---
## Objetivo

Parte b del troceo de TASK-193 (Plugin instalable desde el marketplace (N6)), partes TASK-193a, TASK-193b en la rama feature/task-193-plugin-instalable-desde-el-marketplace-n.

La prerelease `v0.1.0-rc.1` publicada, `plugin/cli.lock` entrado por PR y la instalacion con `/plugin` probada de punta a punta.

## Criterios de aceptacion
- [ ] `distribucion::clase_de_tag` da `Prerelease` para `v<version>` cuando la version del workspace ya lleva sufijo, con test en `crates/distribucion`; `crates/tc2/tests/actualizar_cli.rs` sigue en verde con una version anterior fija; `cargo xtask comprobar-tag v0.1.0-rc.1` dice `prerelease`
- [ ] Workspace, `plugin/.claude-plugin/plugin.json` y `.claude-plugin/marketplace.json` (version y `ref` `plugin-v0.1.0-rc.1`) en `0.1.0-rc.1`, con `cargo test -p tc2 --test plugin` en verde
- [ ] Prerelease `v0.1.0-rc.1` publicada con `verificar-release` en verde; si se corta a medias, se sigue `docs/distribucion/releases.md:65-69` sin mover tags
- [ ] `plugin/cli.lock` generado con `cargo xtask cli-lock <SHA256SUMS publicado> --tag v0.1.0-rc.1`, con un test en `xtask/src/lanzadores.rs` que lo lee con `leer_lock_con_los_dos` y exige la version del workspace y una `base_url` con `v0.1.0-rc.1`
- [ ] Tag `plugin-v0.1.0-rc.1` sobre el commit del lock, con `git ls-remote --tags origin plugin-v0.1.0-rc.1` como evidencia; el orden escrito en `docs/distribucion/releases.md` (y corregidas sus lineas 40-43: solo la estable exige `main`); la siguiente version de desarrollo NO se sube en esta tarea
- [ ] `docs/distribucion/instalar.md` con la evidencia de `claude plugin marketplace add`, `claude plugin install taskcodetwo@taskcodetwo-marketplace` y `tc2 version` lanzado por ruta absoluta dentro del plugin instalado, con `CLAUDE_CONFIG_DIR` y la cache aislados, la foto antes y despues de `~/.claude/plugins` y `~/.claude.json`, el sistema probado y lo que no se verifico

### Tras el cierre
- [ ] `git merge-base --is-ancestor plugin-v0.1.0-rc.1 develop` tras el merge `--no-ff`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T01:33:22Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T08:49:34Z | approve | automatico | persona | 0.22.0 |
| 2026-12-15T08:49:39Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T01:38:04Z | diseno | agente:a6578307888b0a09d,ab330b67c4641477f,a5b6a23b0425f1003 | 56 | 146907 | 971766 | 27185 | 41 | 1145914 | - | - |
