---
id: TASK-193
titulo: "Plugin instalable desde el marketplace (N6)"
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
tokens_diseno: 1039907
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-13
actualizado: 2026-12-15
dependencias: []
---
## Objetivo

Que el plugin de TaskCodeTwo se instale con /plugin en Claude Code: hoy git ls-files plugin solo da plugin/bin/tc2, tc2.cmd, tc2.ps1 y plugin/skills/auto/SKILL.md, sin .claude-plugin/plugin.json ni cli.lock, y el lanzador falla en plugin/bin/tc2:238 con 'no hay cli.lock junto al lanzador' (hallazgo N6 de docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, ensayo de TASK-071b)

## Criterios de aceptacion
- [ ] plugin/.claude-plugin/plugin.json y el marketplace declarados y validados por un test
- [ ] cli.lock generado en la release y comprobado por lanzador-ensayo de release.yml
- [ ] Instalacion con /plugin probada de punta a punta en una maquina, con evidencia en docs/distribucion/instalar.md

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T00:22:44Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T00:27:38Z | diseno | agente:a3a901448114beac8,a00d58dcddf8df949,a092c7b245b8deb63 | 54 | 154655 | 860790 | 24408 | 54 | 1039907 | - | - |
