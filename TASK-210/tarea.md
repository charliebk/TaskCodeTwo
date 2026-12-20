---
formato: 2
id: "TASK-210"
titulo: "doctor sin avisos falsos tras migrar y aviso del worktree de estado"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "doctor"]
complejidad: "media"
carril: "fix"
estado: "descartada"
motivo: "Troceada por decision de Carlos (2026-12-19) en TASK-228 (210a), TASK-229 (210b) y TASK-230 (210c), segun la seccion Troceo de su plan"
plan_aprobado: false
rama: "fix/task-210-doctor-sin-avisos-falsos-tras-migrar-y-a"
asignado_a: null
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:merge"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:merge"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-16"
actualizado: "2026-12-20"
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

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T22:26:08Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T00:46:16Z | descartar | automatico | agente | 0.1.0-rc.1 |
