---
formato: 2
id: "TASK-214"
titulo: "GitLab: finish lee el status revision-ia tras un merge a mano"
tipo: "feature"
sprint: 0
etiquetas: ["cli", "gitlab"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-214-gitlab-finish-lee-el-status-revision-ia"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-17"
actualizado: "2026-12-17"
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
