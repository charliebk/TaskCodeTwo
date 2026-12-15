---
id: TASK-202b
titulo: "workflow sin plugin externo y E2E (parte b de TASK-202)"
tipo: fix
sprint: 9
etiquetas: [ci]
complejidad: alta
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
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
dependencias: [TASK-202a]
---
## Objetivo

Parte b del troceo de TASK-202 (Skills revisoras en el plugin de TaskCodeTwo para la revision IA de la CI), partes TASK-202a, TASK-202b en la rama fix/task-202-skills-revisoras-en-el-plugin-de-taskcod.

Quitar del reutilizable el checkout y las entradas `plugin-*`, leer las skills de `tc2-src/plugin`, actualizar lint, docs/ci y su test, y demostrarlo con un PR real en el repo E2E. Depende de la parte a.

## Criterios de aceptacion
- [ ] `revision-ia.yml` sin checkout externo ni entradas `plugin-*`, lint y test actualizados (`cargo test -p xtask`)
- [ ] PR real en el E2E con el llamador al SHA nuevo pasa `preparar`, con la asercion sobre el artefacto citada en el Resultado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T15:01:42Z | plan | automatico | persona | 0.22.0 |
