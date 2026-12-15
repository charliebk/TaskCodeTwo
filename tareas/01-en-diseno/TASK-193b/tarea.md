---
id: TASK-193b
titulo: "release, cli.lock por PR e instalacion real (parte b de TASK-193)"
tipo: feature
sprint: 0
etiquetas: [distribucion, plugin]
complejidad: media
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-193-plugin-instalable-desde-el-marketplace-n
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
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
- [ ] Release (pre) publicada segun la decision humana, con `verificar-release` en verde (o, si se elige no publicar, constancia escrita de que la prueba va contra 127.0.0.1)
- [ ] El workspace, `plugin/.claude-plugin/plugin.json` y `.claude-plugin/marketplace.json` (version y `ref`) en `0.1.0-rc.1` antes del tag `v0.1.0-rc.1`, con `cargo test -p tc2 --test plugin` en verde
- [ ] `plugin/cli.lock` generado con `cargo xtask cli-lock` desde el `SHA256SUMS` publicado, entrado por PR, y `crates/tc2/tests/plugin.rs` exigiendolo con la version del workspace (leido con el `leer_lock` de los lanzadores, sin otro parser)
- [ ] Tag `plugin-v0.1.0-rc.1` creado y subido sobre el commit que ya lleva `plugin/cli.lock`, con `git ls-remote --tags origin plugin-v0.1.0-rc.1` como evidencia; el orden (version a `0.1.0-rc.1`, `v*`, lock por PR, `plugin-v*` y solo despues la siguiente version de desarrollo en `develop`) escrito en `docs/distribucion/releases.md`
- [ ] Evidencia de `claude plugin marketplace add`, `claude plugin install taskcodetwo` y `tc2 --version` en `docs/distribucion/instalar.md`, con el sistema probado y lo que no se verifico

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T01:33:22Z | plan | automatico | persona | 0.22.0 |
