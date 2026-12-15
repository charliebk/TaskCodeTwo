---
id: TASK-193a
titulo: "manifiestos, test xtask y ensayo con la forma real (parte a de TASK-193)"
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
tokens_diseno: 1039907
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-13
actualizado: 2026-12-15
dependencias: []
---
## Objetivo

Parte a del troceo de TASK-193 (Plugin instalable desde el marketplace (N6)), partes TASK-193a, TASK-193b en la rama feature/task-193-plugin-instalable-desde-el-marketplace-n.

Los manifiestos del plugin y del marketplace, el test que los ata a `huella::NOMBRE` y a la version del workspace, y el ensayo del lanzador con la forma real del plugin.

Objetivo de la tarea entera:

> Que el plugin de TaskCodeTwo se instale con /plugin en Claude Code: hoy git ls-files plugin solo da plugin/bin/tc2, tc2.cmd, tc2.ps1 y plugin/skills/auto/SKILL.md, sin .claude-plugin/plugin.json ni cli.lock, y el lanzador falla en plugin/bin/tc2:238 con 'no hay cli.lock junto al lanzador' (hallazgo N6 de docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, ensayo de TASK-071b)

## Criterios de aceptacion

- [ ] `.claude-plugin/marketplace.json` y `plugin/.claude-plugin/plugin.json` creados y validos con `claude plugin validate .`
- [ ] `xtask/src/plugin.rs` en verde con `cargo test -p xtask plugin`: nombre igual a `huella::NOMBRE`, version del workspace, source con `ref` a un tag `v*` y `cli.lock` opcional
- [ ] El job `lanzador-ensayo` de `.github/workflows/release.yml` monta `.claude-plugin` y `plugin/cli.lock` de ensayo, y pasa en las 3 plataformas

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T00:22:44Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T00:28:33Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-15T00:28:34Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T00:27:38Z | diseno | agente:a3a901448114beac8,a00d58dcddf8df949,a092c7b245b8deb63 | 54 | 154655 | 860790 | 24408 | 54 | 1039907 | - | - |
