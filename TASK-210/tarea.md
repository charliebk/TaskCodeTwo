---
formato: 2
id: "TASK-210"
titulo: "doctor sin avisos falsos tras migrar y aviso del worktree de estado"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "doctor"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-210-doctor-sin-avisos-falsos-tras-migrar-y-a"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-16"
actualizado: "2026-12-17"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Hallazgos de la TASK-069a sobre el Topoplanet real ya migrado (decision de Carlos en la parada del 2026-12-16: tarea antes de la 2.0.0). (C) `tc2 doctor` da «exclude falta» aunque `.git/info/exclude` tiene `/tareas/` (escrito por `tc2 actualizar`). (D) da «gitignore falta» y «versionar sin-versionar» aunque `.gitignore` (con `/tareas/`) y `.taskcode/config.yml` estan versionados en `develop`. (A) con el worktree de estado `tareas/` montado, cambiar el principal a un `develop` anterior a la migracion (que versionaba `tareas/ROADMAP.md`) y hacer pull pisa y borra ficheros del worktree; `doctor` debe detectarlo (worktree de estado con cambios) y la guia avisarlo.

## Criterios de aceptacion
- [ ] `tc2 doctor` da ok en exclude, gitignore y versionar cuando las lineas y ficheros estan (incluido el caso de un proyecto migrado con `tc2 actualizar`), con test que reproduce el caso de Topoplanet y mutacion
- [ ] `tc2 doctor` avisa con arreglo cuando el worktree de estado tiene cambios sin guardar (p. ej. un fichero borrado), con test
- [ ] docs/guia.md y docs/guia.en.md avisan de no cambiar el principal a un commit anterior a la migracion con `tareas/` montado, con el test de referencia.rs ajustado si aplica
- [ ] El «Atajo» de docs/guia.md y docs/guia.en.md dice que en `modo_revision: local` `/auto` para tambien en el merge de la persona (MEN-3 de calidad de TASK-209e)
- [ ] Test del atajo de idempotencia de `revisado_en_ci` en finish: informe Ci verde ya guardado, tarea aun en-revision y plataforma `Nada` cierra; anularlo da rojo (MEN-1 de rust de TASK-209d)
