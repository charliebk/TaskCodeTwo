---
formato: 2
id: "TASK-214"
titulo: "GitLab: finish lee el status revision-ia tras un merge a mano"
tipo: "feature"
sprint: 0
etiquetas: ["cli", "gitlab"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-214-gitlab-finish-lee-el-status-revision-ia"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:merge"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:merge"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:merge"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-24T19:40:42Z"
  nivel: "carril+complejidad"
  n: 10
  por_fase: {implementacion: [72, 135], rondas: [0, 0], cierre: [59, 90]}
  total: [149, 184]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-17"
actualizado: "2026-12-24"
dependencias: ["TASK-209d"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Tras la TASK-209d, en GitLab con modo_revision ci, finish rechaza siempre con no-soportada el cierre tras un merge a mano, y una tarea se queda atascada si finish se corta justo despues de su propio merge (MEN-1 de la revision de calidad de la TASK-209d). Implementar pr_mergeado en el adaptador de GitLab leyendo el status revision-ia del MR mergeado, como en GitHub.

## Criterios de aceptacion
- [ ] En GitLab con ci, finish cierra tras un merge a mano con merge commit y status revision-ia verde del commit, con test contra el doble de GitLab
- [ ] Un finish cortado tras su propio merge se reanuda y cierra en GitLab (test)
- [ ] E2E #[ignore] en GitLab que mergea un MR y lo encuentra con pr_mergeado

## Autorrevision

- 4D — 773a6c33: helper buscado (reparto uno/ninguno/varios de github.rs extraido a operaciones::unico_mergeado, regla de estado_puertas extraida a ultimo_estado, aceptados_de_check, MrListaApi y EstadoApi ampliados), usos buscados (pr_mergeado de GitHub, estado_puertas, revisado_en_ci de finish, textos NO_SOPORTADA), criterios citados (criterios 1-3 y fases 1-5 del plan), 17 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T13:58:46Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T19:40:30Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-24T19:40:42Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T21:45:58Z | review | automatico | agente | 0.1.0-rc.1 |
